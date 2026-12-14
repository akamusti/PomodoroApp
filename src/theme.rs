//! "Inked twilight" palette: warm paper / dusk-navy neutrals, an ink border
//! and one saturated jewel accent per mode. Sweetness survives in the rounded
//! numerals and small petals; value contrast and ink lines keep the result out
//! of generic pastel-kawaii territory.
//!
//! Roles are paired the way Material 3 pairs `primary` with `primaryContainer`:
//! `accent` fills buttons and colours text, `accent_soft` is its quiet
//! container counterpart, and `on_accent` guarantees legible text on the fill.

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
    /// Fill colour for buttons and coloured text.
    pub accent: Hsla,
    /// Quiet container colour behind selected controls.
    pub accent_soft: Hsla,
    /// Foreground that stays legible on `accent`.
    pub on_accent: Hsla,
    /// Dial gradient start / end, unfilled track and halftone dot colours.
    pub accent_hex: &'static str,
    pub ring_end_hex: &'static str,
    pub track_hex: &'static str,
    pub pattern_hex: &'static str,
    pub border: Hsla,
}

impl Theme {
    pub fn new(dark: bool, mode: Mode) -> Self {
        // accent / container / dial start / dial end / dial track / halftone
        let (accent, accent_soft, accent_hex, ring_end_hex, track_hex, pattern_hex) =
            match (dark, mode) {
                (false, Mode::Focus) => (
                    solid(0xc73e5d),
                    solid(0xf3d5db),
                    "c73e5d",
                    "ee8a4a",
                    "e9dcd6",
                    "d9c8c8",
                ),
                (false, Mode::ShortBreak) => (
                    solid(0x177e96),
                    solid(0xcfe3e0),
                    "177e96",
                    "3fa88f",
                    "dde3da",
                    "c4dcd6",
                ),
                (false, Mode::LongBreak) => (
                    solid(0x5c4cb0),
                    solid(0xdcd6ee),
                    "5c4cb0",
                    "8f4e9e",
                    "e1dce9",
                    "d2cfeb",
                ),
                (true, Mode::Focus) => (
                    solid(0xe85d75),
                    solid(0x4e2534),
                    "e85d75",
                    "ffb35c",
                    "6e6470",
                    "6b4652",
                ),
                (true, Mode::ShortBreak) => (
                    solid(0x46b1c7),
                    solid(0x1f4a54),
                    "46b1c7",
                    "6fcf9f",
                    "5b6670",
                    "3a6265",
                ),
                (true, Mode::LongBreak) => (
                    solid(0x9a8cff),
                    solid(0x352e5e),
                    "9a8cff",
                    "b96fa8",
                    "6a6484",
                    "4b4770",
                ),
            };

        Self {
            // Light: warm paper into pale dusk. Dark: dusk navy into ink navy.
            background_start: solid(if dark { 0x232a47 } else { 0xf6f1e7 }),
            background_end: solid(if dark { 0x141826 } else { 0xdfe3ea }),
            surface: translucent(if dark { 0x262c44 } else { 0xfffef9 }, 0.94),
            surface_alt: translucent(if dark { 0x323a56 } else { 0xece7da }, 0.96),
            text: solid(if dark { 0xf4efe6 } else { 0x262331 }),
            muted: solid(if dark { 0xa9adc0 } else { 0x6d6a7a }),
            accent,
            accent_soft,
            on_accent: solid(if dark { 0x141826 } else { 0xffffff }),
            accent_hex,
            ring_end_hex,
            track_hex,
            pattern_hex,
            border: translucent(
                if dark { 0xf4efe6 } else { 0x262331 },
                if dark { 0.16 } else { 0.14 },
            ),
        }
    }

    /// The dial track as a colour (the asset itself is a monochrome mask).
    pub fn track(&self) -> Hsla {
        let hex = u32::from_str_radix(self.track_hex, 16).unwrap_or(0x6e6470);
        gpui::rgb(hex).into()
    }
}
