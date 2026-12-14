# UI Audit and Remedy

Scope: `src/view.rs`, `src/theme.rs`, `src/assets.rs`, `src/main.rs`.
The app is a fixed-size GPUI window (now 520x640). Findings are ordered by
impact; every item below was addressed in this change.

## Layout and sizing

1. **Icon sizes disagreed inside identical 36 px buttons.** Header controls used
   14 px glyphs, card actions 18 px and settings steppers 13 px. All icon
   buttons now share one 36 px footprint and one 16 px glyph
   (`ICON_BUTTON_SIZE`, `ICON_SIZE` in `view.rs`).
2. **The 30 px header could not contain its 36 px buttons**, so they overflowed
   into the padding above and the gap below. The header is now 36 px tall.
3. **Both cards were fixed at 420 px while their content used only 334 px and
   313 px**, leaving a dead strip and allowing controls to spill out when the
   window was resized. Cards now use `flex_1()` with centred content, and the
   window has a 520x640 minimum size.
4. **Card padding differed** (`p_4` vs `p_5`), shifting every control by 4 px
   when toggling settings. Both cards now use `p_4`.
5. **Chip height (~29 px), pill height (~37 px), icon buttons (36 px) and the
   primary button (46 px)** formed four competing control heights. Chips and
   pills are now 32 px and 34 px, radii were reduced one step, and a single
   gap scale is used.
6. **The 62 px settings value cell** could crowd the stepper with fallback
   font metrics ("180 min"). It is now 72 px.
7. **The settings button had no active state.** Its glyph now uses the accent
   colour while the panel is open.
8. **The last cycle dot disappeared** immediately after the fourth focus
   session. The completed fraction now shows a full set until the long break
   ends.

## Theme, contrast and materials

9. **The palette was explicitly a pastel kawaii set** (pink / sky / lavender)
   with every neutral tinted pink or purple. It was replaced with an "inked
   twilight" palette: warm paper / dusk-navy backgrounds, ink borders, and one
   saturated jewel accent per mode (vermilion, teal, violet) with a matching
   sunset tail.
10. **White-on-pastel contrast failed in dark mode** (about 1.7:1 in the old
    theme) and the icon buttons used a white tint that was invisible on the
    light surface. A dedicated `on_accent` role now keeps text legible on
    filled controls, and icon buttons use the surface/container colours plus a
    real border.
11. **The ring gradient had a hardcoded pink tail**, so break modes faded to
    pink. More importantly, GPUI paints `svg()` elements as monochrome alpha
    masks, so colour stops never reached the screen and the filled track made
    progress indistinguishable. The dial is now two separate masked shapes: a
    muted track and an accent progress arc with a faint glow.
12. **A zero-length dash could paint a stray rounded cap** at 12 o'clock; the
    progress arc is skipped at 0%.
13. **Petal colour was hardcoded pink and one petal sat entirely off-screen.**
    Petals now use `currentColor`, are tinted from the container colour and all
    four stay inside the window. A manga halftone layer adds texture.
14. **Mascot assets existed in three competing systems** (PNG, embedded SVG and
    unused mascot art). Per request, character artwork was removed entirely;
    only the dial, copy and controls remain.
15. **Copy carried kawaii flower glyphs.** Hints and the footer now use dry,
    bilingual slice-of-life microcopy; the clock uses JetBrains Mono digits
    while labels keep Comfortaa. Both families are resolved from system fonts
    through fontconfig, so no font bundling is required.

## Verification

- `cargo check` passes without warnings from this crate.
- `cargo build --release` passes.
- `cargo test --locked` passes.
- Both light and dark themes were captured from a real window and inspected.
