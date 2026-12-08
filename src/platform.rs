//! Desktop integration: system tray, notifications and synthesized audio cues.
//! Every backend degrades gracefully when the host lacks the required service.

use std::{
    io::Write,
    process::{Command, Stdio},
};

use tray_icon::{
    TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

pub enum TrayAction {
    Toggle,
    Reset,
    Skip,
    Show,
    Quit,
}

pub struct Tray {
    icon: Option<TrayIcon>,
}

impl Tray {
    pub fn new() -> Self {
        let icon = Self::build()
            .map_err(|error| eprintln!("tray unavailable: {error}"))
            .ok();
        Self { icon }
    }

    pub fn is_available(&self) -> bool {
        self.icon.is_some()
    }

    fn build() -> Result<TrayIcon, Box<dyn std::error::Error>> {
        let menu = Menu::new();
        let toggle = MenuItem::with_id("toggle", "Start / Pause", true, None);
        let skip = MenuItem::with_id("skip", "Skip Phase", true, None);
        let reset = MenuItem::with_id("reset", "Reset Cycle", true, None);
        let show = MenuItem::with_id("show", "Show Window", true, None);
        let quit = MenuItem::with_id("quit", "Quit", true, None);
        menu.append(&toggle)?;
        menu.append(&skip)?;
        menu.append(&reset)?;
        menu.append(&tray_icon::menu::PredefinedMenuItem::separator())?;
        menu.append(&show)?;
        menu.append(&quit)?;

        let decoded = image::load_from_memory(include_bytes!("../assets/app-icon.png"))?;
        let rgba = decoded.to_rgba8();
        let (width, height) = rgba.dimensions();
        let icon = tray_icon::Icon::from_rgba(rgba.into_raw(), width, height)?;

        Ok(TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Pomodoro — Anime Focus Timer")
            .with_menu(Box::new(menu))
            .build()?)
    }

    /// Read pending tray events. GPUI polls this from its event loop, which
    /// keeps the tray usable without a second native event loop on Linux.
    pub fn poll(&self) -> Vec<TrayAction> {
        let mut actions = Vec::new();

        while let Ok(event) = MenuEvent::receiver().try_recv() {
            let action = match event.id.0.as_str() {
                "toggle" => Some(TrayAction::Toggle),
                "skip" => Some(TrayAction::Skip),
                "reset" => Some(TrayAction::Reset),
                "show" => Some(TrayAction::Show),
                "quit" => Some(TrayAction::Quit),
                _ => None,
            };
            if let Some(action) = action {
                actions.push(action);
            }
        }

        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if matches!(event, TrayIconEvent::Click { .. }) {
                actions.push(TrayAction::Show);
            }
        }

        actions
    }

    pub fn set_title(&self, title: &str) {
        if let Some(icon) = &self.icon {
            icon.set_title(Some(title.to_owned()));
            let _ = icon.set_tooltip(Some(format!("Pomodoro — {title}")));
        }
    }
}

pub fn notify(title: &str, body: &str, enabled: bool) {
    if !enabled {
        return;
    }
    let _ = notify_rust::Notification::new()
        .summary(title)
        .body(body)
        .appname("pomodoro-anime")
        .show();
}

#[derive(Clone, Copy)]
pub enum Cue {
    PhaseStart,
    PhaseEnd,
    Click,
}

/// Play a short synthesized chime through PipeWire / PulseAudio / ALSA's CLI.
/// Missing players or audio servers are ignored: the timer keeps running.
pub fn play_cue(cue: Cue) {
    let samples = match cue {
        Cue::PhaseStart => chime(&[659.25, 830.61, 987.77], 0.18, 0.16),
        Cue::PhaseEnd => chime(&[987.77, 783.99, 659.25], 0.22, 0.16),
        Cue::Click => chime(&[880.0], 0.06, 0.07),
    };
    let wav = wav_bytes(&samples, SAMPLE_RATE);

    for (player, args) in [
        ("pw-play", &["-"][..]),
        ("paplay", &[][..]),
        ("aplay", &["-q", "-t", "wav", "-"][..]),
    ] {
        let Ok(mut child) = Command::new(player)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            continue;
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&wav);
        }
        return;
    }
}

const SAMPLE_RATE: u32 = 44_100;

fn wav_bytes(samples: &[i16], rate: u32) -> Vec<u8> {
    let data_length = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + samples.len() * 2);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_length).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_length.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

fn chime(frequencies: &[f64], note_duration: f32, volume: f32) -> Vec<i16> {
    let note_samples = (note_duration * SAMPLE_RATE as f32) as usize;
    let mut samples = Vec::with_capacity(note_samples * frequencies.len());
    for (index, frequency) in frequencies.iter().enumerate() {
        for sample in 0..note_samples {
            let t = sample as f32 / SAMPLE_RATE as f32;
            let attack = (t / 0.012).min(1.0);
            let release = ((note_duration - t) / 0.06).min(1.0).max(0.0);
            let envelope = attack * release * volume;
            let wave = (t * *frequency as f32 * std::f32::consts::TAU).sin()
                + 0.25 * (t * *frequency as f32 * 2.0 * std::f32::consts::TAU).sin();
            samples.push((wave * envelope * i16::MAX as f32) as i16);
        }
        let _ = index;
    }
    samples
}
