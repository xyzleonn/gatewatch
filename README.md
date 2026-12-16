# gatewatch

Terminal-Cockpit für den Threadgate-Server: Verkehr, Geräte, Auslastung und Dienste. Liest nur, über SSH.

```bash
cargo install --path .
gatewatch --demo   # erfundene Werte
gatewatch          # echter Server, q beendet, r verbindet neu
```

Einstellungen in `~/.config/gatewatch/config`:

```text
host = schleuse
10.66.0.2 = MacBook Air
10.66.0.10 = iPhone
web = KinoVault https://app.kinovault.workers.dev/version.json
```

`web = aus` schaltet den Web-Check ab.
