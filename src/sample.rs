//! One reading from the server and the rates between two readings.

use std::collections::BTreeMap;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Peer {
    /// First VPN address, without the prefix length.
    pub ip: String,
    /// Unix time of the last handshake, 0 if there never was one.
    pub handshake: u64,
    /// Bytes the server received from the device.
    pub rx: u64,
    /// Bytes the server sent to the device.
    pub tx: u64,
}

/// Threadgate's DNS blocklist, if the server has one.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Blocker {
    pub domains: u64,
    /// Unix times; 0 if unknown or not paused.
    pub updated: u64,
    pub paused_until: u64,
}

#[derive(Debug, Default, Clone)]
pub struct Sample {
    /// Busy and total CPU ticks since boot.
    pub cpu: (u64, u64),
    /// Used and total, in kB.
    pub mem: (u64, u64),
    pub disk: (u64, u64),
    pub uptime: u64,
    /// The server's clock, so that handshake ages do not depend on ours.
    pub now: u64,
    pub services: Vec<(String, bool)>,
    pub blocker: Option<Blocker>,
    /// By public key.
    pub peers: BTreeMap<String, Peer>,
}

/// What two readings say: CPU load in percent and bytes per second, seen
/// from the devices.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Rates {
    pub cpu: u16,
    pub down: u64,
    pub up: u64,
}

/// Parses the lines between `@begin` and `@end`. A block without CPU,
/// memory or clock is broken and gives `None`.
pub fn parse(lines: &[String]) -> Option<Sample> {
    let mut sample = Sample::default();
    for line in lines {
        let mut words = line.split_whitespace();
        let Some(kind) = words.next() else { continue };
        let rest: Vec<&str> = words.collect();
        let number = |i: usize| rest.get(i).and_then(|w| w.parse::<u64>().ok());
        match kind {
            // user nice system idle iowait irq softirq steal
            "cpu" => {
                let ticks: Vec<u64> = (0..rest.len().min(8)).filter_map(number).collect();
                if ticks.len() >= 5 {
                    let total: u64 = ticks.iter().sum();
                    sample.cpu = (total - ticks[3] - ticks[4], total);
                }
            }
            // total available
            "mem" => {
                let (total, available) = (number(0)?, number(1)?);
                sample.mem = (total.saturating_sub(available), total);
            }
            "disk" => sample.disk = (number(0)?, number(1)?),
            "up" => sample.uptime = number(0)?,
            "now" => sample.now = number(0)?,
            "bl" if rest.len() == 2 => {
                if let Some(value) = number(1) {
                    let blocker = sample.blocker.get_or_insert_default();
                    match rest[0] {
                        "count" => blocker.domains = value,
                        "updated" => blocker.updated = value,
                        "paused" => blocker.paused_until = value,
                        _ => {}
                    }
                }
            }
            "svc" if rest.len() == 2 => sample.services.push((rest[0].into(), rest[1] == "active")),
            "hs" if rest.len() == 2 => {
                sample.peers.entry(rest[0].into()).or_default().handshake = number(1)?
            }
            "tx" if rest.len() == 3 => {
                let peer = sample.peers.entry(rest[0].into()).or_default();
                (peer.rx, peer.tx) = (number(1)?, number(2)?);
            }
            "ip" if rest.len() >= 2 => {
                let ip = rest[1]
                    .split('/')
                    .next()
                    .unwrap_or_default()
                    .trim_end_matches(',');
                sample.peers.entry(rest[0].into()).or_default().ip = ip.into();
            }
            _ => {}
        }
    }
    (sample.cpu.1 > 0 && sample.mem.1 > 0 && sample.now > 0).then_some(sample)
}

/// Counters that went backwards (wg0 restarted) count as no traffic.
pub fn rates(previous: &Sample, next: &Sample, seconds: f64) -> Rates {
    let seconds = seconds.max(0.1);
    let (mut down, mut up) = (0u64, 0u64);
    for (key, peer) in &next.peers {
        let Some(old) = previous.peers.get(key) else {
            continue;
        };
        down += peer.tx.saturating_sub(old.tx);
        up += peer.rx.saturating_sub(old.rx);
    }
    let busy = next.cpu.0.saturating_sub(previous.cpu.0);
    let total = next.cpu.1.saturating_sub(previous.cpu.1);
    Rates {
        cpu: (busy * 100).checked_div(total).unwrap_or(0).min(100) as u16,
        down: (down as f64 / seconds) as u64,
        up: (up as f64 / seconds) as u64,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn block(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    const FIRST: &str = "cpu 100 0 100 700 100 0 0 0 0 0
mem 1000 600
disk 100 400
up 90061
now 5000
svc wg-quick@wg0 active
svc unbound failed
hs AAA= 4990
tx AAA= 1000 2000
ip AAA= 10.66.0.2/32 fdd2::2/128
hs BBB= 0
tx BBB= 0 0
ip BBB= 10.66.0.10/32";

    #[test]
    fn parses_a_block() {
        let s = parse(&block(FIRST)).unwrap();
        assert_eq!(s.cpu, (200, 1000));
        assert_eq!(s.mem, (400, 1000));
        assert_eq!(s.uptime, 90061);
        assert_eq!(
            s.services,
            vec![("wg-quick@wg0".into(), true), ("unbound".into(), false)]
        );
        assert_eq!(
            s.peers["AAA="],
            Peer {
                ip: "10.66.0.2".into(),
                handshake: 4990,
                rx: 1000,
                tx: 2000
            }
        );
        assert_eq!(s.peers["BBB="].handshake, 0);
    }

    #[test]
    fn reads_the_blocker_if_there_is_one() {
        assert_eq!(parse(&block(FIRST)).unwrap().blocker, None);
        let with = format!("{FIRST}\nbl state ok\nbl count 98355\nbl paused 5600\nbl updated 1400");
        assert_eq!(
            parse(&block(&with)).unwrap().blocker,
            Some(Blocker {
                domains: 98355,
                updated: 1400,
                paused_until: 5600
            })
        );
    }

    #[test]
    fn broken_blocks_are_dropped() {
        assert!(parse(&block("")).is_none());
        assert!(parse(&block("cpu 1 2\nmem 1000 600\nnow 5")).is_none());
        assert!(parse(&block(&FIRST.replace("mem 1000 600", "mem 1000"))).is_none());
    }

    #[test]
    fn rates_are_seen_from_the_devices() {
        let first = parse(&block(FIRST)).unwrap();
        let next = parse(&block(
            &FIRST
                .replace("cpu 100 0 100 700", "cpu 150 0 100 750")
                .replace("tx AAA= 1000 2000", "tx AAA= 1200 2600"),
        ))
        .unwrap();
        assert_eq!(
            rates(&first, &next, 2.0),
            Rates {
                cpu: 50,
                down: 300,
                up: 100
            }
        );
    }

    #[test]
    fn counters_going_backwards_are_no_traffic() {
        let first = parse(&block(FIRST)).unwrap();
        let next = parse(&block(&FIRST.replace("tx AAA= 1000 2000", "tx AAA= 0 0"))).unwrap();
        assert_eq!(rates(&first, &next, 2.0), Rates::default());
    }
}
