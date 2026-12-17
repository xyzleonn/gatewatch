//! Where the values come from. Each source is a thread that sends events.

use crate::config::Config;
use crate::sample::{self, Peer, Sample};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub enum Event {
    Sample(Sample),
    Lost(String),
    /// Latency to the panel through the tunnel, `None` without VPN.
    Vpn(Option<u64>),
    Web(bool),
}

/// Runs on the server as root, therefore it only reads. It never asks for
/// private or preshared keys.
const REMOTE: &str = r#"
while :; do
  echo @begin
  head -n1 /proc/stat
  awk '/^MemTotal:/{t=$2} /^MemAvailable:/{a=$2} END{print "mem", t, a}' /proc/meminfo
  df -kP / | awk 'NR==2{print "disk", $3, $2}'
  awk '{print "up", int($1)}' /proc/uptime
  echo "now $(date +%s)"
  for unit in wg-quick@wg0 unbound schleuse nftables; do
    echo "svc $unit $(systemctl is-active "$unit" 2>/dev/null)"
  done
  wg show wg0 latest-handshakes | sed 's/^/hs /'
  wg show wg0 transfer | sed 's/^/tx /'
  wg show wg0 allowed-ips | sed 's/^/ip /'
  sed 's/^/bl /' /var/lib/schleuse-blocklist/status 2>/dev/null
  echo @end || exit 0
  sleep 2
done
"#;

/// The running `ssh`, so that it can be ended for a reconnect or on quit.
#[derive(Clone, Default)]
pub struct Ssh(Arc<Mutex<Option<Child>>>);

impl Ssh {
    pub fn stop(&self) {
        if let Ok(mut slot) = self.0.lock()
            && let Some(mut child) = slot.take()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn ssh(config: &Config, events: Sender<Event>, running: Ssh) {
    let host = config.host.clone();
    thread::spawn(move || {
        loop {
            let reason = session(&host, &events, &running);
            running.stop();
            if events.send(Event::Lost(reason)).is_err() {
                return;
            }
            thread::sleep(Duration::from_secs(3));
        }
    });
}

/// One connection, from start to its end. Returns why it ended.
fn session(host: &str, events: &Sender<Event>, running: &Ssh) -> String {
    let child = Command::new("ssh")
        // BatchMode: never ask for a password inside the interface.
        .args(["-o", "BatchMode=yes", "-o", "ConnectTimeout=8"])
        .args(["-o", "ServerAliveInterval=5", "-o", "ServerAliveCountMax=2"])
        .args([host, "sh", "-s"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => return format!("ssh startet nicht: {error}"),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(REMOTE.as_bytes());
    }
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return "keine Verbindung zu ssh".into();
    };
    if let Ok(mut slot) = running.0.lock() {
        *slot = Some(child);
    }
    let errors = thread::spawn(move || {
        let mut text = String::new();
        let _ = BufReader::new(stderr).take(4096).read_to_string(&mut text);
        text
    });
    let mut block = Vec::new();
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        match line.as_str() {
            "@begin" => block.clear(),
            "@end" => {
                if let Some(sample) = sample::parse(&block)
                    && events.send(Event::Sample(sample)).is_err()
                {
                    break;
                }
            }
            _ if block.len() < 1000 => block.push(line),
            _ => {}
        }
    }
    running.stop();
    let text = errors.join().unwrap_or_default();
    text.lines()
        .last()
        .unwrap_or("Verbindung beendet")
        .to_string()
}

/// Runs curl and returns the time of a successful request in milliseconds.
fn request(url: &str) -> Option<u64> {
    let output = Command::new("curl")
        .args([
            "-fsS",
            "-m",
            "4",
            "-o",
            "/dev/null",
            "-w",
            "%{time_total}",
            "--",
            url,
        ])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let seconds: f64 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .ok()?;
    output
        .status
        .success()
        .then_some((seconds * 1000.0).round() as u64)
}

pub fn checks(config: &Config, events: Sender<Event>) {
    let (panel, vpn) = (config.panel.clone(), events.clone());
    thread::spawn(move || {
        while vpn.send(Event::Vpn(request(&panel))).is_ok() {
            thread::sleep(Duration::from_secs(5));
        }
    });
    if let Some((_, url)) = config.web.clone() {
        thread::spawn(move || {
            while events.send(Event::Web(request(&url).is_some())).is_ok() {
                thread::sleep(Duration::from_secs(60));
            }
        });
    }
}

/// Invented values, to try the interface without a server.
pub fn demo(events: Sender<Event>) {
    thread::spawn(move || {
        let mut sample = Sample {
            cpu: (0, 0),
            mem: (410_000, 1_000_000),
            disk: (27, 100),
            uptime: 3 * 86_400 + 4 * 3600,
            now: 1_000_000,
            blocker: Some(sample::Blocker {
                domains: 98_355,
                updated: 1_000_000 - 3 * 3600,
                paused_until: 0,
            }),
            services: ["wg-quick@wg0", "unbound", "schleuse", "nftables"]
                .map(|s| (s.to_string(), true))
                .into(),
            peers: [("a", "10.66.0.2"), ("b", "10.66.0.10"), ("c", "10.66.0.11")]
                .map(|(key, ip)| {
                    (
                        key.to_string(),
                        Peer {
                            ip: ip.into(),
                            ..Peer::default()
                        },
                    )
                })
                .into(),
        };
        let _ = events.send(Event::Vpn(Some(25)));
        let _ = events.send(Event::Web(true));
        for step in 0u64.. {
            let wave =
                |period: f64, height: f64| ((step as f64 / period).sin().abs() * height) as u64;
            sample.now += 2;
            sample.cpu.0 += 8 + wave(5.0, 30.0);
            sample.cpu.1 += 200;
            for (index, peer) in sample.peers.values_mut().enumerate().take(2) {
                peer.tx += (wave(4.0, 900_000.0) + wave(11.0, 400_000.0)) / (index as u64 * 3 + 1);
                peer.rx += wave(7.0, 90_000.0) / (index as u64 + 1);
                peer.handshake = sample.now - 2 - index as u64 * 38;
            }
            if events.send(Event::Sample(sample.clone())).is_err() {
                return;
            }
            // Fill the graphs at once, then run in real time.
            if step >= 120 {
                thread::sleep(Duration::from_secs(2));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_script_never_touches_keys_or_changes_anything() {
        for forbidden in [
            "dump",
            "showconf",
            "private",
            "preshared",
            "wg set",
            "restart",
            "rm ",
            ">/etc",
        ] {
            assert!(!REMOTE.contains(forbidden), "{forbidden}");
        }
    }

    #[test]
    fn remote_script_is_valid_sh() {
        let mut sh = Command::new("sh")
            .args(["-n"])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        sh.stdin
            .take()
            .unwrap()
            .write_all(REMOTE.as_bytes())
            .unwrap();
        assert!(sh.wait().unwrap().success());
    }
}
