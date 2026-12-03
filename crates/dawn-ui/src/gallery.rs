use super::*;
use std::path::PathBuf;

#[derive(Clone)]
pub(super) struct GalleryImage {
    pub path: PathBuf,
    pub caption: String,
}
pub(super) struct Viewer {
    pub images: Vec<GalleryImage>,
    pub index: usize,
}

impl DawnAppView {
    pub(super) fn close_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.notifications_open = false;
        self.gallery = None;
        self.instance_form = None;
        self.playset_form = None;
        if let Some(focus) = self.return_focus.take() {
            window.focus(&focus, cx);
        }
        cx.notify();
    }
    pub(super) fn gallery_grid(&self, images: Vec<GalleryImage>, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut grid = div().flex_none().flex().flex_col().gap(px(6.));
        let shown = images.len().min(9);
        for row in 0..shown.div_ceil(3) {
            let mut line = div().flex().gap(px(6.));
            for column in 0..3 {
                let index = row * 3 + column;
                if index >= shown {
                    line = line.child(div().flex_1());
                    continue;
                }
                let more = index == 8 && images.len() > 9;
                let all = images.clone();
                let keyboard_images = all.clone();
                let mut tile = div()
                    .id(("gallery-thumbnail", index))
                    .role(gpui::Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .on_key_down(cx.listener(
                        move |this, event: &gpui::KeyDownEvent, window, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                this.return_focus = window.focused(cx);
                                this.gallery = Some(Viewer {
                                    images: keyboard_images.clone(),
                                    index,
                                });
                                window.focus(&this.modal_focus, cx);
                                cx.stop_propagation();
                                cx.notify();
                            }
                        },
                    ))
                    .flex_1()
                    .min_w_0()
                    .h(px(70.))
                    .relative()
                    .rounded_md()
                    .overflow_hidden()
                    .bg(rgb(t.surface_elevated))
                    .cursor_pointer()
                    .border_1()
                    .border_color(rgb(t.border))
                    .hover(move |s| s.border_color(rgb(t.primary)))
                    .focus(move |s| s.border_color(rgb(t.primary)))
                    .child(
                        rounded_image(images[index].path.clone())
                            .rounded_md()
                            .size_full()
                            .object_fit(gpui::ObjectFit::Cover),
                    );
                if more {
                    tile = tile.child(
                        div()
                            .absolute()
                            .inset_0()
                            .size_full()
                            .bg(gpui::rgba(0x000000A8))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .text_size(px(24.))
                            .text_color(gpui::white())
                            .child("…")
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .child(format!("+{}", images.len() - 8)),
                            ),
                    );
                }
                line = line.child(tile.on_click(cx.listener(move |this, _, window, cx| {
                    this.return_focus = window.focused(cx);
                    this.gallery = Some(Viewer {
                        images: all.clone(),
                        index,
                    });
                    window.focus(&this.modal_focus, cx);
                    cx.notify();
                })));
            }
            grid = grid.child(line);
        }
        grid
    }
    pub(super) fn gallery_dialog(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let viewer = self.gallery.as_ref().expect("open viewer");
        let image = &viewer.images[viewer.index];
        let height = (f32::from(window.viewport_size().height) - 120.).max(280.);
        let width = (f32::from(window.viewport_size().width) - 100.).clamp(480., 1160.);
        let controls = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                secondary_button(&self.state.theme, tr("上一张"))
                    .id("gallery-previous")
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(v) = &mut this.gallery {
                            v.index = (v.index + v.images.len() - 1) % v.images.len();
                        }
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_center()
                    .text_size(px(13.))
                    .child(image.caption.clone()),
            )
            .child(
                secondary_button(&self.state.theme, tr("下一张"))
                    .id("gallery-next")
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(v) = &mut this.gallery {
                            v.index = (v.index + 1) % v.images.len();
                        }
                        cx.notify();
                    })),
            );
        modal_backdrop().child(
            div()
                .id("gallery-dialog")
                .role(gpui::Role::Dialog)
                .track_focus(&self.modal_focus)
                .w(px(width))
                .h(px(height))
                .p(px(24.))
                .rounded_xl()
                .bg(rgb(t.surface))
                .border_1()
                .border_color(rgb(t.border))
                .flex()
                .flex_col()
                .gap(px(18.))
                .shadow_lg()
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => this.close_modal(window, cx),
                        "left" => {
                            if let Some(v) = &mut this.gallery {
                                v.index = (v.index + v.images.len() - 1) % v.images.len();
                            }
                            cx.notify();
                        }
                        "right" => {
                            if let Some(v) = &mut this.gallery {
                                v.index = (v.index + 1) % v.images.len();
                            }
                            cx.notify();
                        }
                        "tab" => {
                            window.focus(&this.modal_focus, cx);
                        }
                        _ => {}
                    }
                    cx.stop_propagation();
                }))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!(
                                    "{}  {} / {}",
                                    tr("画廊"),
                                    viewer.index + 1,
                                    viewer.images.len()
                                )),
                        )
                        .child(
                            secondary_button(&self.state.theme, tr("关闭"))
                                .id("gallery-close")
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.close_modal(window, cx)),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .rounded_lg()
                        .overflow_hidden()
                        .bg(rgb(t.bg))
                        .child(
                            rounded_image(image.path.clone())
                                .size_full()
                                .object_fit(gpui::ObjectFit::Contain),
                        ),
                )
                .child(controls.flex_none())
                .child(
                    div()
                        .flex_none()
                        .text_center()
                        .text_size(px(11.))
                        .text_color(rgb(t.text_muted))
                        .child(tr("← / → 翻页 · Esc 关闭")),
                ),
        )
    }
}
pub(super) fn modal_backdrop() -> Div {
    div()
        .absolute()
        .inset_0()
        .bg(gpui::rgba(0x000000B8))
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
}
