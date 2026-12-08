//! Pastel "kawaii" palette with Material 3 style role pairing.
//!
//! Reference palettes:
//! - KawaiiColoring pastel set: #FFB3C1 pink, #9AD0FF sky, #C9AEFF lavender,
//!   #B5EAD7 mint, #FFC29B peach (https://kawaiicoloring.com/kawaii-color-palettes).
//! - Material 3 color roles: a strong `primary` paired with a light
//!   `primaryContainer`, near-white `surface`/`surfaceContainer` in light
//!   theme, and `onPrimary`/`onSurface` for legible text
//!   (https://m3.material.io/styles/color/roles).

use gpui::Hsla;

use crate::timer::Mode;

fn solid(hex: u32) -> Hsla {
    gpui::rgb(hex).into()
}

fn translucent(hex: u32, alpha: f32) -> Hsla {
    let mut color: Hsla = gpui::rgb(hex).into();
    color.a = alpha;
    color
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub background_start: Hsla,
    pub background_end: Hsla,
    pub surface: Hsla,
    pub surface_alt: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub accent_soft: Hsla,
    pub track_hex: &'static str,
    pub accent_hex: &'static str,
    pub border: Hsla,
}

impl Theme {
    pub fn new(dark: bool, mode: Mode) -> Self {
        // Primary (strong enough for text and filled buttons) / container
        // (soft tint) / dial stroke (pure pastel) role triplets.
        let (accent, accent_soft, accent_hex, track_hex) = match (dark, mode) {
            (false, Mode::Focus) => (solid(0xd95987), solid(0xffd6e4), "ffb3c1", "f6e3ef"),
            (false, Mode::ShortBreak) => (solid(0x2f8fb8), solid(0xd9f0ff), "9ad0ff", "e2f0fa"),
            (false, Mode::LongBreak) => (solid(0x7e63c9), solid(0xece4ff), "c9aeff", "ece6fa"),
            (true, Mode::Focus) => (solid(0xffb3c1), solid(0x6b3d61), "ffb3c1", "655981"),
            (true, Mode::ShortBreak) => (solid(0x9ad0ff), solid(0x355a72), "9ad0ff", "566b85"),
            (true, Mode::LongBreak) => (solid(0xc9aeff), solid(0x514579), "c9aeff", "625a86"),
        };

        Self {
            // Light: cream surface (N98) and tinted container (N94).
            // Dark: plum surface with a slightly lighter container.
            background_start: solid(if dark { 0x302846 } else { 0xfff9fc }),
            background_end: solid(if dark { 0x222b4b } else { 0xf3ecff }),
            surface: translucent(if dark { 0x3a3358 } else { 0xffffff }, 0.94),
            surface_alt: translucent(if dark { 0x4a416d } else { 0xfdf2f8 }, 0.96),
            text: solid(if dark { 0xfff2f8 } else { 0x4a3b5c }),
            muted: solid(if dark { 0xcdbce2 } else { 0x8e7ca3 }),
            accent,
            accent_soft,
            accent_hex,
            track_hex,
            border: translucent(0xffffff, if dark { 0.12 } else { 0.95 }),
        }
    }
}
