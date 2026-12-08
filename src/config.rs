//! Settings persistence. Paths are always derived from environment variables so
//! no machine-specific location is baked into the source tree.

use std::{env, fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::timer::TimerSettings;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub timer: TimerSettings,
    pub sound_enabled: bool,
    pub notifications_enabled: bool,
    pub dark_mode: bool,
    pub minimize_to_tray: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            timer: TimerSettings::default(),
            sound_enabled: true,
            notifications_enabled: true,
            dark_mode: false,
            minimize_to_tray: true,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        Self::load_from(config_path())
    }

    pub fn load_from(path: PathBuf) -> Self {
        fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
            .unwrap_or_default()
            .sanitized()
    }

    pub fn save(&self) {
        if let Err(error) = self.save_to(config_path()) {
            eprintln!("failed to save Pomodoro settings: {error}");
        }
    }

    pub fn save_to(&self, path: PathBuf) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        let temporary = path.with_extension("json.tmp");
        fs::write(&temporary, json)?;
        fs::rename(temporary, path)
    }

    fn sanitized(mut self) -> Self {
        self.timer = self.timer.sanitized();
        self
    }
}

/// `$XDG_CONFIG_HOME/pomodoro-anime/settings.json`, or the usual
/// `$HOME/.config` fallback. Environment variables keep this portable.
pub fn config_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("pomodoro-anime").join("settings.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_settings() {
        let dir = std::env::temp_dir().join(format!("pomodoro-anime-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let expected = Settings {
            timer: TimerSettings {
                focus_minutes: 30,
                short_break_minutes: 7,
                long_break_minutes: 20,
                cycles_before_long_break: 3,
                auto_start_next: false,
            },
            sound_enabled: false,
            notifications_enabled: true,
            dark_mode: false,
            minimize_to_tray: true,
        };
        expected.save_to(path.clone()).unwrap();
        assert_eq!(Settings::load_from(path), expected);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn invalid_file_falls_back_to_defaults() {
        let dir =
            std::env::temp_dir().join(format!("pomodoro-anime-invalid-{}", std::process::id()));
        let path = dir.join("settings.json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, "not json").unwrap();
        assert_eq!(Settings::load_from(path), Settings::default());
        fs::remove_dir_all(dir).ok();
    }
}
