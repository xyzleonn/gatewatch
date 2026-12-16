//! `~/.config/gatewatch/config`, lines of `key = value`:
//!
//! ```text
//! host = schleuse
//! web = KinoVault https://app.kinovault.workers.dev/version.json
//! 10.66.0.2 = MacBook Air
//! ```

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Config {
    /// SSH host, as in `~/.ssh/config`.
    pub host: String,
    pub panel: String,
    /// Label and address of one website to watch.
    pub web: Option<(String, String)>,
    /// Device names by VPN address.
    pub names: BTreeMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            host: "schleuse".into(),
            panel: "http://10.66.0.1:8787/api/health".into(),
            web: Some((
                "KinoVault".into(),
                "https://app.kinovault.workers.dev/version.json".into(),
            )),
            names: BTreeMap::new(),
        }
    }
}

pub fn parse(text: &str) -> Config {
    let mut config = Config::default();
    for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match key {
            // A leading dash would be read as an ssh option.
            "host" if !value.is_empty() && !value.starts_with('-') => config.host = value.into(),
            "panel" if value.starts_with("http") => config.panel = value.into(),
            "web" => {
                config.web = value
                    .rsplit_once(' ')
                    .filter(|(_, url)| url.starts_with("http"))
                    .map(|(label, url)| (label.trim().into(), url.into()));
            }
            _ if key.parse::<std::net::IpAddr>().is_ok() => {
                config.names.insert(key.into(), value.into());
            }
            _ => {}
        }
    }
    config
}

pub fn load() -> Config {
    let path = std::env::var_os("HOME")
        .map(|home| std::path::Path::new(&home).join(".config/gatewatch/config"));
    path.and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| parse(&t))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_names_host_and_web() {
        let c = parse(
            "# Geräte\n10.66.0.2 = MacBook Air\nhost=vps\nweb = Meine Seite https://example.org/x\nquatsch",
        );
        assert_eq!(c.host, "vps");
        assert_eq!(c.names["10.66.0.2"], "MacBook Air");
        assert_eq!(
            c.web,
            Some(("Meine Seite".into(), "https://example.org/x".into()))
        );
    }

    #[test]
    fn web_can_be_switched_off_and_options_are_not_hosts() {
        let c = parse("web = aus\nhost = -oProxyCommand=x");
        assert_eq!(c.web, None);
        assert_eq!(c.host, "schleuse");
    }
}
