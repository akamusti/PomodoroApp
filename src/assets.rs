//! Embedded SVG assets. GPUI loads every image through an `AssetSource`, so
//! generating the progress ring on demand here keeps the UI free of file I/O.

use std::borrow::Cow;

use anyhow::Result;
use gpui::{AssetSource, SharedString};

const MASCOT_FOCUS: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200" viewBox="0 0 200 200">
  <defs>
    <linearGradient id="hair" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#d9c4ff"/>
      <stop offset="1" stop-color="#9d84d8"/>
    </linearGradient>
    <linearGradient id="face" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#fffafc"/>
      <stop offset="1" stop-color="#ffe7ef"/>
    </linearGradient>
  </defs>
  <path d="M46 74 L40 20 Q64 38 82 56 Z" fill="#9d84d8"/>
  <path d="M154 74 L160 20 Q136 38 118 56 Z" fill="#9d84d8"/>
  <path d="M52 66 L50 38 Q64 48 74 60 Z" fill="#ffb7cd"/>
  <path d="M148 66 L150 38 Q136 48 126 60 Z" fill="#ffb7cd"/>
  <ellipse cx="100" cy="116" rx="70" ry="68" fill="url(#hair)"/>
  <ellipse cx="100" cy="120" rx="57" ry="54" fill="url(#face)"/>
  <path d="M43 104 Q55 62 100 60 Q145 62 157 104 Q139 84 120 92 Q108 72 95 90 Q72 78 43 104 Z" fill="#b79ae8"/>
  <path d="M43 104 Q52 86 62 82 Q58 96 60 108 Z" fill="#b79ae8"/>
  <path d="M157 104 Q148 86 138 82 Q142 96 140 108 Z" fill="#b79ae8"/>
  <ellipse cx="78" cy="122" rx="11" ry="14" fill="#5b468e"/>
  <ellipse cx="122" cy="122" rx="11" ry="14" fill="#5b468e"/>
  <ellipse cx="82" cy="117" rx="4" ry="5" fill="#ffffff"/>
  <ellipse cx="126" cy="117" rx="4" ry="5" fill="#ffffff"/>
  <ellipse cx="75" cy="127" rx="2" ry="2.5" fill="#ffffff" opacity="0.65"/>
  <ellipse cx="119" cy="127" rx="2" ry="2.5" fill="#ffffff" opacity="0.65"/>
  <ellipse cx="61" cy="139" rx="10" ry="5" fill="#ffa8c2" opacity="0.55"/>
  <ellipse cx="139" cy="139" rx="10" ry="5" fill="#ffa8c2" opacity="0.55"/>
  <path d="M94 144 Q100 151 106 144" stroke="#c46a89" stroke-width="2.6" fill="none" stroke-linecap="round"/>
  <circle cx="168" cy="64" r="5" fill="#ffd76e"/>
  <circle cx="28" cy="132" r="3.5" fill="#ffc0d4"/>
</svg>
"##;

const MASCOT_BREAK: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200" viewBox="0 0 200 200">
  <defs>
    <linearGradient id="hair" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#bde9f5"/>
      <stop offset="1" stop-color="#7bb7d8"/>
    </linearGradient>
    <linearGradient id="face" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#fffdfa"/>
      <stop offset="1" stop-color="#e9f6ff"/>
    </linearGradient>
  </defs>
  <path d="M46 74 L40 20 Q64 38 82 56 Z" fill="#7bb7d8"/>
  <path d="M154 74 L160 20 Q136 38 118 56 Z" fill="#7bb7d8"/>
  <path d="M52 66 L50 38 Q64 48 74 60 Z" fill="#ffc5d6"/>
  <path d="M148 66 L150 38 Q136 48 126 60 Z" fill="#ffc5d6"/>
  <ellipse cx="100" cy="116" rx="70" ry="68" fill="url(#hair)"/>
  <ellipse cx="100" cy="120" rx="57" ry="54" fill="url(#face)"/>
  <path d="M43 104 Q55 62 100 60 Q145 62 157 104 Q139 84 120 92 Q108 72 95 90 Q72 78 43 104 Z" fill="#9ccfe4"/>
  <path d="M68 124 Q78 132 88 124" stroke="#4d6f92" stroke-width="3.4" fill="none" stroke-linecap="round"/>
  <path d="M112 124 Q122 132 132 124" stroke="#4d6f92" stroke-width="3.4" fill="none" stroke-linecap="round"/>
  <ellipse cx="61" cy="137" rx="10" ry="5" fill="#ffa8c2" opacity="0.5"/>
  <ellipse cx="139" cy="137" rx="10" ry="5" fill="#ffa8c2" opacity="0.5"/>
  <path d="M96 144 Q100 147 104 144" stroke="#c46a89" stroke-width="2.4" fill="none" stroke-linecap="round"/>
  <path d="M164 58 l3 8 8 3 -8 3 -3 8 -3 -8 -8 -3 8 -3 Z" fill="#ffe08a"/>
</svg>
"##;

const CHARACTER_LEFT: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" width="120" height="180" viewBox="0 0 120 180">
  <defs>
    <linearGradient id="hair" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ffb6d4"/>
      <stop offset="1" stop-color="#ff74a8"/>
    </linearGradient>
    <linearGradient id="dress" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ffffff"/>
      <stop offset="1" stop-color="#ffd0e4"/>
    </linearGradient>
  </defs>
  <ellipse cx="60" cy="174" rx="32" ry="5" fill="#e9c9d9" opacity="0.55"/>
  <path d="M33 180 Q33 138 60 132 Q87 138 87 180 Z" fill="url(#dress)" stroke="#ffa9cb" stroke-width="2"/>
  <path d="M48 133 L60 151 L72 133 Z" fill="#ff9fc4"/>
  <path d="M36 149 Q21 151 22 165" fill="none" stroke="#ffc9df" stroke-width="9" stroke-linecap="round"/>
  <path d="M84 149 Q99 151 98 165" fill="none" stroke="#ffc9df" stroke-width="9" stroke-linecap="round"/>
  <path d="M28 62 L24 29 Q44 38 50 54 Z" fill="#ff87b5" stroke="#ff639b" stroke-width="1.5"/>
  <path d="M92 62 L96 29 Q76 38 70 54 Z" fill="#ff87b5" stroke="#ff639b" stroke-width="1.5"/>
  <path d="M31 57 L30 40 Q40 45 44 55 Z" fill="#ffc0d8"/>
  <path d="M89 57 L90 40 Q80 45 76 55 Z" fill="#ffc0d8"/>
  <ellipse cx="60" cy="88" rx="35" ry="37" fill="url(#hair)"/>
  <ellipse cx="60" cy="94" rx="29" ry="30" fill="#fff9fc"/>
  <path d="M31 79 Q39 54 60 54 Q81 54 89 79 Q76 67 67 74 Q60 63 52 75 Q42 67 31 79 Z" fill="url(#hair)"/>
  <path d="M32 80 Q35 63 45 57 Q40 72 38 87 Z" fill="url(#hair)"/>
  <path d="M88 80 Q85 63 75 57 Q80 72 82 87 Z" fill="url(#hair)"/>
  <ellipse cx="49" cy="95" rx="5.5" ry="7.5" fill="#8b4d78"/>
  <ellipse cx="71" cy="95" rx="5.5" ry="7.5" fill="#8b4d78"/>
  <circle cx="51" cy="92" r="2" fill="#ffffff"/>
  <circle cx="73" cy="92" r="2" fill="#ffffff"/>
  <circle cx="47" cy="98" r="1" fill="#ffffff" opacity="0.8"/>
  <circle cx="69" cy="98" r="1" fill="#ffffff" opacity="0.8"/>
  <ellipse cx="41" cy="105" rx="6.5" ry="3.4" fill="#ff9dbd" opacity="0.55"/>
  <ellipse cx="79" cy="105" rx="6.5" ry="3.4" fill="#ff9dbd" opacity="0.55"/>
  <path d="M56 106 Q60 111 64 106" fill="none" stroke="#c96b91" stroke-width="2" stroke-linecap="round"/>
  <path d="M22 164 C28 155 35 161 22 173 C9 161 16 155 22 164 Z" fill="#ffc8dd"/>
  <circle cx="100" cy="70" r="3" fill="#ffe08d"/>
  <circle cx="14" cy="110" r="2.5" fill="#ffd4e6"/>
</svg>
"##;

const CHARACTER_RIGHT: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" width="120" height="180" viewBox="0 0 120 180">
  <defs>
    <linearGradient id="hair" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#c3bcff"/>
      <stop offset="1" stop-color="#8f86e6"/>
    </linearGradient>
    <linearGradient id="dress" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ffffff"/>
      <stop offset="1" stop-color="#d2e9ff"/>
    </linearGradient>
  </defs>
  <ellipse cx="60" cy="174" rx="32" ry="5" fill="#cfd5eb" opacity="0.55"/>
  <path d="M33 180 Q33 138 60 132 Q87 138 87 180 Z" fill="url(#dress)" stroke="#a9c6f0" stroke-width="2"/>
  <path d="M48 133 L60 151 L72 133 Z" fill="#9fcaf2"/>
  <path d="M36 149 Q21 151 22 165" fill="none" stroke="#d8ecff" stroke-width="9" stroke-linecap="round"/>
  <path d="M84 149 Q99 151 98 165" fill="none" stroke="#d8ecff" stroke-width="9" stroke-linecap="round"/>
  <ellipse cx="60" cy="88" rx="35" ry="37" fill="url(#hair)"/>
  <ellipse cx="60" cy="94" rx="29" ry="30" fill="#fffafd"/>
  <path d="M31 79 Q39 54 60 54 Q81 54 89 79 Q76 67 67 74 Q60 63 52 75 Q42 67 31 79 Z" fill="url(#hair)"/>
  <path d="M32 80 Q35 63 45 57 Q40 72 38 87 Z" fill="url(#hair)"/>
  <path d="M88 80 Q85 63 75 57 Q80 72 82 87 Z" fill="url(#hair)"/>
  <path d="M82 52 l3 7 7 3 -7 3 -3 7 -3 -7 -7 -3 7 -3 Z" fill="#ffe08d"/>
  <ellipse cx="49" cy="95" rx="5.5" ry="7.5" fill="#5c5a9c"/>
  <ellipse cx="71" cy="95" rx="5.5" ry="7.5" fill="#5c5a9c"/>
  <circle cx="51" cy="92" r="2" fill="#ffffff"/>
  <circle cx="73" cy="92" r="2" fill="#ffffff"/>
  <circle cx="47" cy="98" r="1" fill="#ffffff" opacity="0.8"/>
  <circle cx="69" cy="98" r="1" fill="#ffffff" opacity="0.8"/>
  <ellipse cx="41" cy="105" rx="6.5" ry="3.4" fill="#ffb3cd" opacity="0.5"/>
  <ellipse cx="79" cy="105" rx="6.5" ry="3.4" fill="#ffb3cd" opacity="0.5"/>
  <path d="M56 106 Q60 111 64 106" fill="none" stroke="#8a78b8" stroke-width="2" stroke-linecap="round"/>
  <path d="M97 164 l3 7 7 3 -7 3 -3 7 -3 -7 -7 -3 7 -3 Z" fill="#ffe4a3"/>
  <circle cx="18" cy="70" r="3" fill="#ffd5e7"/>
</svg>
"##;

const PETAL: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">
  <defs>
    <linearGradient id="p" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#fff0f5"/>
      <stop offset="1" stop-color="#ff9fbe"/>
    </linearGradient>
  </defs>
  <path d="M16 2 C25 7 30 14 16 30 C2 14 7 7 16 2 Z" fill="url(#p)"/>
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
        (
            "icon/heart.svg",
            "<path d=\"M12 21S3 15 3 9a5 5 0 0 1 9-3 5 5 0 0 1 9 3c0 6-9 12-9 12Z\" fill=\"currentColor\" stroke=\"none\"/>",
        ),
    ]
}

const CIRCUMFERENCE: f32 = 678.584; // 2 * PI * 108

fn ring_svg(accent: &str, track: &str, percent: u32) -> Option<String> {
    if !is_hex_color(accent) || !is_hex_color(track) {
        return None;
    }
    let percent = percent.min(100);
    let dash = CIRCUMFERENCE * percent as f32 / 100.0;
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"256\" height=\"256\" viewBox=\"0 0 256 256\">\
           <defs><linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\
             <stop offset=\"0\" stop-color=\"#{accent}\"/>\
             <stop offset=\"1\" stop-color=\"#ffe4f0\"/>\
           </linearGradient></defs>\
           <circle cx=\"128\" cy=\"128\" r=\"108\" fill=\"none\" stroke=\"#{track}\" stroke-width=\"11\" opacity=\"0.35\"/>\
           <circle cx=\"128\" cy=\"128\" r=\"108\" fill=\"none\" stroke=\"url(#g)\" stroke-width=\"11\" \
             stroke-linecap=\"round\" stroke-dasharray=\"{dash:.2} {CIRCUMFERENCE:.2}\" \
             transform=\"rotate(-90 128 128)\"/>\
         </svg>"
    ))
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub struct AnimeAssets;

impl AssetSource for AnimeAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let svg = match path {
            "mascot-focus.svg" => Cow::Borrowed(MASCOT_FOCUS.as_bytes()),
            "mascot-break.svg" => Cow::Borrowed(MASCOT_BREAK.as_bytes()),
            "character-left.png" => {
                Cow::Borrowed(include_bytes!("../assets/character-left.png").as_slice())
            }
            "character-right.png" => {
                Cow::Borrowed(include_bytes!("../assets/character-right.png").as_slice())
            }
            "character-left.svg" => Cow::Borrowed(CHARACTER_LEFT.as_bytes()),
            "character-right.svg" => Cow::Borrowed(CHARACTER_RIGHT.as_bytes()),
            "petal.svg" => Cow::Borrowed(PETAL.as_bytes()),
            "sparkle.svg" => Cow::Borrowed(SPARKLE.as_bytes()),
            path if path.starts_with("ring/") => {
                let parts: Vec<_> = path.trim_end_matches(".svg").split('/').collect();
                if parts.len() != 3 {
                    return Ok(None);
                }
                let Some(percent) = parts[2].parse::<u32>().ok() else {
                    return Ok(None);
                };
                let Some(ring) = ring_svg(parts[0], parts[1], percent) else {
                    return Ok(None);
                };
                Cow::Owned(ring.into_bytes())
            }
            path if path.starts_with("icon/") => {
                let Some((_, body)) = icons().iter().find(|(name, _)| *name == path) else {
                    return Ok(None);
                };
                Cow::Owned(icon(body).into_bytes())
            }
            _ => return Ok(None),
        };
        Ok(Some(svg))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(icons()
            .iter()
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}
