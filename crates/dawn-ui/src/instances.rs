use super::*;
use gpui::Focusable;
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged, text_input};

const RAIL_MARGIN: f32 = 14.;
const RAIL_WIDTH: f32 = 80.;
const RAIL_PADDING: f32 = 10.;
// Leave one pixel per side for the rail border, then for the button border.
const RAIL_BUTTON: f32 = RAIL_WIDTH - 2. * (RAIL_PADDING + 1.);
const ICON_COLUMN: f32 = RAIL_BUTTON - 2.;
pub(super) const RAIL_OFFSET: f32 = RAIL_MARGIN + RAIL_WIDTH;

pub(super) struct InstanceForm {
    id: String,
    save_identity: Option<String>,
    save_groups: Vec<(String, String, String)>,
    group_paths: Option<[String; 2]>,
    group_scan: Option<gpui::Task<()>>,
    fields: [gpui::Entity<EditableTextState>; 4],
    icon: usize,
    custom_icon: Option<String>,
    error: Option<String>,
    forget: bool,
    picker_busy: bool,
    _subscriptions: Vec<gpui::Subscription>,
}
impl DawnAppView {
    pub(super) fn first_instance_home(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let steps = [
            (
                tr("找到游戏装在哪儿"),
                tr(
                    "先在电脑上安装好 SimCity。打开游戏安装文件夹，看到 SimCityData 就停下，不用点进去。",
                ),
                tr(r"比如看到 D:\Games\SimCity\SimCityData，就选 D:\Games\SimCity。"),
            ),
            (
                tr("把游戏添加到 Dawn"),
                tr(
                    "点「添加游戏」，给游戏起个名字。在「游戏安装文件夹」旁点「浏览」，选择上一步找到的文件夹。",
                ),
                tr("存档文件夹通常不用改。Dawn 会保留游戏和存档原来的位置。"),
            ),
            (
                tr("回到首页，开始游戏"),
                tr("填好后点「添加游戏」保存。回到首页，点「开始游戏」，留意 Windows 的授权提示。"),
                tr("选错了也能改。在首页点「游戏设置」，重新选择文件夹即可。"),
            ),
        ];
        let (title, body, example) = steps[self.guide_step];
        let mut actions = div().flex().flex_wrap().gap(px(10.)).items_center();
        if self.guide_step > 0 {
            actions = actions.child(
                secondary_button(&self.state.theme, tr("上一步"))
                    .id("guide-back")
                    .press_feedback()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.guide_step = this.guide_step.saturating_sub(1);
                        cx.notify();
                    })),
            );
        }
        if self.guide_step + 1 < steps.len() {
            actions = actions.child(
                secondary_button(&self.state.theme, tr("下一步"))
                    .id("guide-next")
                    .press_feedback()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.guide_step = (this.guide_step + 1).min(2);
                        cx.notify();
                    })),
            );
        }
        actions = actions.child(
            primary_button(&self.state.theme, tr("添加游戏"))
                .id("home-create-first-instance")
                .press_feedback()
                .on_click(
                    cx.listener(|this, _, window, cx| this.open_instance_form(None, window, cx)),
                ),
        );
        div()
            .relative()
            .w_full()
            .min_h(px(390.))
            .rounded_xl()
            .overflow_hidden()
            .bg(rgb(t.surface))
            .child(
                rounded_image(self.city_image.clone())
                    .absolute()
                    .inset_0()
                    .rounded_xl()
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_xl()
                    .size_full()
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(gpui::rgba((t.bg << 8) | 0xFA), 0.),
                        linear_color_stop(gpui::rgba((t.bg << 8) | 0xB5), 1.),
                    )),
            )
            .child(
                div()
                    .relative()
                    .p(px(36.))
                    .max_w(px(650.))
                    .flex()
                    .flex_col()
                    .gap(px(20.))
                    .child(eyebrow(
                        &self.state.theme,
                        &format!("{}   {} / 3", tr("首次使用"), self.guide_step + 1),
                    ))
                    .child(
                        div()
                            .text_size(px(30.))
                            .font_weight(FontWeight::BOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(15.))
                            .line_height(relative(1.7))
                            .child(body),
                    )
                    .child(
                        div()
                            .rounded_lg()
                            .p(px(14.))
                            .bg(rgb(t.surface))
                            .text_size(px(13.))
                            .line_height(relative(1.6))
                            .child(example),
                    )
                    .child(actions),
            )
    }
    pub(super) fn open_instance_form(
        &mut self,
        id: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = id
            .and_then(|id| self.state.settings.instances.iter().find(|i| i.id == id))
            .cloned();
        let values = old
            .as_ref()
            .map(|i| {
                [
                    i.name.clone(),
                    i.version_label.clone(),
                    i.game_root.clone(),
                    i.save_root.clone(),
                ]
            })
            .unwrap_or_else(|| {
                [
                    tr("我的 SimCity").to_owned(),
                    String::new(),
                    String::new(),
                    self.state.default_save_folder(),
                ]
            });
        let fields =
            values.map(|value| cx.new(|cx| EditableTextState::new(StringStorage::from(value), cx)));
        let subscriptions = fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                cx.subscribe(field, move |this, _, _: &TextChanged, cx| {
                    if index >= 2 {
                        this.refresh_save_groups(cx);
                    }
                    cx.notify();
                })
            })
            .collect();
        self.return_focus = window.focused(cx);
        window.focus(&fields[0].read(cx).focus_handle(cx), cx);
        self.instance_form = Some(InstanceForm {
            id: old.as_ref().map(|i| i.id.clone()).unwrap_or_default(),
            save_identity: old
                .as_ref()
                .and_then(|i| i.effective_save_identity().map(str::to_owned)),
            save_groups: Vec::new(),
            group_paths: None,
            group_scan: None,
            icon: old.as_ref().map(|i| i.icon).unwrap_or(0),
            custom_icon: old.as_ref().and_then(|i| i.custom_icon.clone()),
            fields,
            error: None,
            forget: false,
            picker_busy: false,
            _subscriptions: subscriptions,
        });
        self.refresh_save_groups(cx);
        cx.notify();
    }

    fn refresh_save_groups(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &mut self.instance_form else {
            return;
        };
        let paths = [2, 3].map(|index| {
            form.fields[index]
                .read(cx)
                .as_str()
                .trim()
                .trim_matches('"')
                .to_string()
        });
        if form.group_paths.as_ref() == Some(&paths) {
            return;
        }
        if form.group_paths.is_some() {
            form.save_identity = None;
        }
        form.group_paths = Some(paths.clone());
        form.save_groups.clear();
        let identity = form.fields[0].entity_id();
        let executor = cx.background_executor().clone();
        form.group_scan = Some(cx.spawn(async move |this, cx| {
            executor.timer(millis(250)).await;
            let [root, saves] = paths.clone();
            let groups = executor
                .spawn(async move {
                    let root = std::path::Path::new(&root);
                    let saves = std::path::Path::new(&saves);
                    if !saves.is_absolute() {
                        return Vec::new();
                    }
                    let Ok(exe) = dawn_app::check_installation(root) else {
                        return Vec::new();
                    };
                    dawn_sdk::known_save_identities(&exe, &root.join("SimCityData"), saves)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(form) = &mut this.instance_form
                    && form.fields[0].entity_id() == identity
                    && form.group_paths.as_ref() == Some(&paths)
                {
                    form.save_groups = groups;
                    cx.notify();
                }
            });
        }));
    }

    fn choose_instance_folder(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = &mut self.instance_form else {
            return;
        };
        if form.picker_busy {
            return;
        }
        form.picker_busy = true;
        let identity = form.fields[0].entity_id();
        let previous = form.fields[index].read(cx).as_str().to_string();
        let mut picker = self
            .state
            .instance_folder_dialog(index == 3)
            .set_parent(window);
        if std::path::Path::new(&previous).is_dir() {
            picker = picker.set_directory(previous);
        }
        cx.spawn(async move |this, cx| {
            let path = picker.pick_folder().await;
            let _ = this.update(cx, |this, cx| {
                if let Some(form) = &mut this.instance_form
                    && form.fields[0].entity_id() == identity
                {
                    form.picker_busy = false;
                    if let Some(path) = path {
                        let value = path.path().to_string_lossy().into_owned();
                        form.fields[index].update(cx, |field, cx| field.emplace(&value, cx));
                        if index == 2 {
                            form.error = dawn_app::check_installation(path.path()).err();
                        }
                        this.refresh_save_groups(cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn upload_instance_icon(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &mut self.instance_form else {
            return;
        };
        if form.picker_busy {
            return;
        }
        form.picker_busy = true;
        let identity = form.fields[0].entity_id();
        let picker = self.state.instance_image_dialog().set_parent(window);
        let snapshot = self.state.clone();
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            let result = if let Some(file) = picker.pick_file().await {
                let path = file.path().to_path_buf();
                executor
                    .spawn(async move { snapshot.cache_instance_image(&path).map(Some) })
                    .await
            } else {
                Ok(None)
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(form) = &mut this.instance_form
                    && form.fields[0].entity_id() == identity
                {
                    form.picker_busy = false;
                    match result {
                        Ok(Some(name)) => {
                            form.custom_icon = Some(name);
                            form.icon = 3;
                            form.error = None;
                        }
                        Ok(None) => {}
                        Err(error) => {
                            form.error = Some(error.clone());
                            this.state
                                .set_toast(ToastLevel::Error, "选择图片失败", error);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn submit_instance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &self.instance_form else {
            return;
        };
        if form.picker_busy {
            return;
        }
        let affects_current =
            form.id.is_empty() || self.state.settings.active_instance.as_ref() == Some(&form.id);
        let value = dawn_app::GameInstance {
            id: form.id.clone(),
            name: form.fields[0].read(cx).as_str().into(),
            version_label: form.fields[1].read(cx).as_str().into(),
            game_root: form.fields[2].read(cx).as_str().into(),
            save_root: form.fields[3].read(cx).as_str().into(),
            icon: form.icon,
            custom_icon: form.custom_icon.clone(),
            save_identity: form.save_identity.clone(),
        };
        match self.state.save_instance(value) {
            Ok(()) => {
                if affects_current {
                    self.reset_instance_view();
                }
                self.close_modal(window, cx);
            }
            Err(error) => {
                if let Some(form) = &mut self.instance_form {
                    form.error = Some(error);
                }
                cx.notify();
            }
        }
    }
    pub(super) fn instance_icon(&self, icon: usize, custom_icon: Option<&str>, size: f32) -> Div {
        let t = self.state.theme.tokens;
        let mut image = div()
            .size(px(size))
            .flex_none()
            .rounded_lg()
            .overflow_hidden()
            .bg(rgb(t.surface_elevated))
            .flex()
            .items_center()
            .justify_center();
        if icon == 3
            && let Some(path) = custom_icon.and_then(|name| self.state.instance_image_path(name))
        {
            return image.child(
                rounded_image(path)
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover),
            );
        }
        image = match icon {
            1 => image.child(
                rounded_image(self.city_image.clone())
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover),
            ),
            2 => image
                .text_size(px(size * 0.45))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(t.primary))
                .child("SC"),
            _ => image.child(
                rounded_image(self.logo.clone())
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover),
            ),
        };
        image
    }

    fn reset_instance_view(&mut self) {
        self.save_previews.clear();
        self.expanded_cities.clear();
        self.content_selected = None;
        self.content_page = 0;
        self.page_generation += 1;
    }

    pub(super) fn instance_sidebar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.state.theme.tokens;
        let expanded = self.rail_hovered
            || (window.last_input_was_keyboard() && self.rail_focus.contains_focused(window, cx));
        let create = div()
            .id("instance-create")
            .role(gpui::Role::Button)
            .aria_label(tr("添加游戏"))
            .focusable()
            .tab_stop(true)
            .press_feedback()
            .flex_none()
            .flex()
            .items_center()
            .h(px(RAIL_BUTTON))
            .rounded_lg()
            .overflow_hidden()
            .border_1()
            .border_color(rgb(t.primary))
            .bg(rgb(mix(t.primary, t.surface, 0.10)))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(t.accent_weak)))
            .focus(move |s| s.border_color(rgb(t.ring)))
            .child(
                div()
                    .flex_none()
                    .w(px(ICON_COLUMN))
                    .flex()
                    .justify_center()
                    .items_center()
                    .child(
                        div()
                            .relative()
                            .size(px(16.))
                            .child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .top(px(7.))
                                    .w_full()
                                    .h(px(2.))
                                    .bg(rgb(t.accent_foreground)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left(px(7.))
                                    .h_full()
                                    .w(px(2.))
                                    .bg(rgb(t.accent_foreground)),
                            ),
                    ),
            )
            .when(expanded, |s| {
                s.child(
                    div()
                        .flex_none()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(tr("添加游戏")),
                )
            })
            .on_click(cx.listener(|this, _, window, cx| this.open_instance_form(None, window, cx)));

        let mut list = div()
            .id("instances-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .smooth_scroll("instance-list", &self.scrollers, cx)
            .flex()
            .flex_col()
            .gap(px(5.));
        for instance in &self.state.settings.instances {
            let id = instance.id.clone();
            let edit_id = id.clone();
            let active = self.state.settings.active_instance.as_ref() == Some(&id);
            let running = self.playtime.states.get(&id) == Some(&dawn_sdk::ProcessState::Running);
            let version = if self.launching.contains(&id) || self.launch_status.waiting(&id) {
                tr("正在启动…")
            } else if running {
                tr("游戏中")
            } else if instance.version_label.is_empty() {
                "SimCity 2013"
            } else {
                &instance.version_label
            };
            let minutes = self.playtime.total_ms(&id) / 60_000;
            let select = div()
                .id(gpui::SharedString::from(format!("instance-{id}")))
                .role(gpui::Role::Button)
                .aria_label(instance.name.clone())
                .aria_selected(active)
                .focusable()
                .tab_stop(true)
                .press_feedback()
                .cursor_pointer()
                .flex()
                .items_center()
                .h_full()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .focus(move |s| s.bg(rgb(t.surface_hover)))
                .child(
                    div()
                        .w(px(ICON_COLUMN))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .child(self.instance_icon(
                            instance.icon,
                            instance.custom_icon.as_deref(),
                            38.,
                        )),
                )
                .when(expanded, |s| {
                    s.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(instance.name.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .text_size(px(12.))
                                    .text_color(rgb(t.text_muted))
                                    .when(running, |s| {
                                        s.child(
                                            div()
                                                .flex_none()
                                                .size(px(6.))
                                                .rounded_full()
                                                .bg(rgb(t.success)),
                                        )
                                    })
                                    .child(div().min_w_0().truncate().child(version.to_owned()))
                                    .when(minutes > 0, |s| {
                                        s.child(div().flex_none().child(if minutes < 60 {
                                            format!("· {} {}", minutes, tr("分钟"))
                                        } else {
                                            format!("· {} {}", minutes / 60, tr("小时"))
                                        }))
                                    }),
                            ),
                    )
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    match this.state.select_instance(&id) {
                        Ok(()) => this.reset_instance_view(),
                        Err(e) => this.state.status = i18n::message(&e),
                    }
                    cx.notify();
                }));
            list = list.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .h(px(RAIL_BUTTON))
                    .rounded_lg()
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(if active { t.primary } else { t.surface }))
                    .bg(rgb(if active { t.accent_weak } else { t.surface }))
                    .hover(move |s| s.bg(rgb(t.surface_hover)))
                    .child(select)
                    .when(expanded, |s| {
                        s.child(
                            div()
                                .id(gpui::SharedString::from(format!("instance-edit-{edit_id}")))
                                .role(gpui::Role::Button)
                                .aria_label(format!("{} · {}", tr("游戏设置"), instance.name))
                                .focusable()
                                .tab_stop(true)
                                .press_feedback()
                                .cursor_pointer()
                                .mr(px(6.))
                                .flex_none()
                                .w(px(32.))
                                .h(px(38.))
                                .rounded_md()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .items_center()
                                .justify_center()
                                .hover(move |s| s.bg(rgb(t.surface_elevated)))
                                .focus(move |s| s.bg(rgb(t.accent_weak)))
                                .children(
                                    (0..3)
                                        .map(|_| div().size(px(3.)).rounded_full().bg(rgb(t.text))),
                                )
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_instance_form(Some(&edit_id), window, cx)
                                })),
                        )
                    }),
            );
        }
        if expanded && self.state.settings.instances.is_empty() {
            list = list.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.text_muted))
                    .p(px(8.))
                    .child(tr("点「+」添加已安装的游戏。")),
            );
        }
        // Keep the page gutter fixed. Only the overlay changes width.
        div()
            .id("instance-rail")
            .track_focus(&self.rail_focus)
            .aria_label(tr("已添加的游戏"))
            .absolute()
            .left(px(RAIL_MARGIN))
            .top_0()
            .bottom(px(RAIL_MARGIN))
            .w(px(if expanded { 268. } else { RAIL_WIDTH }))
            .when(self.state.settings.motion, |s| {
                s.transitions(|tr| tr.w(motion::transition(220)))
            })
            .occlude()
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(RAIL_PADDING))
            .rounded_xl()
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(t.border))
            .when(expanded, |s| s.shadow_lg())
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.rail_hovered = *hovered;
                cx.notify();
            }))
            .child(create)
            .child(list)
    }
    pub(super) fn instance_dialog(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let form = self.instance_form.as_ref().expect("instance dialog open");
        let t = self.state.theme.tokens;
        let editing = !form.id.is_empty();
        let width = (f32::from(window.viewport_size().width) - 80.).clamp(600., 860.);
        let height = (f32::from(window.viewport_size().height) - 80.).clamp(420., 720.);
        let mut preview = div()
            .w(px(180.))
            .flex_none()
            .p(px(18.))
            .rounded_lg()
            .bg(rgb(t.surface_elevated))
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(self.instance_icon(form.icon, form.custom_icon.as_deref(), 90.))
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .wrapped_text(if form.fields[0].read(cx).as_str().is_empty() {
                        tr("我的 SimCity").into()
                    } else {
                        form.fields[0].read(cx).as_str().to_string()
                    }),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.text_muted))
                    .line_height(relative(1.6))
                    .child(tr(
                        "请选能看到 SimCityData 的那一层。不要选 SimCityData 本身，也不要选存档文件夹。",
                    )),
            );
        let mut icons = div().flex().flex_wrap().gap(px(6.));
        for icon in 0..3 {
            icons = icons.child(
                div()
                    .id(("instance-icon", icon))
                    .size(px(42.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(3.))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(if form.icon == icon {
                        t.primary
                    } else {
                        t.border
                    }))
                    .cursor_pointer()
                    .child(self.instance_icon(icon, None, 34.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(f) = &mut this.instance_form {
                            f.icon = icon;
                        }
                        cx.notify();
                    })),
            );
        }
        icons = icons.child(
            div()
                .id("instance-custom-icon")
                .role(gpui::Role::Button)
                .focusable()
                .tab_stop(true)
                .size(px(42.))
                .flex_none()
                .rounded_lg()
                .border_1()
                .border_color(rgb(if form.icon == 3 { t.primary } else { t.border }))
                .bg(rgb(if form.icon == 3 {
                    t.accent_weak
                } else {
                    t.surface
                }))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(24.))
                .text_color(rgb(t.text_muted))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(t.surface_hover)).border_color(rgb(t.primary)))
                .focus(move |s| s.border_color(rgb(t.primary)))
                .child("+")
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        this.upload_instance_icon(window, cx);
                        cx.stop_propagation();
                    }
                }))
                .on_click(cx.listener(|this, _, window, cx| this.upload_instance_icon(window, cx))),
        );
        preview = preview
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(t.text_muted))
                    .child(tr("游戏图标")),
            )
            .child(icons)
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(t.text_muted))
                    .child(tr("点击 + 选择自定义图片")),
            );
        let mut inputs = div().flex_1().min_w_0().flex().flex_col().gap(px(16.));
        for (index, label, placeholder) in [
            (0, "游戏名称", "我的 SimCity"),
            (1, "版本备注（可选）", "例如：原版 / 离线版 / 测试版"),
            (2, "游戏安装文件夹", "看到 SimCityData 后，选当前文件夹"),
            (3, "存档文件夹", "例如：Documents\\SimCity\\Games"),
        ] {
            let field = &form.fields[index];
            let mut row = div().flex().items_center().gap(px(8.)).child(
                text_input(("instance-field", index))
                    .state(field.downgrade())
                    .placeholder(tr(placeholder).to_string())
                    .placeholder_color(rgb(t.text_subtle))
                    .caret_color(gpui::rgb_to_hsla(rgb(t.primary)))
                    .caret_blink_interval_500ms()
                    .w_full()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(42.))
                    .max_h_auto()
                    .whitespace_nowrap()
                    .px(px(12.))
                    .py(px(10.))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(t.border))
                    .bg(rgb(t.bg))
                    .text_size(px(13.)),
            );
            if index >= 2 {
                row = row.child(
                    secondary_button(
                        &self.state.theme,
                        if form.picker_busy {
                            tr("选择中…")
                        } else {
                            tr("浏览…")
                        },
                    )
                    .id(("instance-browse", index))
                    .press_feedback()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.choose_instance_folder(index, window, cx);
                    })),
                );
            }
            inputs = inputs.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .child(tr(label)),
                    )
                    .child(row),
            );
        }
        let mut identity_choices = div().flex().flex_wrap().gap(px(8.));
        for (group, name, policy) in &form.save_groups {
            let group = group.clone();
            let selected = form.save_identity.as_deref() == Some(&group)
                || form.save_identity.as_deref() == Some(policy);
            identity_choices = identity_choices.child(
                segment_button(&self.state.theme, name, selected)
                    .id(gpui::SharedString::from(format!("save-group-{group}")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(form) = &mut this.instance_form {
                            form.save_identity = Some(group.clone());
                        }
                        cx.notify();
                    })),
            );
        }
        if !form.save_groups.is_empty() {
            inputs = inputs.child(div().flex().flex_col().gap(px(8.))
            .child(tr("要显示哪组存档"))
            .child(identity_choices)
            .child(div().text_size(px(11.)).text_color(rgb(t.text_muted)).child(
                tr("找不到自己的城市时，试试切换存档分组。这里只改变 Dawn 显示的存档，不会切换游戏账号。"))));
        }
        inputs=inputs.child(div().text_size(px(11.)).text_color(rgb(t.text_muted)).line_height(relative(1.6)).child(tr("存档文件夹通常不用改。这里仅决定 Dawn 从哪里读取存档，游戏仍会保存在原来的位置。")));
        if form.forget {
            inputs = inputs.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.warning))
                    .child(tr("只从 Dawn 列表移除，游戏、模组和存档都会保留。")),
            );
        }
        let mut footer = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.));
        if editing {
            footer = footer.child(
                secondary_button(
                    &self.state.theme,
                    if form.forget {
                        tr("确认移除")
                    } else {
                        tr("从列表移除")
                    },
                )
                .id("instance-forget")
                .press_feedback()
                .on_click(cx.listener(|this, _, window, cx| {
                    let Some(form) = &mut this.instance_form else {
                        return;
                    };
                    if !form.forget {
                        form.forget = true;
                        cx.notify();
                        return;
                    }
                    let id = form.id.clone();
                    match this.state.forget_instance(&id) {
                        Ok(()) => this.close_modal(window, cx),
                        Err(e) => {
                            if let Some(f) = &mut this.instance_form {
                                f.error = Some(e);
                            }
                            cx.notify();
                        }
                    }
                })),
            );
        } else {
            footer = footer.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(t.text_muted))
                    .child(tr("Ctrl + Enter 保存")),
            );
        }
        footer = footer.child(
            div()
                .flex()
                .gap(px(8.))
                .child(
                    secondary_button(&self.state.theme, tr("取消"))
                        .id("instance-cancel")
                        .press_feedback()
                        .on_click(cx.listener(|this, _, window, cx| this.close_modal(window, cx))),
                )
                .child(
                    primary_button(
                        &self.state.theme,
                        if editing {
                            tr("保存设置")
                        } else {
                            tr("添加游戏")
                        },
                    )
                    .id("instance-save")
                    .press_feedback()
                    .on_click(cx.listener(|this, _, window, cx| this.submit_instance(window, cx))),
                ),
        );
        gallery::modal_backdrop().child(motion::popup(
            div()
                .id("instance-dialog")
                .role(gpui::Role::Dialog)
                .track_focus(&self.modal_focus)
                .w(px(width))
                .h(px(height))
                .p(px(24.))
                .rounded_xl()
                .bg(rgb(t.surface))
                .border_1()
                .border_color(rgb(t.border))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(20.))
                .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => {
                            this.close_modal(window, cx);
                            cx.stop_propagation();
                        }
                        "enter" if event.keystroke.modifiers.control => {
                            this.submit_instance(window, cx);
                            cx.stop_propagation();
                        }
                        "tab" => {
                            if let Some(f) = &this.instance_form {
                                let handles: Vec<_> = f
                                    .fields
                                    .iter()
                                    .map(|field| field.read(cx).focus_handle(cx))
                                    .collect();
                                let pos = handles
                                    .iter()
                                    .position(|h| h.is_focused(window))
                                    .unwrap_or(0);
                                let next = if event.keystroke.modifiers.shift {
                                    (pos + 3) % 4
                                } else {
                                    (pos + 1) % 4
                                };
                                window.focus(&handles[next], cx);
                            }
                            cx.stop_propagation();
                        }
                        _ => {}
                    }
                }))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(24.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(if editing {
                                    tr("游戏设置")
                                } else {
                                    tr("添加游戏")
                                }),
                        )
                        .child(
                            secondary_button(&self.state.theme, tr("关闭"))
                                .id("instance-close")
                                .press_feedback()
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.close_modal(window, cx)),
                                ),
                        ),
                )
                .child(
                    div()
                        .id("instance-form-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .smooth_scroll("instance-form", &self.scrollers, cx)
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(20.))
                                .child(preview)
                                .child(inputs),
                        ),
                )
                .children(form.error.as_ref().map(|error| {
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(t.danger))
                        .wrapped_text(i18n::message(
                            notice::guidance(error).unwrap_or("操作未完成，请检查设置后重试。"),
                        ))
                }))
                .child(footer),
            "instance-dialog-enter",
            self.modal_closing,
            &self.state.theme,
        ))
    }
}
