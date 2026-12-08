//! Pure Pomodoro timer engine. It has no UI or platform dependencies so it can
//! be unit tested in isolation and reused by other front ends.

use std::time::Duration;

use serde::{Deserialize, Serialize};

pub const MIN_MINUTES: u64 = 1;
pub const MAX_MINUTES: u64 = 180;
pub const MAX_CYCLES: u64 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Focus,
    ShortBreak,
    LongBreak,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Focus => "Focus",
            Self::ShortBreak => "Short Break",
            Self::LongBreak => "Long Break",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Focus => "FOCUS",
            Self::ShortBreak => "BREAK",
            Self::LongBreak => "LONG BREAK",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimerSettings {
    pub focus_minutes: u64,
    pub short_break_minutes: u64,
    pub long_break_minutes: u64,
    pub cycles_before_long_break: u64,
    pub auto_start_next: bool,
}

impl Default for TimerSettings {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            cycles_before_long_break: 4,
            auto_start_next: true,
        }
    }
}

impl TimerSettings {
    /// Keep values inside a sane range after loading from disk or UI edits.
    pub fn sanitized(mut self) -> Self {
        self.focus_minutes = self.focus_minutes.clamp(MIN_MINUTES, MAX_MINUTES);
        self.short_break_minutes = self.short_break_minutes.clamp(MIN_MINUTES, MAX_MINUTES);
        self.long_break_minutes = self.long_break_minutes.clamp(MIN_MINUTES, MAX_MINUTES);
        self.cycles_before_long_break = self.cycles_before_long_break.clamp(1, MAX_CYCLES);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimerEvent {
    /// A phase reached zero. `next` is the phase that follows it.
    Completed { finished: Mode, next: Mode },
}

#[derive(Clone, Debug)]
pub struct PomodoroEngine {
    pub settings: TimerSettings,
    pub mode: Mode,
    pub remaining: Duration,
    pub total: Duration,
    pub completed_focus: usize,
    pub total_focus_sessions: usize,
    pub running: bool,
}

impl PomodoroEngine {
    pub fn new(settings: TimerSettings) -> Self {
        let settings = settings.sanitized();
        let total = duration_for(&settings, Mode::Focus);
        Self {
            settings,
            mode: Mode::Focus,
            remaining: total,
            total,
            completed_focus: 0,
            total_focus_sessions: 0,
            running: false,
        }
    }

    pub fn duration_for(settings: &TimerSettings, mode: Mode) -> Duration {
        duration_for(settings, mode)
    }

    pub fn start(&mut self) {
        if self.remaining.is_zero() {
            self.remaining = self.total;
        }
        self.running = true;
    }

    pub fn pause(&mut self) {
        self.running = false;
    }

    pub fn toggle(&mut self) -> bool {
        if self.running {
            self.pause();
        } else {
            self.start();
        }
        self.running
    }

    pub fn reset(&mut self) {
        self.mode = Mode::Focus;
        self.completed_focus = 0;
        self.total = duration_for(&self.settings, self.mode);
        self.remaining = self.total;
        self.running = false;
    }

    pub fn progress(&self) -> f32 {
        if self.total.is_zero() {
            return 0.0;
        }
        let elapsed = self.total.saturating_sub(self.remaining);
        (elapsed.as_secs_f32() / self.total.as_secs_f32()).clamp(0.0, 1.0)
    }

    pub fn clock(&self) -> String {
        let seconds = self.remaining.as_secs();
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    }

    /// Apply elapsed wall-clock time. Returns every phase boundary that was
    /// crossed (usually zero or one). The guard prevents a huge jump after the
    /// machine wakes from sleep from locking up the UI.
    pub fn advance(&mut self, elapsed: Duration) -> Vec<TimerEvent> {
        if !self.running || elapsed.is_zero() {
            return Vec::new();
        }

        let mut left = elapsed;
        let mut events = Vec::new();

        for _ in 0..128 {
            if left < self.remaining {
                break;
            }

            left -= self.remaining;
            let finished = self.mode;
            if finished == Mode::Focus {
                self.completed_focus += 1;
                self.total_focus_sessions += 1;
            }
            let next = self.next_mode(finished);
            events.push(TimerEvent::Completed { finished, next });

            self.mode = next;
            self.total = duration_for(&self.settings, next);
            self.remaining = self.total;

            if !self.settings.auto_start_next {
                self.running = false;
                break;
            }
        }

        if self.running {
            self.remaining = self.remaining.saturating_sub(left);
            if self.remaining.is_zero() {
                self.remaining = duration_for(&self.settings, self.mode);
            }
        }

        events
    }

    /// Skip the current phase without counting it as a completed focus session.
    pub fn skip(&mut self) -> TimerEvent {
        let finished = self.mode;
        let next = match finished {
            Mode::Focus => {
                if self.completed_focus > 0
                    && self.completed_focus % self.settings.cycles_before_long_break as usize == 0
                {
                    Mode::LongBreak
                } else {
                    Mode::ShortBreak
                }
            }
            Mode::ShortBreak | Mode::LongBreak => Mode::Focus,
        };
        self.mode = next;
        self.total = duration_for(&self.settings, next);
        self.remaining = self.total;
        TimerEvent::Completed { finished, next }
    }

    /// Re-read durations after the user changes settings, keeping progress.
    pub fn apply_settings(&mut self, settings: TimerSettings) {
        let settings = settings.sanitized();
        if settings != self.settings {
            let progress = self.progress();
            self.settings = settings;
            self.total = duration_for(&self.settings, self.mode);
            self.remaining = self
                .total
                .saturating_sub(Duration::from_secs_f32(progress * self.total.as_secs_f32()));
        }
    }

    fn next_mode(&self, finished: Mode) -> Mode {
        match finished {
            Mode::Focus => {
                if self.completed_focus % self.settings.cycles_before_long_break as usize == 0 {
                    Mode::LongBreak
                } else {
                    Mode::ShortBreak
                }
            }
            Mode::ShortBreak | Mode::LongBreak => Mode::Focus,
        }
    }
}

fn duration_for(settings: &TimerSettings, mode: Mode) -> Duration {
    let minutes = match mode {
        Mode::Focus => settings.focus_minutes,
        Mode::ShortBreak => settings.short_break_minutes,
        Mode::LongBreak => settings.long_break_minutes,
    };
    Duration::from_secs(minutes * 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> TimerSettings {
        TimerSettings {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            cycles_before_long_break: 4,
            auto_start_next: true,
        }
    }

    #[test]
    fn starts_in_focus_with_full_duration() {
        let engine = PomodoroEngine::new(settings());
        assert_eq!(engine.mode, Mode::Focus);
        assert_eq!(engine.clock(), "25:00");
        assert!(!engine.running);
        assert_eq!(engine.progress(), 0.0);
    }

    #[test]
    fn pause_and_resume_keeps_remaining_time() {
        let mut engine = PomodoroEngine::new(settings());
        engine.start();
        engine.advance(Duration::from_secs(60));
        engine.pause();
        assert_eq!(engine.clock(), "24:00");
        assert!(engine.advance(Duration::from_secs(30)).is_empty());
        engine.start();
        engine.advance(Duration::from_secs(30));
        assert_eq!(engine.clock(), "23:30");
    }

    #[test]
    fn focus_finishes_into_short_break() {
        let mut engine = PomodoroEngine::new(settings());
        engine.start();
        let events = engine.advance(Duration::from_secs(25 * 60));
        assert_eq!(
            events,
            vec![TimerEvent::Completed {
                finished: Mode::Focus,
                next: Mode::ShortBreak,
            }]
        );
        assert_eq!(engine.mode, Mode::ShortBreak);
        assert_eq!(engine.clock(), "05:00");
        assert_eq!(engine.completed_focus, 1);
    }

    #[test]
    fn every_fourth_focus_starts_long_break() {
        let mut engine = PomodoroEngine::new(settings());
        engine.start();
        engine.advance(Duration::from_secs(25 * 60));
        engine.advance(Duration::from_secs(5 * 60));
        engine.advance(Duration::from_secs(25 * 60));
        engine.advance(Duration::from_secs(5 * 60));
        engine.advance(Duration::from_secs(25 * 60));
        engine.advance(Duration::from_secs(5 * 60));
        engine.advance(Duration::from_secs(25 * 60));
        assert_eq!(engine.mode, Mode::LongBreak);
        assert_eq!(engine.clock(), "15:00");
        assert_eq!(engine.completed_focus, 4);
    }

    #[test]
    fn multiple_boundaries_crossed_after_sleep() {
        let mut engine = PomodoroEngine::new(settings());
        engine.start();
        let events = engine.advance(Duration::from_secs(40 * 60));
        assert_eq!(events.len(), 2);
        assert!(matches!(
            events[0],
            TimerEvent::Completed {
                finished: Mode::Focus,
                ..
            }
        ));
        assert!(matches!(
            events[1],
            TimerEvent::Completed {
                finished: Mode::ShortBreak,
                ..
            }
        ));
        assert_eq!(engine.mode, Mode::Focus);
        assert_eq!(engine.clock(), "15:00");
    }

    #[test]
    fn no_auto_start_stops_at_boundary() {
        let mut config = settings();
        config.auto_start_next = false;
        let mut engine = PomodoroEngine::new(config);
        engine.start();
        engine.advance(Duration::from_secs(25 * 60));
        assert!(!engine.running);
        assert_eq!(engine.mode, Mode::ShortBreak);
        assert_eq!(engine.clock(), "05:00");
    }

    #[test]
    fn reset_clears_cycle() {
        let mut engine = PomodoroEngine::new(settings());
        engine.start();
        engine.advance(Duration::from_secs(25 * 60));
        engine.reset();
        assert_eq!(engine.mode, Mode::Focus);
        assert_eq!(engine.completed_focus, 0);
        assert_eq!(engine.clock(), "25:00");
    }

    #[test]
    fn settings_are_clamped() {
        let config = TimerSettings {
            focus_minutes: 0,
            short_break_minutes: 999,
            long_break_minutes: 15,
            cycles_before_long_break: 0,
            auto_start_next: false,
        }
        .sanitized();
        assert_eq!(config.focus_minutes, MIN_MINUTES);
        assert_eq!(config.short_break_minutes, MAX_MINUTES);
        assert_eq!(config.cycles_before_long_break, 1);
    }
}
