//! State of the cockpit and how it is drawn.

use crate::config::Config;
use crate::sample::{self, Rates, Sample};
use crate::source::Event;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph, Sparkline};
use std::collections::VecDeque;
use std::time::Instant;

// The colours of the Mac app.
const ACCENT: Color = Color::Rgb(0x4C, 0x8D, 0xFF);
const SUCCESS: Color = Color::Rgb(0x4A, 0xDE, 0x80);
const WARNING: Color = Color::Rgb(0xE8, 0xBA, 0x5C);
const DANGER: Color = Color::Rgb(0xFF, 0x95, 0xA4);
const MUTED: Color = Color::Rgb(0x6B, 0x78, 0x90);

const HISTORY: usize = 240;

#[derive(Default)]
pub struct State {
    pub config: Config,
    sample: Option<Sample>,
    received: Option<Instant>,
    rates: Rates,
    down: VecDeque<u64>,
    up: VecDeque<u64>,
    error: Option<String>,
    vpn: Option<Option<u64>>,
    web: Option<bool>,
}

impl State {
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Sample(next) => {
                if let Some(previous) = &self.sample
                    && self.error.is_none()
                {
                    // The server's clock is exact enough: a reading every 2 s.
                    let seconds = next.now.saturating_sub(previous.now).max(1) as f64;
                    self.rates = sample::rates(previous, &next, seconds);
                    push(&mut self.down, self.rates.down);
                    push(&mut self.up, self.rates.up);
                }
                self.sample = Some(next);
                self.received = Some(Instant::now());
                self.error = None;
            }
            Event::Lost(reason) => {
                self.error = Some(reason);
                self.rates = Rates::default();
            }
            Event::Vpn(latency) => self.vpn = Some(latency),
            Event::Web(up) => self.web = Some(up),
        }
    }
}

fn push(history: &mut VecDeque<u64>, value: u64) {
    history.push_back(value);
    if history.len() > HISTORY {
        history.pop_front();
    }
}

fn speed(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} B/s"),
        1_000..1_000_000 => format!("{} KB/s", bytes / 1_000),
        _ => format!("{:.1} MB/s", bytes as f64 / 1e6).replace('.', ","),
    }
}

fn age(seconds: u64) -> String {
    match seconds {
        0..60 => format!("vor {seconds} s"),
        60..3600 => format!("vor {} min", seconds / 60),
        3600..86_400 => format!("vor {} h", seconds / 3600),
        _ => format!("vor {} Tg.", seconds / 86_400),
    }
}

fn percent(used: u64, total: u64) -> u16 {
    (used.saturating_mul(100))
        .checked_div(total)
        .unwrap_or(0)
        .min(100) as u16
}

fn panel(title: &str) -> Block<'_> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(MUTED))
        .title(Line::from(format!(" {title} ")).fg(ACCENT).bold())
}

pub fn draw(frame: &mut Frame, state: &State) {
    let [head, traffic, middle, services, help] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(8),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let [devices, server] =
        Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)]).areas(middle);

    header(frame, head, state);
    graphs(frame, traffic, state);
    peers(frame, devices, state);
    machine(frame, server, state);
    units(frame, services, state);
    frame.render_widget(Line::from(" q Ende · r Neu verbinden").fg(MUTED), help);
}

fn header(frame: &mut Frame, area: Rect, state: &State) {
    let status = match (&state.error, &state.sample) {
        (Some(error), _) => Line::from(format!("● Server nicht erreichbar: {error} ")).fg(DANGER),
        (None, None) => Line::from("● Verbinde … ").fg(WARNING),
        (None, Some(_)) => match state.vpn {
            Some(Some(ms)) => Line::from(format!("● VPN verbunden · {ms} ms ")).fg(SUCCESS),
            Some(None) => Line::from("● Server erreichbar · VPN getrennt ").fg(WARNING),
            None => Line::from("● Server erreichbar ").fg(SUCCESS),
        },
    };
    frame.render_widget(Line::from(" Threadgate").fg(ACCENT).bold(), area);
    let right = Rect {
        x: area.x + 12,
        width: area.width.saturating_sub(12),
        ..area
    };
    let alignment = if status.width() > right.width as usize {
        Alignment::Left
    } else {
        Alignment::Right
    };
    frame.render_widget(status.alignment(alignment), right);
}

fn graphs(frame: &mut Frame, area: Rect, state: &State) {
    let [down, up] = Layout::vertical([Constraint::Fill(2), Constraint::Fill(1)]).areas(area);
    for (area, title, history, rate, colour) in [
        (down, "Download", &state.down, state.rates.down, ACCENT),
        (up, "Upload", &state.up, state.rates.up, SUCCESS),
    ] {
        let peak = history.iter().copied().max().unwrap_or(0);
        let block = panel(title)
            .title_top(
                Line::from(format!(" {} ", speed(rate)))
                    .bold()
                    .right_aligned(),
            )
            .title_bottom(
                Line::from(format!(" Spitze {} ", speed(peak)))
                    .fg(MUTED)
                    .right_aligned(),
            );
        // Newest value at the right edge.
        let width = block.inner(area).width as usize;
        let mut data = vec![0; width.saturating_sub(history.len())];
        data.extend(history.iter().skip(history.len().saturating_sub(width)));
        frame.render_widget(
            Sparkline::default()
                .block(block)
                .data(&data)
                .style(Style::new().fg(colour)),
            area,
        );
    }
}

fn peers(frame: &mut Frame, area: Rect, state: &State) {
    let mut lines = Vec::new();
    if let Some(sample) = &state.sample {
        let mut peers: Vec<_> = sample.peers.values().collect();
        peers.sort_by_key(|p| p.ip.parse::<std::net::IpAddr>().ok());
        for peer in peers {
            let seen = (peer.handshake > 0).then(|| sample.now.saturating_sub(peer.handshake));
            // WireGuard renews the handshake every two minutes while in use.
            let online = state.error.is_none() && seen.is_some_and(|s| s < 180);
            let name = state.config.names.get(&peer.ip).unwrap_or(&peer.ip);
            let width = (area.width as usize).saturating_sub(18);
            let name: String = name.chars().take(width).collect();
            lines.push(Line::from(vec![
                if online {
                    " ● ".fg(SUCCESS)
                } else {
                    " ○ ".fg(MUTED)
                },
                Span::from(format!("{name:<width$}")),
                Span::from(format!(" {:>10} ", seen.map_or("nie".into(), age))).fg(MUTED),
            ]));
        }
    }
    let hidden = lines
        .len()
        .saturating_sub(area.height.saturating_sub(2) as usize);
    let mut block = panel("Geräte");
    if hidden > 0 {
        block = block.title_bottom(Line::from(format!(" +{hidden} weitere ")).fg(MUTED));
    }
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn machine(frame: &mut Frame, area: Rect, state: &State) {
    let mut block = panel("Server");
    let mut lines = Vec::new();
    if let Some(sample) = &state.sample {
        let width = (area.width as usize).saturating_sub(14);
        for (label, value) in [
            ("CPU", state.rates.cpu),
            ("RAM", percent(sample.mem.0, sample.mem.1)),
            ("Disk", percent(sample.disk.0, sample.disk.1)),
        ] {
            let filled = width * value as usize / 100;
            let colour = match value {
                0..70 => ACCENT,
                70..90 => WARNING,
                _ => DANGER,
            };
            lines.push(Line::from(vec![
                Span::from(format!(" {label:<5}")),
                "█".repeat(filled).fg(colour),
                "░".repeat(width - filled).fg(MUTED),
                Span::from(format!(" {value:>3} %")),
            ]));
        }
        let days = sample.uptime / 86_400;
        let hours = sample.uptime % 86_400 / 3600;
        lines.push(Line::from(format!(" Läuft seit {days} Tg. {hours} h")).fg(MUTED));
        if let Some(blocker) = sample.blocker {
            lines.push(blocker_line(blocker, sample.now));
        }
        if let Some(received) = state.received
            && state.error.is_some()
        {
            block = block.title_bottom(
                Line::from(format!(" Stand {} ", age(received.elapsed().as_secs()))).fg(WARNING),
            );
        }
    }
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn blocker_line(blocker: sample::Blocker, now: u64) -> Line<'static> {
    if blocker.paused_until > now {
        let minutes = (blocker.paused_until - now).div_ceil(60);
        return Line::from(format!(" Blocker pausiert, noch {minutes} min")).fg(WARNING);
    }
    let lists = now.saturating_sub(blocker.updated);
    // The lists are renewed daily: two days without that is worth a look.
    let colour = if lists > 2 * 86_400 { WARNING } else { MUTED };
    let mut line = format!(" Blocker {}", grouped(blocker.domains));
    if blocker.updated > 0 {
        line += &format!(" · Listen {}", age(lists));
    }
    Line::from(line).fg(colour)
}

/// 98355 as "98.355".
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

fn units(frame: &mut Frame, area: Rect, state: &State) {
    let dot = |ok: Option<bool>| match ok {
        Some(true) => " ● ".fg(SUCCESS),
        Some(false) => " ● ".fg(DANGER),
        None => " ○ ".fg(MUTED),
    };
    let mut spans = Vec::new();
    if let Some(sample) = &state.sample {
        for (name, active) in &sample.services {
            // The units keep their names on the server; show what they are.
            let name = match name.as_str() {
                "wg-quick@wg0" => "wireguard",
                "schleuse" => "threadgate",
                other => other,
            };
            spans.push(dot(state.error.is_none().then_some(*active)));
            spans.push(Span::from(format!("{name} ")));
        }
    }
    if let Some((label, _)) = &state.config.web {
        spans.push(dot(state.web));
        spans.push(Span::from(format!("{label} (Web) ")));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).block(panel("Dienste")),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::tests::block;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn state() -> State {
        let mut state = State::default();
        state
            .config
            .names
            .insert("10.66.0.2".into(), "MacBook Air".into());
        let sample = sample::parse(&block(
            "cpu 1 0 1 7 1\nmem 1000 600\ndisk 27 100\nup 90000\nnow 5000\nsvc unbound active\nhs a 4998\nip a 10.66.0.2/32\nhs b 0\nip b 10.66.0.10/32",
        ))
        .unwrap();
        state.apply(Event::Sample(sample));
        state
    }

    fn screen(state: &State, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|f| draw(f, state)).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    #[test]
    fn shows_names_addresses_and_never() {
        let text = screen(&state(), 90, 26);
        for expected in [
            "MacBook Air",
            "vor 2 s",
            "10.66.0.10",
            "nie",
            "40 %",
            "27 %",
            "unbound",
            "KinoVault (Web)",
        ] {
            assert!(text.contains(expected), "{expected}\n{text}");
        }
    }

    #[test]
    fn shows_the_blocker_and_its_pause() {
        let mut state = state();
        let base =
            "cpu 1 0 1 7 1\nmem 1000 600\ndisk 27 100\nup 90000\nnow 500000\nbl count 98355\n";
        let mut show = |rest: &str| {
            state.apply(Event::Sample(
                sample::parse(&block(&format!("{base}{rest}"))).unwrap(),
            ));
            screen(&state, 90, 26)
        };
        let text = show("bl updated 489200\nbl paused 0");
        assert!(text.contains("Blocker 98.355 · Listen vor 3 h"), "{text}");
        let text = show("bl updated 489200\nbl paused 500300");
        assert!(text.contains("Blocker pausiert, noch 5 min"), "{text}");
    }

    #[test]
    fn a_lost_connection_is_named_and_values_are_marked_old() {
        let mut state = state();
        state.apply(Event::Lost("Connection refused".into()));
        let text = screen(&state, 100, 26);
        assert!(
            text.contains("nicht erreichbar: Connection refused"),
            "{text}"
        );
        assert!(text.contains("Stand vor"), "{text}");
    }

    #[test]
    fn tiny_terminals_do_not_crash() {
        for (width, height) in [(1, 1), (10, 5), (20, 60), (200, 8)] {
            screen(&state(), width, height);
            screen(&State::default(), width, height);
        }
    }

    #[test]
    fn formats_speeds() {
        assert_eq!(speed(999), "999 B/s");
        assert_eq!(speed(482_000), "482 KB/s");
        assert_eq!(speed(1_250_000), "1,2 MB/s");
    }

    /// Writes one demo screen with its colours, for the picture in the README:
    /// `FRAME=/tmp/frame.tsv cargo test -q export_demo -- --ignored`
    #[test]
    #[ignore]
    fn export_demo_frame() {
        let mut state = State::default();
        for (ip, name) in [
            ("10.66.0.2", "MacBook Air"),
            ("10.66.0.10", "iPhone"),
            ("10.66.0.11", "iPad"),
        ] {
            state.config.names.insert(ip.into(), name.into());
        }
        let (sender, events) = std::sync::mpsc::channel();
        crate::source::demo(sender);
        for event in events.iter().take(125) {
            state.apply(event);
        }
        let mut terminal = Terminal::new(TestBackend::new(92, 28)).unwrap();
        terminal.draw(|f| draw(f, &state)).unwrap();
        let mut out = String::new();
        let buffer = terminal.backend().buffer();
        for y in 0..28 {
            for x in 0..92 {
                let cell = &buffer[(x, y)];
                let colour = match cell.fg {
                    Color::Rgb(r, g, b) => format!("{r:02X}{g:02X}{b:02X}"),
                    _ => "F1F5F9".into(),
                };
                let bold = cell.modifier.contains(ratatui::style::Modifier::BOLD) as u8;
                out += &format!("{x}\t{y}\t{}\t{colour}\t{bold}\n", cell.symbol());
            }
        }
        std::fs::write(std::env::var("FRAME").expect("FRAME"), out).unwrap();
    }
}
