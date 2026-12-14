mod assets;
mod config;
mod platform;
mod theme;
mod timer;
mod view;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

use crate::{assets::AnimeAssets, config::Settings, platform::Tray, view::PomodoroView};

fn main() {
    Application::new()
        .with_assets(AnimeAssets)
        .run(|cx: &mut App| {
            cx.bind_keys(view::key_bindings());

            let minimize_to_tray = Arc::new(AtomicBool::new(Settings::load().minimize_to_tray));
            let view_minimize_to_tray = Arc::clone(&minimize_to_tray);
            let tray = Tray::new();
            let tray_available = tray.is_available();
            let bounds = Bounds::centered(None, size(px(520.0), px(640.0)), cx);
            let window = cx
                .open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        window_min_size: Some(size(px(520.0), px(640.0))),
                        titlebar: Some(TitlebarOptions {
                            title: Some("Pomodoro — Anime Focus".into()),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    |window, cx| {
                        window.set_app_id("pomodoro-anime");
                        window.on_window_should_close(cx, move |window, _| {
                            if tray_available && minimize_to_tray.load(Ordering::Relaxed) {
                                window.minimize_window();
                                false
                            } else {
                                true
                            }
                        });
                        cx.new(move |cx| PomodoroView::new(tray, view_minimize_to_tray, cx))
                    },
                )
                .expect("failed to open the main window");

            window
                .update(cx, |view, window, _| {
                    if let Some(handle) = window.window_handle().downcast::<PomodoroView>() {
                        view.set_window(handle);
                    }
                })
                .ok();
            cx.activate(true);
        });
}
