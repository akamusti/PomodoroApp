# PomodoroApp — Anime Focus Timer

A distraction-free Pomodoro timer for Linux, rewritten from scratch with
[GPUI](https://gpui.rs/) (Zed's GPU-accelerated Rust UI framework). The
interface is an anime-inspired pastel scene with a chibi mascot, sakura
petals, soft gradients, a circular progress dial and light/dark themes.

## Features

- **GPUI native rendering** — no browser engine, no web view, just Rust.
- **Anime UI** — chibi mascot, floating sakura petals, sparkles, Comfortaa
  rounded typography, sakura / sky / lavender accent colors per phase.
- **Classic Pomodoro flow** — focus, short break and long break; configurable
  durations and cycle count; optional auto-start of the next phase.
- **System tray (AppIndicator / KSNI)** — Start/Pause, Skip, Reset, Show and
  Quit; the remaining time is shown in the tray title. Closing the window
  minimizes the app to the tray when that option is enabled.
- **Desktop notifications** — Freedesktop notifications when a phase ends.
- **Audio cues** — short synthesized chimes through PipeWire, PulseAudio or
  ALSA's command-line player. Missing audio hardware is handled silently.
- **Light & dark themes** — toggled in the UI or with `T`.
- **Persistent settings** — stored as JSON under
  `$XDG_CONFIG_HOME/pomodoro-anime/settings.json` (or `$HOME/.config/...`).
- **Low idle cost** — the timer wakes four times per second and only redraws
  when the displayed second changes.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Space` | Start / Pause |
| `R` | Reset the cycle |
| `S` | Skip the current phase |
| `T` | Toggle light / dark theme |

## Build and run

Requires a recent stable Rust toolchain (1.90+) and the GPUI system libraries.

Fedora:

```bash
sudo dnf install wayland-devel libxkbcommon-devel libxkbcommon-x11-devel \
                 fontconfig-devel freetype-devel dbus-devel
cargo run --release
```

Debian / Ubuntu:

```bash
sudo apt install libwayland-dev libxkbcommon-x11-dev libfontconfig1-dev \
                 libfreetype6-dev libx11-dev libdbus-1-dev
cargo run --release
```

Run the unit tests with `cargo test`.

## AppImage download

Download the x86_64 AppImage from [GitHub Releases](https://github.com/akamusti/PomodoroApp/releases/latest), then run:

```bash
chmod +x pomodoro-anime-x86_64.AppImage
./pomodoro-anime-x86_64.AppImage
```

## Desktop installation

```bash
cargo build --release
sudo install -Dm755 target/release/pomodoro-anime /usr/local/bin/pomodoro-anime
sudo install -Dm644 assets/app-icon-128.png \
  /usr/share/icons/hicolor/128x128/apps/pomodoro-anime.png
sudo install -Dm644 assets/app-icon.png \
  /usr/share/icons/hicolor/512x512/apps/pomodoro-anime.png
sudo install -Dm644 pomodoro.desktop \
  /usr/share/applications/pomodoro.desktop
sudo update-desktop-database
```

## Project structure

- `src/timer.rs` — pure timer engine (unit tested, no UI dependencies).
- `src/config.rs` — settings load/save with environment-derived paths.
- `src/assets.rs` — embedded SVG assets and on-demand progress ring generation.
- `src/theme.rs` — light/dark pastel palettes.
- `src/platform.rs` — tray icon, notifications and audio cues.
- `src/view.rs` — GPUI view: layout, styling and interaction.
- `vendor/xattr` — one-line compatibility patch for a transitive GPUI dependency
  (`libc::ENOATTR` was removed in recent `libc` releases).

## Legacy components

`cli/` and `kde-plasmoid/` remain as optional standalone helpers from earlier
releases; the desktop application itself is now the GPUI binary described
above.

## License

See [LICENSE](LICENSE).
