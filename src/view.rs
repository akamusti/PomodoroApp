//! The GPUI view: layout, styling and interaction. Timer logic lives in
//! `timer.rs`, platform integration in `platform.rs`.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use gpui::{
    Context, Div, ElementId, FontWeight, Hsla, KeyBinding, Stateful, Timer, Window, WindowHandle,
    actions, div, img, linear_color_stop, linear_gradient, prelude::*, px, svg,
};

use crate::{
    config::Settings,
    platform::{Cue, Tray, TrayAction},
    theme::Theme,
    timer::{Mode, PomodoroEngine, TimerEvent},
};

actions!(pomodoro, [ToggleTimer, ResetTimer, SkipPhase, ToggleTheme]);

/// One icon size everywhere keeps the controls visually consistent.
const ICON_BUTTON_SIZE: f32 = 36.0;
const ICON_SIZE: f32 = 16.0;

pub fn key_bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("space", ToggleTimer, Some("Pomodoro")),
        KeyBinding::new("r", ResetTimer, Some("Pomodoro")),
        KeyBinding::new("s", SkipPhase, Some("Pomodoro")),
        KeyBinding::new("t", ToggleTheme, Some("Pomodoro")),
    ]
}

#[derive(Clone, Copy)]
enum SettingField {
    Focus,
    ShortBreak,
    LongBreak,
    Cycles,
}

#[derive(Clone, Copy)]
enum Flag {
    Sound,
    Notifications,
    DarkMode,
    AutoStart,
    Tray,
}

pub struct PomodoroView {
    engine: PomodoroEngine,
    settings: Settings,
    tray: Tray,
    minimize_to_tray: Arc<AtomicBool>,
    show_settings: bool,
    last_tick: Instant,
    last_second: u64,
    window: Option<WindowHandle<PomodoroView>>,
}

impl PomodoroView {
    pub fn new(tray: Tray, minimize_to_tray: Arc<AtomicBool>, cx: &mut Context<Self>) -> Self {
        let settings = Settings::load();
        let engine = PomodoroEngine::new(settings.timer.clone());
        let tray_title = format!("{} {}", engine.mode.short_label(), engine.clock());
        tray.set_title(&tray_title);

        cx.spawn(async move |view, cx| {
            loop {
                Timer::after(Duration::from_millis(250)).await;
                let _ = view.update(cx, |this, cx| this.tick(cx));
            }
        })
        .detach();

        Self {
            engine,
            settings,
            tray,
            minimize_to_tray,
            show_settings: false,
            last_tick: Instant::now(),
            last_second: u64::MAX,
            window: None,
        }
    }

    pub fn set_window(&mut self, window: WindowHandle<Self>) {
        self.window = Some(window);
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick);
        self.last_tick = now;

        for event in self.engine.advance(elapsed) {
            self.handle_event(event, cx);
        }
        for action in self.tray.poll() {
            self.handle_tray_action(action, cx);
        }

        let seconds = self.engine.remaining.as_secs();
        if seconds != self.last_second {
            self.last_second = seconds;
            self.tray.set_title(&format!(
                "{} {}",
                self.engine.mode.short_label(),
                self.engine.clock()
            ));
            cx.notify();
        }
    }

    fn handle_event(&mut self, event: TimerEvent, cx: &mut Context<Self>) {
        let (title, body) = match event {
            TimerEvent::Completed {
                finished: Mode::Focus,
                next,
            } => (
                "Focus complete — nice work!".to_owned(),
                format!("Time for a {}.", next.label().to_lowercase()),
            ),
            TimerEvent::Completed {
                finished: Mode::ShortBreak,
                next,
            } => (
                "Break is over".to_owned(),
                format!(
                    "Back to {} when you are ready.",
                    next.label().to_lowercase()
                ),
            ),
            TimerEvent::Completed {
                finished: Mode::LongBreak,
                next,
            } => (
                "Long break finished".to_owned(),
                format!("Ready for another {} session?", next.label().to_lowercase()),
            ),
        };
        if self.settings.sound_enabled {
            crate::platform::play_cue(Cue::PhaseEnd);
            crate::platform::play_cue(Cue::PhaseStart);
        }
        crate::platform::notify(&title, &body, self.settings.notifications_enabled);
        cx.notify();
    }

    fn handle_tray_action(&mut self, action: TrayAction, cx: &mut Context<Self>) {
        match action {
            TrayAction::Toggle => {
                self.engine.toggle();
                self.click();
                cx.notify();
            }
            TrayAction::Reset => {
                self.engine.reset();
                cx.notify();
            }
            TrayAction::Skip => {
                let event = self.engine.skip();
                self.handle_event(event, cx);
            }
            TrayAction::Show => {
                if let Some(window) = self.window.clone() {
                    let _ = window.update(cx, |_, window, _| window.activate_window());
                }
            }
            TrayAction::Quit => cx.quit(),
        }
    }

    fn click(&self) {
        if self.settings.sound_enabled {
            crate::platform::play_cue(Cue::Click);
        }
    }

    fn toggle_timer(&mut self, _: &ToggleTimer, _: &mut Window, cx: &mut Context<Self>) {
        self.engine.toggle();
        self.click();
        cx.notify();
    }

    fn reset_timer(&mut self, _: &ResetTimer, _: &mut Window, cx: &mut Context<Self>) {
        self.engine.reset();
        cx.notify();
    }

    fn skip_phase(&mut self, _: &SkipPhase, _: &mut Window, cx: &mut Context<Self>) {
        let event = self.engine.skip();
        self.handle_event(event, cx);
    }

    fn toggle_theme(&mut self, _: &ToggleTheme, _: &mut Window, cx: &mut Context<Self>) {
        self.settings.dark_mode = !self.settings.dark_mode;
        self.settings.save();
        cx.notify();
    }

    fn adjust(&mut self, field: SettingField, delta: i64, cx: &mut Context<Self>) {
        let timer = &mut self.settings.timer;
        match field {
            SettingField::Focus => timer.focus_minutes = change(timer.focus_minutes, delta),
            SettingField::ShortBreak => {
                timer.short_break_minutes = change(timer.short_break_minutes, delta)
            }
            SettingField::LongBreak => {
                timer.long_break_minutes = change(timer.long_break_minutes, delta)
            }
            SettingField::Cycles => {
                timer.cycles_before_long_break = change(timer.cycles_before_long_break, delta)
            }
        }
        *timer = timer.clone().sanitized();
        self.engine.apply_settings(timer.clone());
        self.settings.save();
        self.click();
        cx.notify();
    }

    fn toggle_flag(&mut self, flag: Flag, cx: &mut Context<Self>) {
        match flag {
            Flag::Sound => self.settings.sound_enabled = !self.settings.sound_enabled,
            Flag::Notifications => {
                self.settings.notifications_enabled = !self.settings.notifications_enabled
            }
            Flag::DarkMode => self.settings.dark_mode = !self.settings.dark_mode,
            Flag::AutoStart => {
                self.settings.timer.auto_start_next = !self.settings.timer.auto_start_next
            }
            Flag::Tray => self.settings.minimize_to_tray = !self.settings.minimize_to_tray,
        }
        self.minimize_to_tray
            .store(self.settings.minimize_to_tray, Ordering::Relaxed);
        self.settings.save();
        self.click();
        cx.notify();
    }

    fn select_mode(&mut self, mode: Mode) {
        if self.engine.mode == mode {
            return;
        }
        self.engine.mode = mode;
        self.engine.total = PomodoroEngine::duration_for(&self.settings.timer, mode);
        self.engine.remaining = self.engine.total;
        self.engine.running = false;
    }

    fn chip(&self, mode: Mode, theme: Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.engine.mode == mode;
        div()
            .id(("mode", mode as usize))
            .h(px(32.0))
            .px_4()
            .rounded_lg()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .bg(if active {
                theme.accent
            } else {
                theme.surface_alt
            })
            .text_color(if active {
                theme.on_accent
            } else {
                theme.muted
            })
            .border_1()
            .border_color(if active {
                theme.accent
            } else {
                theme.border
            })
            .hover(|style| style.opacity(0.85))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.select_mode(mode);
                this.click();
                cx.notify();
            }))
            .child(mode.label())
    }

    fn icon_button(
        &self,
        id: impl Into<ElementId>,
        path: &'static str,
        theme: Theme,
        color: Hsla,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .size(px(ICON_BUTTON_SIZE))
            .rounded_lg()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .bg(theme.surface_alt)
            .border_1()
            .border_color(theme.border)
            .hover(|style| style.bg(theme.accent_soft))
            .active(|style| style.opacity(0.7))
            .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
            .child(svg().path(path).size(px(ICON_SIZE)).text_color(color))
    }

    fn dial(&self, theme: Theme) -> impl IntoElement {
        let percent = (self.engine.progress() * 100.0) as u32;
        let track = format!("ring-track/{}.svg", theme.track_hex);
        let progress = format!(
            "ring-progress/{}/{}/{}.svg",
            theme.accent_hex, theme.ring_end_hex, percent
        );
        let (label, hint) = match (self.engine.running, self.engine.mode) {
            (true, Mode::Focus) => ("FOCUS · 集中", "in session · eyes on the work"),
            (true, Mode::ShortBreak) => ("SHORT BREAK · 休憩", "look away · stretch"),
            (true, Mode::LongBreak) => ("LONG BREAK · 長休憩", "lights down · step away"),
            (false, Mode::Focus) => ("FOCUS · 集中", "ready when you are"),
            (false, Mode::ShortBreak) => ("SHORT BREAK · 休憩", "ready when you are"),
            (false, Mode::LongBreak) => ("LONG BREAK · 長休憩", "ready when you are"),
        };

        div()
            .relative()
            .w_full()
            .h(px(260.0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div().absolute().child(
                    svg()
                        .path(track)
                        .size(px(240.0))
                        .text_color(theme.track()),
                ),
            )
            .child(
                div().absolute().child(
                    svg()
                        .path(progress)
                        .size(px(240.0))
                        .text_color(theme.accent),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.accent)
                            .child(label),
                    )
                    .child(
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(48.0))
                            .line_height(px(52.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text)
                            .child(self.engine.clock()),
                    )
                    .child(div().text_xs().text_color(theme.muted).child(hint)),
            )
    }

    fn primary_button(&self, theme: Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.engine.running;
        let label = if running {
            "PAUSE"
        } else if self.engine.mode == Mode::Focus {
            "START FOCUS"
        } else {
            "START BREAK"
        };
        div()
            .id("primary-toggle")
            .h(px(46.0))
            .flex_1()
            .rounded_xl()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .cursor_pointer()
            .bg(linear_gradient(
                135.,
                linear_color_stop(theme.accent, 0.),
                linear_color_stop(theme.accent.alpha(0.82), 1.),
            ))
            .text_color(theme.on_accent)
            .font_weight(FontWeight::BOLD)
            .text_size(px(15.0))
            .shadow_sm()
            .hover(|style| style.opacity(0.88))
            .active(|style| style.opacity(0.72))
            .on_click(cx.listener(|this, _, _, cx| {
                this.engine.toggle();
                this.click();
                cx.notify();
            }))
            .child(
                svg()
                    .path(if running {
                        "icon/pause.svg"
                    } else {
                        "icon/play.svg"
                    })
                    .size(px(ICON_SIZE))
                    .text_color(theme.on_accent),
            )
            .child(label)
    }

    fn timer_card(&self, theme: Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let cycles = self.settings.timer.cycles_before_long_break as usize;
        let in_cycle = self.engine.completed_focus % cycles;
        // Right after the final focus of a cycle, show a full set until the
        // long break is over instead of flashing four empty dots.
        let completed = if in_cycle == 0 && self.engine.completed_focus > 0 {
            cycles
        } else {
            in_cycle
        };
        let dots = (0..cycles)
            .map(|index| {
                div()
                    .size(px(8.0))
                    .rounded_full()
                    .bg(if index < completed {
                        theme.accent
                    } else {
                        theme.accent_soft
                    })
                    .into_any_element()
            })
            .collect::<Vec<_>>();

        div()
            .w_full()
            .flex_1()
            .rounded_2xl()
            .p_4()
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .shadow_md()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .child(self.dial(theme))
            .child(div().flex().gap_2().children(dots))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .w_full()
                    .px_2()
                    .mt_1()
                    .child(self.icon_button(
                        "reset",
                        "icon/reset.svg",
                        theme,
                        theme.muted,
                        |this, cx| {
                            this.engine.reset();
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(self.primary_button(theme, cx))
                    .child(self.icon_button(
                        "skip",
                        "icon/skip.svg",
                        theme,
                        theme.muted,
                        |this, cx| {
                            let event = this.engine.skip();
                            this.handle_event(event, cx);
                        },
                        cx,
                    )),
            )
            .into_any_element()
    }

    fn setting_row(
        &self,
        label: &'static str,
        value: String,
        field: SettingField,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .py_1()
            .child(div().text_sm().text_color(theme.text).child(label))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(self.icon_button(
                        ("minus", field as usize),
                        "icon/minus.svg",
                        theme,
                        theme.muted,
                        move |this, cx| this.adjust(field, -1, cx),
                        cx,
                    ))
                    .child(
                        div()
                            .w(px(72.0))
                            .text_center()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.accent)
                            .child(value),
                    )
                    .child(self.icon_button(
                        ("plus", field as usize),
                        "icon/plus.svg",
                        theme,
                        theme.muted,
                        move |this, cx| this.adjust(field, 1, cx),
                        cx,
                    )),
            )
    }

    fn flag_pill(
        &self,
        id: &'static str,
        label: &'static str,
        active: bool,
        theme: Theme,
        flag: Flag,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex_1()
            .h(px(34.0))
            .rounded_lg()
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .bg(if active {
                theme.accent_soft
            } else {
                theme.surface_alt
            })
            .text_color(if active { theme.accent } else { theme.muted })
            .border_1()
            .border_color(if active {
                theme.accent.alpha(0.45)
            } else {
                theme.border
            })
            .hover(|style| style.opacity(0.85))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_flag(flag, cx)))
            .child(label)
    }

    fn settings_card(&self, theme: Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let timer = &self.settings.timer;
        div()
            .w_full()
            .flex_1()
            .rounded_2xl()
            .p_4()
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .shadow_md()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .mb_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.accent)
                            .child("Timer settings"),
                    )
                    .child(div().h(px(2.0)).w(px(32.0)).rounded_full().bg(theme.accent)),
            )
            .child(self.setting_row(
                "Focus",
                format!("{} min", timer.focus_minutes),
                SettingField::Focus,
                theme,
                cx,
            ))
            .child(self.setting_row(
                "Short break",
                format!("{} min", timer.short_break_minutes),
                SettingField::ShortBreak,
                theme,
                cx,
            ))
            .child(self.setting_row(
                "Long break",
                format!("{} min", timer.long_break_minutes),
                SettingField::LongBreak,
                theme,
                cx,
            ))
            .child(self.setting_row(
                "Cycles",
                format!("{}", timer.cycles_before_long_break),
                SettingField::Cycles,
                theme,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .mt_2()
                    .child(self.flag_pill(
                        "auto-start",
                        "Auto start",
                        timer.auto_start_next,
                        theme,
                        Flag::AutoStart,
                        cx,
                    ))
                    .child(self.flag_pill(
                        "sound",
                        "Sound",
                        self.settings.sound_enabled,
                        theme,
                        Flag::Sound,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .mt_2()
                    .child(self.flag_pill(
                        "notifications",
                        "Notifications",
                        self.settings.notifications_enabled,
                        theme,
                        Flag::Notifications,
                        cx,
                    ))
                    .child(self.flag_pill(
                        "tray",
                        "Tray mode",
                        self.settings.minimize_to_tray,
                        theme,
                        Flag::Tray,
                        cx,
                    )),
            )
            .into_any_element()
    }

    fn background_petal(&self, index: usize, theme: Theme) -> impl IntoElement {
        // Kept inside the 520x640 window so no petal is clipped away entirely.
        let (x, y, size, opacity) = match index % 4 {
            0 => (24.0, 104.0, 14.0, 0.42),
            1 => (468.0, 176.0, 10.0, 0.36),
            2 => (32.0, 536.0, 11.0, 0.34),
            _ => (464.0, 560.0, 15.0, 0.4),
        };
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .opacity(opacity)
            .child(
                svg()
                    .path("petal.svg")
                    .size(px(size))
                    .text_color(theme.accent_soft),
            )
    }
}

fn change(value: u64, delta: i64) -> u64 {
    if delta >= 0 {
        value.saturating_add(delta as u64)
    } else {
        value.saturating_sub(delta.unsigned_abs())
    }
}

impl Render for PomodoroView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::new(self.settings.dark_mode, self.engine.mode);
        let petals = (0..4)
            .map(|index| self.background_petal(index, theme).into_any_element())
            .collect::<Vec<_>>();

        div()
            .key_context("Pomodoro")
            .on_action(cx.listener(Self::toggle_timer))
            .on_action(cx.listener(Self::reset_timer))
            .on_action(cx.listener(Self::skip_phase))
            .on_action(cx.listener(Self::toggle_theme))
            .size_full()
            .font_family("Comfortaa")
            .text_color(theme.text)
            .bg(linear_gradient(
                145.,
                linear_color_stop(theme.background_start, 0.),
                linear_color_stop(theme.background_end, 1.),
            ))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .overflow_hidden()
                    .opacity(0.55)
                    .child(img(format!("pattern/{}.svg", theme.pattern_hex)).size_full()),
            )
            .child(
                div()
                    .absolute()
                    .size_full()
                    .overflow_hidden()
                    .children(petals),
            )
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .px_5()
                    .py_4()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .h(px(36.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        svg()
                                            .path("sparkle.svg")
                                            .size(px(12.0))
                                            .text_color(theme.accent),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.muted)
                                            .child("POMODORO"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_1()
                                    .child(self.icon_button(
                                        "sound-toggle",
                                        if self.settings.sound_enabled {
                                            "icon/sound-on.svg"
                                        } else {
                                            "icon/sound-off.svg"
                                        },
                                        theme,
                                        if self.settings.sound_enabled {
                                            theme.accent
                                        } else {
                                            theme.muted
                                        },
                                        |this, cx| this.toggle_flag(Flag::Sound, cx),
                                        cx,
                                    ))
                                    .child(self.icon_button(
                                        "theme-toggle",
                                        if self.settings.dark_mode {
                                            "icon/moon.svg"
                                        } else {
                                            "icon/sun.svg"
                                        },
                                        theme,
                                        if self.settings.dark_mode {
                                            theme.accent
                                        } else {
                                            theme.muted
                                        },
                                        |this, cx| this.toggle_flag(Flag::DarkMode, cx),
                                        cx,
                                    ))
                                    .child(self.icon_button(
                                        "settings-toggle",
                                        "icon/settings.svg",
                                        theme,
                                        if self.show_settings {
                                            theme.accent
                                        } else {
                                            theme.muted
                                        },
                                        |this, cx| {
                                            this.show_settings = !this.show_settings;
                                            cx.notify();
                                        },
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            .gap_2()
                            .py_1()
                            .child(self.chip(Mode::Focus, theme, cx))
                            .child(self.chip(Mode::ShortBreak, theme, cx))
                            .child(self.chip(Mode::LongBreak, theme, cx)),
                    )
                    .child(if self.show_settings {
                        self.settings_card(theme, cx).into_any_element()
                    } else {
                        self.timer_card(theme, cx).into_any_element()
                    })
                    .child(
                        div()
                            .text_center()
                            .text_xs()
                            .text_color(theme.muted)
                            .child(format!(
                                "{} focus · {} break · repeat",
                                self.settings.timer.focus_minutes,
                                self.settings.timer.short_break_minutes
                            )),
                    ),
            )
    }
}
