<div align="center">

<img src="docs/img/banner.png" alt="gatewatch: your server in the terminal" width="1000">

[**Try without a server ↓**](#try-it-out)

<p>
  <img src="https://img.shields.io/badge/Rust-0e1521?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/ratatui-0e1521?style=flat-square&logo=ratatui&logoColor=white" alt="ratatui">
  <img src="https://img.shields.io/badge/WireGuard-0e1521?style=flat-square&logo=wireguard&logoColor=white" alt="WireGuard">
  <img src="https://img.shields.io/badge/macOS-0e1521?style=flat-square&logo=apple&logoColor=white" alt="macOS">
  <img src="https://img.shields.io/badge/License-MIT-0e1521?style=flat-square" alt="MIT">
</p>

</div>

A terminal cockpit for [Threadgate](https://github.com/xyzleonn/threadgate), my own VPN:
download and upload history, devices with their latest handshake, server CPU, memory, and disk usage,
and whether services are running.

<img src="docs/img/demo.png" alt="gatewatch in demo mode with sample data" width="821">

## Try it out

You need [Rust](https://rustup.rs). Demo mode displays synthetic data and connects to nothing.

```bash
git clone https://github.com/xyzleonn/gatewatch.git
cd gatewatch
cargo run --release -- --demo
```

## With your own server

```bash
cargo install --path .
gatewatch
```

`q` quits, `r` reconnects.

You need a Linux server with systemd and a WireGuard interface `wg0`, key-based SSH access allowed
to run `wg show` (`root` in my setup), and `curl` on your machine. Settings live in
`~/.config/gatewatch/config`:

```text
host = schleuse
panel = http://10.66.0.1:8787/api/health
web = KinoVault https://app.kinovault.workers.dev/version.json
10.66.0.2 = MacBook Air
10.66.0.10 = iPhone
```

`host` is the alias from `~/.ssh/config`, `panel` measures response time through the tunnel, and `web`
checks a website (`web = aus` disables this). The service names are tailored to Threadgate and live in
`src/source.rs`.

## What it does on the server

Every two seconds it runs a fixed, read-only script: `/proc`, `df`, `systemctl is-active`, and
`wg show` for handshakes, transfer volumes, and VPN addresses, plus the Threadgate blocker's status file
if present. It never requests private or preshared keys—a test enforces this. The script is at the top of
[`src/source.rs`](src/source.rs).

## License

[MIT](LICENSE)
