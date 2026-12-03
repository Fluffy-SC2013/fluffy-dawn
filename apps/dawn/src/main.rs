#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use dawn_ui::DawnAppView;
use gpui::{
    App, AppContext, Bounds, QuitMode, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.set_app_identity("fluffy.dawn", "fluffy dawn");
            let bounds = Bounds::centered(None, size(px(1200.), px(780.)), cx);
            let options = WindowOptions::default()
                .window_bounds(WindowBounds::Windowed(bounds))
                .window_min_size(size(px(1000.), px(640.)))
                .titlebar(Some(TitlebarOptions {
                    title: Some("fluffy-dawn".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }));

            cx.open_window(options, |_window, cx| cx.new(|_cx| DawnAppView::new()))
                .expect("failed to open fluffy-dawn window");
            cx.activate(true);
        });
}
