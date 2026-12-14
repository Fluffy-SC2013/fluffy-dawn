use super::*;

#[derive(Clone)]
pub(super) struct GalleryImage {
    pub path: gpui::ImageSource,
    pub caption: GalleryCaption,
}
#[derive(Clone)]
pub(super) enum GalleryCaption {
    Content(String),
    CityMap,
    Resource {
        kind: String,
        statistics: dawn_sdk::ResourceStatistics,
    },
}
impl GalleryCaption {
    pub(super) fn label(&self) -> &str {
        match self {
            Self::CityMap => tr("城市地图"),
            Self::Resource { kind, .. } => i18n::resource_name(kind),
            Self::Content(text) => text,
        }
    }
    fn localized(&self) -> String {
        match self {
            Self::CityMap => tr("城市地图 · 根据存档生成，部分建筑可能未显示。").into(),
            Self::Content(text) => text.clone(),
            Self::Resource { kind, statistics } => i18n::resource_caption(kind, statistics),
        }
    }
}
#[derive(Debug)]
struct ImageTransform {
    zoom: f32,
    pan: [f32; 2],
}
impl Default for ImageTransform {
    fn default() -> Self {
        Self {
            zoom: 1.,
            pan: [0.; 2],
        }
    }
}
impl ImageTransform {
    fn clamp(&mut self, base: [f32; 2], viewport: [f32; 2]) {
        for axis in 0..2 {
            let limit = ((base[axis] * self.zoom - viewport[axis]) / 2.).max(0.);
            self.pan[axis] = self.pan[axis].clamp(-limit, limit);
        }
    }
    fn zoom_to(&mut self, zoom: f32, anchor: [f32; 2], base: [f32; 2], viewport: [f32; 2]) {
        let zoom = zoom.clamp(1., 4.);
        let ratio = zoom / self.zoom;
        for axis in 0..2 {
            self.pan[axis] = anchor[axis] - (anchor[axis] - self.pan[axis]) * ratio;
        }
        self.zoom = zoom;
        self.clamp(base, viewport);
    }
}
pub(super) struct Viewer {
    pub images: Vec<GalleryImage>,
    pub index: usize,
    transform: ImageTransform,
    viewport: Option<gpui::Bounds<gpui::Pixels>>,
    drag_start: Option<gpui::Point<gpui::Pixels>>,
    drag_last: Option<gpui::Point<gpui::Pixels>>,
}
impl Viewer {
    pub(super) fn new(images: Vec<GalleryImage>, index: usize) -> Self {
        Self {
            images,
            index,
            transform: ImageTransform::default(),
            viewport: None,
            drag_start: None,
            drag_last: None,
        }
    }
    fn sizes(&self) -> ([f32; 2], [f32; 2]) {
        let viewport = self.viewport.map_or([1., 1.], |b| {
            [f32::from(b.size.width), f32::from(b.size.height)]
        });
        let base = if matches!(
            self.images[self.index].caption,
            GalleryCaption::CityMap | GalleryCaption::Resource { .. }
        ) {
            [viewport[0].min(viewport[1]); 2]
        } else {
            viewport
        };
        (base, viewport)
    }
    fn reset_view(&mut self) {
        self.transform = ImageTransform::default();
        self.drag_start = None;
        self.drag_last = None;
    }
    fn navigate(&mut self, delta: isize) {
        self.index = (self.index as isize + delta).rem_euclid(self.images.len() as isize) as usize;
        self.reset_view();
    }
    fn zoom_by(&mut self, factor: f32, position: Option<gpui::Point<gpui::Pixels>>) {
        let anchor = match (self.viewport, position) {
            (Some(bounds), Some(position)) => [
                f32::from(position.x - bounds.origin.x - bounds.size.width / 2.),
                f32::from(position.y - bounds.origin.y - bounds.size.height / 2.),
            ],
            _ => [0., 0.],
        };
        let (base, viewport) = self.sizes();
        self.transform
            .zoom_to(self.transform.zoom * factor, anchor, base, viewport);
        self.drag_start = None;
        self.drag_last = None;
    }
}

impl DawnAppView {
    pub(super) fn close_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal_closing {
            return;
        }
        if let Some(focus) = self.return_focus.take() {
            window.focus(&focus, cx);
        }
        if !self.state.settings.motion {
            self.finish_modal_close();
            cx.notify();
            return;
        }
        self.modal_closing = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(millis(motion::CLOSE_MS))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.finish_modal_close();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn finish_modal_close(&mut self) {
        motion::cancel(&self.scrollers);
        motion::clear_modal(&self.scrollers);
        self.notifications_open = false;
        self.gallery = None;
        self.uninstall_confirmation = None;
        self.launch_confirmation = None;
        self.instance_form = None;
        self.playset_form = None;
        self.modal_closing = false;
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
                                this.gallery = Some(Viewer::new(keyboard_images.clone(), index));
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
                    this.gallery = Some(Viewer::new(all.clone(), index));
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
        let entity = cx.entity().downgrade();
        let (base, viewport) = viewer.sizes();
        let scaled = [
            base[0] * viewer.transform.zoom,
            base[1] * viewer.transform.zoom,
        ];
        let controls = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                secondary_button(&self.state.theme, tr("上一张"))
                    .id("gallery-previous")
                    .press_feedback()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(v) = &mut this.gallery {
                            v.navigate(-1);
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
                    .wrapped_text(image.caption.localized()),
            )
            .child(
                secondary_button(&self.state.theme, tr("下一张"))
                    .id("gallery-next")
                    .press_feedback()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(v) = &mut this.gallery {
                            v.navigate(1);
                        }
                        cx.notify();
                    })),
            );
        modal_backdrop().child(motion::popup(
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
                                v.navigate(-1);
                            }
                            cx.notify();
                        }
                        "right" => {
                            if let Some(v) = &mut this.gallery {
                                v.navigate(1);
                            }
                            cx.notify();
                        }
                        "+" | "=" => {
                            if let Some(v) = &mut this.gallery {
                                v.zoom_by(1.25, None);
                            }
                            cx.notify();
                        }
                        "-" => {
                            if let Some(v) = &mut this.gallery {
                                v.zoom_by(1. / 1.25, None);
                            }
                            cx.notify();
                        }
                        "0" => {
                            if let Some(v) = &mut this.gallery {
                                v.reset_view();
                            }
                            cx.notify();
                        }
                        "tab" => {
                            if event.keystroke.modifiers.shift {
                                window.focus_prev(cx);
                            } else {
                                window.focus_next(cx);
                            }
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
                                .press_feedback()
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
                        .id("gallery-image-viewport")
                        .relative()
                        .overflow_hidden()
                        .bg(rgb(t.bg))
                        .cursor(if viewer.drag_start.is_some() {
                            gpui::CursorStyle::ClosedHand
                        } else {
                            gpui::CursorStyle::OpenHand
                        })
                        .on_prepaint(move |layout, _, cx| {
                            let _ = entity.update(cx, |this, cx| {
                                if let Some(v) = &mut this.gallery {
                                    if v.viewport != Some(layout.bounds) {
                                        v.viewport = Some(layout.bounds);
                                        let (base, viewport) = v.sizes();
                                        v.transform.clamp(base, viewport);
                                        cx.notify();
                                    }
                                }
                            });
                        })
                        .on_scroll_wheel(cx.listener(
                            |this, event: &gpui::ScrollWheelEvent, _, cx| {
                                if let Some(v) = &mut this.gallery {
                                    let delta = f32::from(event.delta.pixel_delta(px(16.)).y);
                                    if delta != 0. {
                                        v.zoom_by(
                                            (delta * 0.002).exp().clamp(0.5, 2.),
                                            Some(event.position),
                                        );
                                        cx.notify();
                                    }
                                }
                                cx.stop_propagation();
                            },
                        ))
                        .on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                if let Some(v) = &mut this.gallery {
                                    v.drag_start = Some(event.position);
                                    v.drag_last = Some(event.position);
                                    cx.notify();
                                }
                                cx.stop_propagation();
                            }),
                        )
                        .on_mouse_move_all({
                            let listener =
                                cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                                    if let Some(v) = &mut this.gallery {
                                        if v.drag_start.is_some() && !event.dragging() {
                                            v.drag_start = None;
                                            v.drag_last = None;
                                            cx.notify();
                                        }
                                        if event.dragging() && v.transform.zoom > 1. {
                                            if let Some(last) = v.drag_last {
                                                v.transform.pan[0] +=
                                                    f32::from(event.position.x - last.x);
                                                v.transform.pan[1] +=
                                                    f32::from(event.position.y - last.y);
                                                let (base, viewport) = v.sizes();
                                                v.transform.clamp(base, viewport);
                                                v.drag_last = Some(event.position);
                                                cx.notify();
                                            }
                                        }
                                    }
                                });
                            move |event, phase: gpui::DispatchPhase, _, window, cx| {
                                if phase.bubble() {
                                    listener(event, window, cx);
                                }
                            }
                        })
                        .on_mouse_up(
                            gpui::MouseButton::Left,
                            cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                                if let Some(v) = &mut this.gallery {
                                    if let Some(start) = v.drag_start.take() {
                                        let dx = f32::from(event.position.x - start.x);
                                        let dy = f32::from(event.position.y - start.y);
                                        if v.transform.zoom == 1.
                                            && dx.abs() > 60.
                                            && dx.abs() > dy.abs()
                                        {
                                            v.navigate(if dx > 0. { -1 } else { 1 });
                                        }
                                    }
                                    v.drag_last = None;
                                    cx.notify();
                                }
                            }),
                        )
                        .on_mouse_up_out(
                            gpui::MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                if let Some(v) = &mut this.gallery {
                                    v.drag_start = None;
                                    v.drag_last = None;
                                    cx.notify();
                                }
                            }),
                        )
                        .child(
                            rounded_image(image.path.clone())
                                .absolute()
                                .left(px((viewport[0] - scaled[0]) / 2. + viewer.transform.pan[0]))
                                .top(px((viewport[1] - scaled[1]) / 2. + viewer.transform.pan[1]))
                                .w(px(scaled[0]))
                                .h(px(scaled[1]))
                                .object_fit(gpui::ObjectFit::Contain),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .child(
                            secondary_button(&self.state.theme, "−")
                                .id("gallery-zoom-out")
                                .press_feedback()
                                .role(gpui::Role::Button)
                                .aria_label(tr("缩小"))
                                .focusable()
                                .tab_stop(true)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(v) = &mut this.gallery {
                                        v.zoom_by(1. / 1.25, None);
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            secondary_button(
                                &self.state.theme,
                                &format!("{:.0}%", viewer.transform.zoom * 100.),
                            )
                            .id("gallery-zoom-reset")
                            .press_feedback()
                            .role(gpui::Role::Button)
                            .aria_label(tr("重置缩放"))
                            .focusable()
                            .tab_stop(true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(v) = &mut this.gallery {
                                    v.reset_view();
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            secondary_button(&self.state.theme, "+")
                                .id("gallery-zoom-in")
                                .press_feedback()
                                .role(gpui::Role::Button)
                                .aria_label(tr("放大"))
                                .focusable()
                                .tab_stop(true)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(v) = &mut this.gallery {
                                        v.zoom_by(1.25, None);
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .child(controls.flex_none())
                .child(
                    div()
                        .flex_none()
                        .text_center()
                        .text_size(px(11.))
                        .text_color(rgb(t.text_muted))
                        .child(tr(
                            "滚轮缩放 · 按住拖动平移 · ← / → 翻页 · + / − 缩放 · 0 重置 · Esc 关闭",
                        )),
                ),
            "gallery-dialog-enter",
            self.modal_closing,
            &self.state.theme,
        ))
    }
}
pub(super) fn modal_backdrop() -> Div {
    motion::mask()
        .bg(gpui::rgba(0x00000090))
        .when(motion::BACKDROP_BLUR, |el| el.backdrop_blur(px(3.)))
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
}

#[cfg(test)]
mod localization_tests {
    use super::*;
    #[test]
    fn cached_resource_caption_tracks_locale_in_both_directions() {
        i18n::set_locale("zh-CN");
        let caption = GalleryCaption::Resource {
            kind: "groundPollution".into(),
            statistics: dawn_sdk::ResourceStatistics {
                map_id: 0xF69DF1C6,
                side: 128,
                minimum: 0,
                maximum: 65535,
                signed_total: 218712251,
                positive_cells: 5503,
                negative_cells: 0,
            },
        };
        let chinese = caption.localized();
        assert!(chinese.contains("土壤污染"));
        assert!(chinese.contains("正值格数 5503"));
        for word in ["min ", "max ", "total ", "positive cells", "negative cells"] {
            assert!(!chinese.contains(word));
        }
        i18n::set_locale("en-US");
        let english = caption.localized();
        assert!(english.contains("Ground pollution"));
        assert!(english.contains("Positive cells 5503"));
        assert!(
            !english
                .chars()
                .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
        );
        assert_eq!(
            GalleryCaption::Content("玩家自定义说明".into()).localized(),
            "玩家自定义说明"
        );
        i18n::set_locale("zh-CN");
        assert_eq!(caption.localized(), chinese);
    }
}

#[cfg(test)]
mod transform_tests {
    use super::*;
    #[test]
    fn zoom_keeps_cursor_anchor_and_fit_resets_pan() {
        let mut t = ImageTransform::default();
        let base = [500., 500.];
        let viewport = [500., 500.];
        t.zoom_to(2., [100., -50.], base, viewport);
        assert_eq!(t.pan, [-100., 50.]);
        // The same source point remains beneath the pointer.
        assert_eq!((100. - t.pan[0]) / t.zoom, 100.);
        t.zoom_to(1., [100., -50.], base, viewport);
        assert_eq!(t.pan, [0., 0.]);
        assert_eq!(t.zoom, 1.);
        t.zoom_to(10., [0., 0.], base, viewport);
        assert_eq!(t.zoom, 4.);
        t.pan = [9999., -9999.];
        t.clamp(base, viewport);
        assert_eq!(t.pan, [750., -750.]);
    }
    #[test]
    fn square_resource_does_not_pan_into_letterboxing() {
        let mut t = ImageTransform {
            zoom: 1.25,
            pan: [500., 500.],
        };
        t.clamp([500., 500.], [1000., 500.]);
        assert_eq!(t.pan, [0., 62.5]);
    }
    #[test]
    fn page_changes_and_reset_clear_zoom_pan_and_drag() {
        let image = || GalleryImage {
            path: std::path::PathBuf::from("fixture.png").into(),
            caption: GalleryCaption::Content("fixture".into()),
        };
        let mut viewer = Viewer::new(vec![image(), image()], 0);
        viewer.transform.zoom = 3.;
        viewer.transform.pan = [100., -200.];
        viewer.drag_start = Some(gpui::point(px(10.), px(20.)));
        viewer.navigate(1);
        assert_eq!(viewer.index, 1);
        assert_eq!(viewer.transform.zoom, 1.);
        assert_eq!(viewer.transform.pan, [0., 0.]);
        assert!(viewer.drag_start.is_none());
        viewer.transform.pan = [50., 50.];
        viewer.reset_view();
        assert_eq!(viewer.transform.pan, [0., 0.]);
        viewer.navigate(1);
        assert_eq!(viewer.index, 0);
    }
}
