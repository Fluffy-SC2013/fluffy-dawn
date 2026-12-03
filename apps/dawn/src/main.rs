#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use dawn_ui::DawnAppView;
use gpui::{
    App, AppContext, Bounds, QuitMode, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1060.), px(600.)), cx);
            let options = WindowOptions::default()
                .window_bounds(WindowBounds::Windowed(bounds))
                .window_min_size(size(px(900.), px(560.)))
                .titlebar(Some(TitlebarOptions {
                    title: Some("fluffy-dawn".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }));

            cx.open_window(options, |_window, cx| cx.new(|_cx| DawnAppView::new()))
                .expect("failed to open fluffy-dawn window");
            cx.activate(true);
        });
}
