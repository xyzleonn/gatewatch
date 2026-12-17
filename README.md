<div align="center">

<img src="docs/img/banner.png" alt="gatewatch: dein Server im Terminal" width="1000">

[**Ohne Server ausprobieren ↓**](#ausprobieren)

<p>
  <img src="https://img.shields.io/badge/Rust-0e1521?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/ratatui-0e1521?style=flat-square&logo=ratatui&logoColor=white" alt="ratatui">
  <img src="https://img.shields.io/badge/WireGuard-0e1521?style=flat-square&logo=wireguard&logoColor=white" alt="WireGuard">
  <img src="https://img.shields.io/badge/macOS-0e1521?style=flat-square&logo=apple&logoColor=white" alt="macOS">
  <img src="https://img.shields.io/badge/License-MIT-0e1521?style=flat-square" alt="MIT">
</p>

</div>

Ein Cockpit fürs Terminal zu [Threadgate](https://github.com/xyzleonn/threadgate), meinem eigenen VPN:
Download und Upload als Verlauf, die Geräte mit ihrem letzten Handshake, CPU, Speicher und Platte des
Servers und ob die Dienste laufen.

<img src="docs/img/demo.png" alt="gatewatch im Demo-Modus mit erfundenen Werten" width="821">

## Ausprobieren

Du brauchst [Rust](https://rustup.rs). Der Demo-Modus zeigt erfundene Werte und verbindet sich mit nichts.

```bash
git clone https://github.com/xyzleonn/gatewatch.git
cd gatewatch
cargo run --release -- --demo
```

## Mit eigenem Server

```bash
cargo install --path .
gatewatch
```

`q` beendet, `r` verbindet neu.

Gebraucht werden ein Linux-Server mit systemd und einem WireGuard-Interface `wg0`, ein SSH-Zugang per
Schlüssel, der `wg show` ausführen darf (bei mir `root`), und `curl` auf deinem Rechner. Einstellungen
stehen in `~/.config/gatewatch/config`:

```text
host = schleuse
panel = http://10.66.0.1:8787/api/health
web = KinoVault https://app.kinovault.workers.dev/version.json
10.66.0.2 = MacBook Air
10.66.0.10 = iPhone
```

`host` ist der Name aus `~/.ssh/config`, `panel` misst die Antwortzeit durch den Tunnel, `web` prüft eine
Website (`web = aus` schaltet das ab). Die Dienstnamen sind auf Threadgate zugeschnitten und stehen in
`src/source.rs`.

## Was es auf dem Server tut

Es führt alle zwei Sekunden ein festes Skript aus, das nur liest: `/proc`, `df`, `systemctl is-active` und
`wg show` für Handshakes, Datenmengen und VPN-Adressen und die Statusdatei des
Threadgate-Blockers, falls es sie gibt. Private oder Preshared Keys fragt es nie ab, ein
Test prüft das. Das Skript steht oben in [`src/source.rs`](src/source.rs).

## Lizenz

[MIT](LICENSE)
