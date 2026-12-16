//! Read-only terminal cockpit for the Threadgate server.

mod config;
mod sample;
mod source;
mod ui;

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, KeyCode, KeyEventKind, KeyModifiers};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

const HELP: &str = "gatewatch: Cockpit für den Threadgate-Server (liest nur)

  gatewatch          verbindet sich per SSH
  gatewatch --demo   erfundene Werte, ohne Server

Einstellungen: ~/.config/gatewatch/config
  host = schleuse
  10.66.0.2 = MacBook Air
  web = KinoVault https://app.kinovault.workers.dev/version.json";

fn main() -> std::io::Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let demo = match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => false,
        ["--demo"] => true,
        _ => {
            println!("{HELP}");
            return Ok(());
        }
    };
    let mut state = ui::State::default();
    state.config = config::load();
    let (sender, events) = mpsc::channel();
    let ssh = source::Ssh::default();
    if demo {
        for (ip, name) in [
            ("10.66.0.2", "MacBook Air"),
            ("10.66.0.10", "iPhone"),
            ("10.66.0.11", "iPad"),
        ] {
            state.config.names.insert(ip.into(), name.into());
        }
        source::demo(sender);
    } else {
        source::ssh(&state.config, sender.clone(), ssh.clone());
        source::checks(&state.config, sender);
    }
    let terminal = ratatui::init();
    let result = run(terminal, state, events, &ssh);
    ratatui::restore();
    ssh.stop();
    result
}

fn run(
    mut terminal: DefaultTerminal,
    mut state: ui::State,
    events: Receiver<source::Event>,
    ssh: &source::Ssh,
) -> std::io::Result<()> {
    loop {
        // Bounded, so that a burst of events cannot starve the keyboard.
        for event in events.try_iter().take(500) {
            state.apply(event);
        }
        terminal.draw(|frame| ui::draw(frame, &state))?;
        if !event::poll(Duration::from_millis(200))? {
            continue;
        }
        if let event::Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok(());
                }
                // Ending ssh makes its thread connect again.
                KeyCode::Char('r') => ssh.stop(),
                _ => {}
            }
        }
    }
}
