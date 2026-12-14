//! Embedded assets. GPUI renders `svg()` elements as monochrome alpha masks,
//! so the dial, petals, icons and halftone texture are all generated as SVG
//! on demand and tinted from the active theme.

use std::borrow::Cow;

use anyhow::Result;
use gpui::{AssetSource, SharedString};

const PETAL: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">
  <path d="M16 3 C25 8 29 15 16 29 C3 15 7 8 16 3 Z" fill="currentColor"/>
  <path d="M16 5 L16 25" stroke="currentColor" stroke-width="0.9" opacity="0.35"/>
</svg>
"##;

const SPARKLE: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">
  <path d="M12 1 C13 8 16 11 23 12 C16 13 13 16 12 23 C11 16 8 13 1 12 C8 11 11 8 12 1 Z" fill="currentColor"/>
</svg>
"##;

fn icon(body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" \
         stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" \
         stroke-linejoin=\"round\">{body}</svg>"
    )
}

fn icons() -> &'static [(&'static str, &'static str)] {
    &[
        (
            "icon/play.svg",
            "<path d=\"M7 4 L20 12 L7 20 Z\" fill=\"currentColor\" stroke=\"none\"/>",
        ),
        (
            "icon/pause.svg",
            "<rect x=\"6\" y=\"4\" width=\"4\" height=\"16\" rx=\"1.5\" fill=\"currentColor\" stroke=\"none\"/><rect x=\"14\" y=\"4\" width=\"4\" height=\"16\" rx=\"1.5\" fill=\"currentColor\" stroke=\"none\"/>",
        ),
        (
            "icon/reset.svg",
            "<path d=\"M3 11a9 9 0 1 1 2.6 7\"/><path d=\"M3 4v7h7\"/>",
        ),
        ("icon/minus.svg", "<path d=\"M5 12h14\"/>"),
        ("icon/plus.svg", "<path d=\"M5 12h14M12 5v14\"/>"),
        (
            "icon/skip.svg",
            "<path d=\"M5 5l10 7-10 7z\" fill=\"currentColor\" stroke=\"none\"/><path d=\"M19 5v14\"/>",
        ),
        (
            "icon/settings.svg",
            "<circle cx=\"12\" cy=\"12\" r=\"3.2\"/><path d=\"M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2.2 2.2m9.6 9.6L19 19M19 5l-2.2 2.2M7.2 16.8 5 19\"/>",
        ),
        (
            "icon/sound-on.svg",
            "<path d=\"M4 9h4l5-4v14l-5-4H4z\" fill=\"currentColor\" stroke=\"none\"/><path d=\"M17 9a4 4 0 0 1 0 6m2-9a8 8 0 0 1 0 12\"/>",
        ),
        (
            "icon/sound-off.svg",
            "<path d=\"M4 9h4l5-4v14l-5-4H4z\" fill=\"currentColor\" stroke=\"none\"/><path d=\"M17 9l5 6m0-6-5 6\"/>",
        ),
        (
            "icon/moon.svg",
            "<path d=\"M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5Z\"/>",
        ),
        (
            "icon/sun.svg",
            "<circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M12 1v3m0 16v3M1 12h3m16 0h3M4 4l2 2m12 12 2 2M20 4l-2 2M6 18l-2 2\"/>",
        ),
    ]
}

const CIRCUMFERENCE: f32 = 678.584; // 2 * PI * 108

/// The unfilled part of the dial plus its thin inner hairline.
fn ring_track_svg(track: &str) -> Option<String> {
    if !is_hex_color(track) {
        return None;
    }
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"256\" height=\"256\" viewBox=\"0 0 256 256\">\
           <circle cx=\"128\" cy=\"128\" r=\"108\" fill=\"none\" stroke=\"#{track}\" stroke-width=\"10\" opacity=\"0.9\"/>\
           <circle cx=\"128\" cy=\"128\" r=\"93\" fill=\"none\" stroke=\"#{track}\" stroke-width=\"1\" opacity=\"0.55\"/>\
         </svg>"
    ))
}

/// Only the elapsed arc, painted in the mode accent so progress stays legible.
fn ring_progress_svg(accent: &str, end: &str, percent: u32) -> Option<String> {
    if !is_hex_color(accent) || !is_hex_color(end) {
        return None;
    }
    let percent = percent.min(100);
    if percent == 0 {
        return None;
    }
    let dash = CIRCUMFERENCE * percent as f32 / 100.0;
    let arc = format!(
        "<circle cx=\"128\" cy=\"128\" r=\"108\" fill=\"none\" stroke=\"url(#g)\" \
         stroke-width=\"10\" stroke-linecap=\"round\" \
         stroke-dasharray=\"{dash:.2} {CIRCUMFERENCE:.2}\" \
         transform=\"rotate(-90 128 128)\"/>"
    );
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"256\" height=\"256\" viewBox=\"0 0 256 256\">\
           <defs><linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\
             <stop offset=\"0\" stop-color=\"#{accent}\"/>\
             <stop offset=\"1\" stop-color=\"#{end}\"/>\
           </linearGradient></defs>\
           <circle cx=\"128\" cy=\"128\" r=\"108\" fill=\"none\" stroke=\"url(#g)\" \
             stroke-width=\"18\" stroke-linecap=\"round\" opacity=\"0.16\" \
             stroke-dasharray=\"{dash:.2} {CIRCUMFERENCE:.2}\" \
             transform=\"rotate(-90 128 128)\"/>\
           {arc}\
         </svg>"
    ))
}

/// Manga halftone dots, tinted from the active theme.
fn pattern_svg(color: &str) -> Option<String> {
    if !is_hex_color(color) {
        return None;
    }
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"520\" height=\"640\" viewBox=\"0 0 520 640\">\
           <defs><pattern id=\"dots\" width=\"18\" height=\"18\" patternUnits=\"userSpaceOnUse\">\
             <circle cx=\"2\" cy=\"2\" r=\"1.3\" fill=\"#{color}\"/>\
           </pattern></defs>\
           <rect width=\"520\" height=\"640\" fill=\"url(#dots)\"/>\
         </svg>"
    ))
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub struct AnimeAssets;

impl AssetSource for AnimeAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let asset = match path {
            "petal.svg" => Cow::Borrowed(PETAL.as_bytes()),
            "sparkle.svg" => Cow::Borrowed(SPARKLE.as_bytes()),
            path if path.starts_with("ring-track/") => {
                let Some(color) = path
                    .strip_prefix("ring-track/")
                    .and_then(|rest| rest.strip_suffix(".svg"))
                else {
                    return Ok(None);
                };
                let Some(track) = ring_track_svg(color) else {
                    return Ok(None);
                };
                Cow::Owned(track.into_bytes())
            }
            path if path.starts_with("ring-progress/") => {
                let parts: Vec<_> = path.trim_end_matches(".svg").split('/').collect();
                if parts.len() != 4 {
                    return Ok(None);
                }
                let Ok(percent) = parts[3].parse::<u32>() else {
                    return Ok(None);
                };
                let Some(progress) = ring_progress_svg(parts[1], parts[2], percent) else {
                    return Ok(None);
                };
                Cow::Owned(progress.into_bytes())
            }
            path if path.starts_with("pattern/") => {
                let Some(color) = path
                    .strip_prefix("pattern/")
                    .and_then(|rest| rest.strip_suffix(".svg"))
                else {
                    return Ok(None);
                };
                let Some(pattern) = pattern_svg(color) else {
                    return Ok(None);
                };
                Cow::Owned(pattern.into_bytes())
            }
            path if path.starts_with("icon/") => {
                let Some((_, body)) = icons().iter().find(|(name, _)| *name == path) else {
                    return Ok(None);
                };
                Cow::Owned(icon(body).into_bytes())
            }
            _ => return Ok(None),
        };
        Ok(Some(asset))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(icons()
            .iter()
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}
