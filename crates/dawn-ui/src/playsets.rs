use super::*;
use gpui::Focusable;
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged, text_input};
use std::collections::BTreeSet;

pub(super) struct PlaysetMenu {
    pub id: String,
    pub position: gpui::Point<gpui::Pixels>,
    selected: usize,
}

pub(super) enum EditorMode {
    New,
    Clone(String),
    Edit(String),
    View(String),
}
pub(super) struct PlaysetForm {
    instance_id: String,
    id: Option<String>,
    source_id: Option<String>,
    name: gpui::Entity<EditableTextState>,
    members: BTreeSet<String>,
    error: Option<String>,
    delete_confirm: bool,
    read_only: bool,
    disabled: BTreeSet<String>,
    _subscription: gpui::Subscription,
}
impl DawnAppView {
    fn close_playset_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.playset_menu = None;
        if let Some(focus) = self.return_focus.take() {
            window.focus(&focus, cx);
        }
        cx.notify();
    }
    fn activate_playset_menu(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = &self.playset_menu else {
            return;
        };
        let id = menu.id.clone();
        self.close_playset_menu(window, cx);
        match index {
            0 => self.open_playset(EditorMode::Edit(id), window, cx),
            1 => self.open_playset_delete(id, window, cx),
            _ => self.open_playset(EditorMode::Clone(id), window, cx),
        }
    }
    pub(super) fn playset_context_menu(&self, cx: &mut Context<Self>) -> Div {
        let menu = self.playset_menu.as_ref().expect("open playset menu");
        let t = self.state.theme.tokens;
        let mut options = div()
            .id("playset-context-menu")
            .role(gpui::Role::Menu)
            .track_focus(&self.modal_focus)
            .w(px(168.))
            .p(px(6.))
            .rounded_lg()
            .bg(rgb(t.surface_elevated))
            .border_1()
            .border_color(rgb(t.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(3.))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" | "tab" => this.close_playset_menu(window, cx),
                    "down" | "up" => {
                        if let Some(menu) = &mut this.playset_menu {
                            menu.selected = (menu.selected
                                + if event.keystroke.key == "down" { 1 } else { 2 })
                                % 3;
                        }
                        cx.notify();
                    }
                    "enter" | "space" => {
                        if let Some(menu) = &this.playset_menu {
                            this.activate_playset_menu(menu.selected, window, cx);
                        }
                    }
                    _ => return,
                }
                cx.stop_propagation();
            }));
        for (index, label) in ["编辑", "删除", "克隆"].into_iter().enumerate() {
            options = options.child(
                div()
                    .id(("playset-menu-item", index))
                    .press_feedback()
                    .role(gpui::Role::MenuItem)
                    .aria_label(tr(label))
                    .h(px(36.))
                    .px(px(12.))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_size(px(13.))
                    .text_color(rgb(if index == 1 { t.danger } else { t.text }))
                    .bg(rgb(if menu.selected == index {
                        t.surface_hover
                    } else {
                        t.surface_elevated
                    }))
                    .hover(move |s| s.bg(rgb(t.surface_hover)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_playset_menu(index, window, cx);
                        cx.stop_propagation();
                    }))
                    .child(tr(label)),
            );
        }
        div()
            .absolute()
            .inset_0()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.close_playset_menu(window, cx);
                    cx.stop_propagation();
                }),
            )
            .on_scroll_wheel(cx.listener(|this, _, window, cx| {
                this.close_playset_menu(window, cx);
                cx.stop_propagation();
            }))
            .child(
                gpui::anchored()
                    .anchor(gpui::Anchor::TopRight)
                    .position(menu.position)
                    .snap_to_window_with_margin(px(12.))
                    .child(motion::popup(
                        options,
                        "playset-menu-enter",
                        false,
                        &self.state.theme,
                    )),
            )
    }
    fn open_playset_delete(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.open_playset(EditorMode::Edit(id), window, cx);
        if let Some(form) = &mut self.playset_form {
            form.delete_confirm = true;
        }
        cx.notify();
    }
    fn playset_details_dialog(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let form = self.playset_form.as_ref().expect("playset details");
        let playset = self
            .state
            .playsets
            .iter()
            .find(|p| Some(&p.id) == form.id.as_ref());
        let mut body = div().flex_none().flex().flex_col().gap(px(14.));
        let mut actions = div().flex_none().flex().flex_wrap().gap(px(8.));
        if let Some(playset) = playset {
            body = body
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            div()
                                .max_w_full()
                                .text_size(px(24.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(breakable_content_text(&i18n::collection_name(
                                    &playset.name,
                                    playset.id == "default" && playset.name == "原版体验",
                                ))),
                        )
                        .child(
                            chip(
                                &self.state.theme,
                                if playset.active {
                                    tr("当前启用")
                                } else {
                                    tr("未启用")
                                },
                                t.accent_foreground,
                                t.accent_weak,
                            )
                            .flex_none(),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(t.text_muted))
                        .child(format!(
                            "ID: {} · {}",
                            playset.id,
                            format_ms(Some(playset.updated_at_ms))
                        )),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(t.text_muted))
                        .child(breakable_content_text(&format!(
                            "{}: {}",
                            tr("配方哈希"),
                            playset.package_set_hash
                        ))),
                );
            if playset.members.is_empty() {
                body = body.child(div().p(px(18.)).child(tr("空播放集")));
            }
            for member in &playset.members {
                let module = self.state.installed.iter().find(|m| m.id == member.mod_id);
                let name = module
                    .map(|m| self.state.content_text(&m.name))
                    .filter(|n| !n.is_empty())
                    .unwrap_or(&member.mod_id);
                let dependency = match member.dependencies_ok {
                    Some(true) => tr("依赖已核实"),
                    Some(false) => tr("存在未验证依赖或安装能力"),
                    None => tr("依赖未核实"),
                };
                let mut row = div()
                    .p(px(16.))
                    .rounded_lg()
                    .bg(rgb(t.surface_elevated))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(10.))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(breakable_content_text(name)),
                            )
                            .child(chip(
                                &self.state.theme,
                                if member.enabled {
                                    tr("标记启用")
                                } else {
                                    tr("标记停用")
                                },
                                t.accent_foreground,
                                t.accent_weak,
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .child(format!("{} · {}", member.version, dependency)),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(t.text_muted))
                            .child(breakable_content_text(&member.mod_id)),
                    );
                if let Some(module) = module {
                    row = row.child(
                        div()
                            .text_size(px(12.))
                            .child(format_bytes(module.files.iter().map(|f| f.size).sum())),
                    );
                }
                for path in &member.install_paths {
                    row = row.child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(t.text_muted))
                            .child(breakable_content_text(path)),
                    );
                }
                body = body.child(row);
            }
            let edit = playset.id.clone();
            let clone = edit.clone();
            let delete = edit.clone();
            actions = actions
                .child(
                    primary_button(&self.state.theme, tr("编辑播放集"))
                        .id("playset-detail-edit")
                        .press_feedback()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_playset(EditorMode::Edit(edit.clone()), window, cx)
                        })),
                )
                .child(
                    secondary_button(&self.state.theme, tr("克隆"))
                        .id("playset-detail-clone")
                        .press_feedback()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_playset(EditorMode::Clone(clone.clone()), window, cx)
                        })),
                )
                .child(
                    secondary_button(&self.state.theme, tr("删除"))
                        .id("playset-detail-delete")
                        .press_feedback()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_playset_delete(delete.clone(), window, cx)
                        })),
                );
        } else {
            body = body.child(tr("播放集不存在，请重新扫描"));
        }
        gallery::modal_backdrop().child(motion::popup(
            div()
                .id("playset-details")
                .role(gpui::Role::Dialog)
                .track_focus(&self.modal_focus)
                .w(px(
                    (f32::from(window.viewport_size().width) - 80.).clamp(500., 800.)
                ))
                .h(px(
                    (f32::from(window.viewport_size().height) - 80.).clamp(350., 760.)
                ))
                .p(px(24.))
                .rounded_xl()
                .bg(rgb(t.surface))
                .border_1()
                .border_color(rgb(t.border))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(16.))
                .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        this.close_modal(window, cx);
                        cx.stop_propagation();
                    }
                }))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(tr("播放集详情")),
                        )
                        .child(
                            secondary_button(&self.state.theme, tr("关闭"))
                                .id("playset-details-close")
                                .press_feedback()
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.close_modal(window, cx)),
                                ),
                        ),
                )
                .child(
                    div()
                        .id("playset-details-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .smooth_scroll("playset-details", &self.scrollers, cx)
                        .child(body),
                )
                .child(actions),
            "playset-details-enter",
            self.modal_closing,
            &self.state.theme,
        ))
    }
    fn open_playset(&mut self, mode: EditorMode, window: &mut Window, cx: &mut Context<Self>) {
        if self.content_busy && !matches!(&mode, EditorMode::View(_)) {
            self.state.status = tr("内容操作进行中，请完成后再编辑播放集").into();
            cx.notify();
            return;
        }
        if self.state.game().is_none() {
            self.state.status = tr("请选择可用的游戏实例").into();
            cx.notify();
            return;
        }
        let Some(instance) = self.state.active_instance() else {
            return;
        };
        let instance_id = instance.id.clone();
        let read_only = matches!(&mode, EditorMode::View(_));
        let (id, source_id) = match mode {
            EditorMode::New => (None, None),
            EditorMode::Clone(id) => (None, Some(id)),
            EditorMode::Edit(id) | EditorMode::View(id) => (Some(id.clone()), Some(id)),
        };
        let source = source_id
            .as_ref()
            .and_then(|id| self.state.playsets.iter().find(|p| &p.id == id));
        if source_id.is_some() && source.is_none() {
            self.state.status = tr("播放集不存在，请重新扫描").into();
            cx.notify();
            return;
        }
        let mut initial = source
            .map(|p| i18n::collection_name(&p.name, p.id == "default" && p.name == "原版体验"))
            .unwrap_or_default();
        if id.is_none() && source.is_some() {
            let base = format!("{} - {}", initial, tr("副本"));
            initial = base.clone();
            let mut number = 2;
            while self
                .state
                .playsets
                .iter()
                .any(|p| p.name.to_lowercase() == initial.to_lowercase())
            {
                initial = format!("{base} {number}");
                number += 1;
            }
        }
        let members = source
            .map(|p| p.members.iter().map(|m| m.mod_id.clone()).collect())
            .unwrap_or_default();
        let disabled = source
            .map(|p| {
                p.members
                    .iter()
                    .filter(|m| !m.enabled)
                    .map(|m| m.mod_id.clone())
                    .collect()
            })
            .unwrap_or_default();
        let name = cx.new(|cx| EditableTextState::new(StringStorage::from(initial), cx));
        let subscription = cx.subscribe(&name, |_, _, _: &TextChanged, cx| cx.notify());
        if self.playset_form.is_none() {
            self.return_focus = window.focused(cx);
        }
        if read_only {
            window.focus(&self.modal_focus, cx);
        } else {
            window.focus(&name.read(cx).focus_handle(cx), cx);
        }
        self.playset_form = Some(PlaysetForm {
            instance_id,
            id,
            source_id,
            name,
            members,
            error: None,
            delete_confirm: false,
            read_only,
            disabled,
            _subscription: subscription,
        });
        cx.notify();
    }
    fn save_playset_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &self.playset_form else {
            return;
        };
        if form.read_only {
            return;
        }
        let draft = dawn_app::PlaysetDraft {
            instance_id: form.instance_id.clone(),
            id: form.id.clone(),
            source_id: form.source_id.clone(),
            name: form.name.read(cx).as_str().into(),
            members: form.members.iter().cloned().collect(),
            enabled_members: Some(
                form.members
                    .iter()
                    .filter(|id| !form.disabled.contains(*id))
                    .cloned()
                    .collect(),
            ),
        };
        match self.state.save_playset(&draft) {
            Ok(_) => {
                self.state.status = tr("播放集已保存，游戏文件未改变").into();
                self.state.set_toast(
                    ToastLevel::Success,
                    "播放集已保存，游戏文件未改变",
                    self.state.status.clone(),
                );
                self.page_generation += 1;
                self.close_modal(window, cx);
            }
            Err(error) => {
                self.state
                    .set_toast(ToastLevel::Error, "保存播放集失败", error.clone());
                if let Some(form) = &mut self.playset_form {
                    form.error = Some(error);
                }
                cx.notify();
            }
        }
    }
    fn toggle_playset_member(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.playset_form {
            if !form.members.remove(id) {
                form.members.insert(id.into());
            }
            form.error = None;
        }
        cx.notify();
    }
    pub(super) fn page_playsets(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let Some(instance) = self
            .state
            .active_instance()
            .filter(|_| self.state.game().is_some())
        else {
            return card(&self.state.theme).child(empty_state(
                &self.state.theme,
                "+",
                tr("请选择可用的游戏实例"),
                tr("播放集保存在所选游戏实例中，请先创建或选择一个实例。"),
            ));
        };
        let mut root=div().w_full().flex().flex_col().gap(px(20.))
            .child(div().flex().flex_wrap().items_center().justify_between().gap(px(12.))
                .child(div().flex().flex_col().gap(px(6.))
                    .child(section_title(&self.state.theme,instance.name.clone()))
                    .child(div().text_size(px(12.)).text_color(rgb(t.text_muted)).child(if i18n::is_english(){format!("{} collections · This instance",self.state.playsets.len())} else {format!("{} 个播放集 · 当前实例",self.state.playsets.len())})))
                .child(primary_button(&self.state.theme,tr("新建播放集")).id("playset-create").press_feedback().focusable().tab_stop(true)
                    .on_key_down(cx.listener(|this,event:&gpui::KeyDownEvent,window,cx|{if matches!(event.keystroke.key.as_str(),"enter"|"space") {this.open_playset(EditorMode::New,window,cx);cx.stop_propagation();}}))
                    .on_click(cx.listener(|this,_,window,cx|this.open_playset(EditorMode::New,window,cx)))))
            .child(banner(&self.state.theme,tr("保存配方，准备下一次游玩"),tr("查看详情、编辑成员与启用标记，或删除播放集。保存修改只更新配方，实际文件部署尚未开放。"),t.info));
        // Match the sidebar and page margins; keep four equal columns on wide windows.
        let available = f32::from(window.viewport_size().width)
            - instances::RAIL_OFFSET
            - 2. * tk::space::SECTION;
        let columns = ((available + 16.) / 296.).floor().clamp(1., 4.) as u16;
        let mut list = div()
            .w_full()
            .grid()
            .grid_cols(columns)
            .items_start()
            .gap(px(16.));
        for playset in &self.state.playsets {
            let name = i18n::collection_name(
                &playset.name,
                playset.id == "default" && playset.name == "原版体验",
            );
            let enabled = playset.members.iter().filter(|m| m.enabled).count();
            let mut tile = card(&self.state.theme)
                .w_full()
                .min_w_0()
                .max_w_full()
                .h_auto()
                .self_start()
                .flex_none()
                .gap(px(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .child(self.instance_icon(
                            instance.icon,
                            instance.custom_icon.as_deref(),
                            42.,
                        ))
                        .child(chip(
                            &self.state.theme,
                            if playset.active {
                                tr("当前启用")
                            } else {
                                tr("未启用")
                            },
                            if playset.active {
                                t.success
                            } else {
                                t.accent_foreground
                            },
                            if playset.active {
                                mix(t.success, t.surface, 0.14)
                            } else {
                                t.accent_weak
                            },
                        )),
                )
                .child(
                    div()
                        .text_size(px(20.))
                        .line_height(relative(1.25))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(breakable_content_text(&name)),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(t.text_muted))
                        .child(if i18n::is_english() {
                            format!(
                                "{} mods · {} included as enabled",
                                playset.members.len(),
                                enabled
                            )
                        } else {
                            format!(
                                "{} 个成员 · {} 个标记为启用",
                                playset.members.len(),
                                enabled
                            )
                        }),
                );
            let mut names = Vec::new();
            for member in playset.members.iter().take(3) {
                let name = self
                    .state
                    .installed
                    .iter()
                    .find(|m| m.id == member.mod_id)
                    .map(|m| self.state.content_text(&m.name))
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&member.mod_id);
                names.push(name.to_string());
            }
            if names.is_empty() {
                tile = tile.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(t.text_subtle))
                        .child(tr("空播放集")),
                );
            } else {
                tile = tile.child(
                    div()
                        .text_size(px(12.))
                        .line_height(relative(1.5))
                        .text_color(rgb(t.text_muted))
                        .child(names.join(" · ")),
                );
            }
            let view_id = playset.id.clone();
            let menu_id = view_id.clone();
            let actions = div()
                .w_full()
                .flex()
                .justify_end()
                .items_center()
                .gap(px(8.))
                .child(
                    secondary_button(&self.state.theme, tr("详情"))
                        .id(gpui::SharedString::from(format!("view-playset-{view_id}")))
                        .press_feedback()
                        .role(gpui::Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .gap(px(8.))
                        .child(northeast_arrow(t.text))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_playset(EditorMode::View(view_id.clone()), window, cx)
                        })),
                )
                .child(
                    secondary_button(&self.state.theme, "")
                        .id(gpui::SharedString::from(format!("more-playset-{menu_id}")))
                        .press_feedback()
                        .role(gpui::Role::Button)
                        .aria_label(tr("播放集更多操作"))
                        .aria_expanded(self.playset_menu.as_ref().is_some_and(|m| m.id == menu_id))
                        .focusable()
                        .tab_stop(true)
                        .w(px(tk::size::CONTROL))
                        .px(px(0.))
                        .gap(px(3.))
                        .child(div().size(px(3.)).rounded_full().bg(rgb(t.text)))
                        .child(div().size(px(3.)).rounded_full().bg(rgb(t.text)))
                        .child(div().size(px(3.)).rounded_full().bg(rgb(t.text)))
                        .on_click(cx.listener(
                            move |this, event: &gpui::ClickEvent, window, cx| {
                                this.return_focus = window.focused(cx);
                                this.playset_menu = Some(PlaysetMenu {
                                    id: menu_id.clone(),
                                    position: event.position() + gpui::point(px(0.), px(10.)),
                                    selected: 0,
                                });
                                window.focus(&this.modal_focus, cx);
                                cx.notify();
                            },
                        )),
                );
            tile = tile.child(actions);
            list = list.child(tile);
        }
        if self.state.playsets.is_empty() {
            list = list.child(
                card(&self.state.theme).child(
                    div()
                        .text_color(rgb(t.warning))
                        .text_size(px(12.))
                        .child(i18n::message(&self.state.scp.detail())),
                ),
            );
        }
        root = root.child(list);
        root
    }
    pub(super) fn playset_dialog(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let form = self.playset_form.as_ref().expect("open playset form");
        if form.read_only {
            return self.playset_details_dialog(window, cx);
        }
        let t = self.state.theme.tokens;
        let title = if form.id.is_some() {
            tr("编辑播放集")
        } else if form.source_id.is_some() {
            tr("克隆播放集")
        } else {
            tr("新建播放集")
        };
        let width = (f32::from(window.viewport_size().width) - 80.).clamp(540., 780.);
        let height = (f32::from(window.viewport_size().height) - 80.).clamp(400., 720.);
        let mut body=div().flex_none().flex().flex_col().gap(px(16.))
            .child(div().flex().flex_col().gap(px(7.)).child(div().text_size(px(12.)).text_color(rgb(t.text_muted)).child(tr("播放集名称")))
                .child(text_input("playset-name").state(form.name.downgrade()).placeholder(tr("给这套组合起个名字").to_string()).placeholder_color(rgb(t.text_subtle)).caret_color(gpui::rgb_to_hsla(rgb(t.primary))).caret_blink_interval_500ms()
                    .w_full().min_h(px(42.)).whitespace_nowrap().px(px(12.)).py(px(10.)).rounded_lg().border_1().border_color(rgb(t.border)).bg(rgb(t.bg)).text_size(px(14.))))
            .child(div().text_size(px(12.)).line_height(relative(1.5)).text_color(rgb(t.text_muted)).child(tr("选择由 Dawn 管理的已安装模组。未登记的 package 不会被移动；克隆会保留成员的启用标记。")))
            .child(div().flex().items_center().justify_between().gap(px(8.))
                .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(if i18n::is_english(){format!("Selected mods: {}",form.members.len())} else {format!("已选模组：{}",form.members.len())}))
                .child(text_button(&self.state.theme,tr("清空选择")).id("playset-clear-members").press_feedback().on_click(cx.listener(|this,_,_,cx|{if let Some(f)=&mut this.playset_form {f.members.clear();}cx.notify();}))));
        if form
            .id
            .as_ref()
            .is_some_and(|id| self.state.playsets.iter().any(|p| &p.id == id && p.active))
        {
            body=body.child(banner(&self.state.theme,tr("编辑当前启用的播放集"),tr("改名直接保留启用状态。修改成员或启用标记只保存配方，现有加载集合另存为当前游戏配置；游戏文件不变。"),t.info));
        }
        let mut modules = self.state.installed.iter().collect::<Vec<_>>();
        modules.sort_by_key(|m| self.state.content_text(&m.name).to_lowercase());
        for module in modules {
            let selected = form.members.contains(&module.id);
            let id = module.id.clone();
            let key_id = id.clone();
            let enable_id = id.clone();
            let enable_key_id = id.clone();
            let enabled = !form.disabled.contains(&id);
            let name = self.state.content_text(&module.name);
            let name = if name.is_empty() {
                module.id.as_str()
            } else {
                name
            };
            let marker = div()
                .size(px(18.))
                .flex_none()
                .rounded_sm()
                .border_1()
                .border_color(rgb(t.primary))
                .bg(rgb(if selected { t.primary } else { t.bg }))
                .when(selected, |d| d.child(checkmark(t.primary_foreground)));
            body = body.child(
                div()
                    .id(gpui::SharedString::from(format!("playset-member-{id}")))
                    .role(gpui::Role::CheckBox)
                    .aria_toggled(if selected {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .focusable()
                    .tab_stop(true)
                    .p(px(12.))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(if selected { t.primary } else { t.border }))
                    .bg(rgb(if selected {
                        t.accent_weak
                    } else {
                        t.surface_elevated
                    }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(t.surface_hover)))
                    .focus(move |s| s.border_color(rgb(t.primary)))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(marker)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(div().text_size(px(13.)).truncate().child(name.to_string()))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(t.text_muted))
                                    .child(module.version.clone()),
                            ),
                    )
                    .when(selected, |row| {
                        row.child(
                            div()
                                .id(gpui::SharedString::from(format!(
                                    "playset-enabled-{enable_id}"
                                )))
                                .role(gpui::Role::Switch)
                                .aria_label(format!("{} · {}", name, tr("启用此成员")))
                                .aria_toggled(if enabled {
                                    gpui::Toggled::True
                                } else {
                                    gpui::Toggled::False
                                })
                                .focusable()
                                .tab_stop(true)
                                .w(px(48.))
                                .h(px(36.))
                                .flex_none()
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .child(
                                    div()
                                        .w(px(44.))
                                        .h(px(26.))
                                        .rounded_full()
                                        .p(px(3.))
                                        .bg(rgb(if enabled { t.primary } else { t.border }))
                                        .flex()
                                        .items_center()
                                        .when(enabled, |s| s.justify_end())
                                        .when(!enabled, |s| s.justify_start())
                                        .child(div().size(px(20.)).rounded_full().bg(rgb(
                                            if enabled {
                                                t.primary_foreground
                                            } else {
                                                t.text_muted
                                            },
                                        ))),
                                )
                                .capture_key_up(|event: &gpui::KeyUpEvent, _, cx| {
                                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                        cx.stop_propagation();
                                    }
                                })
                                .on_key_down(cx.listener(
                                    move |this, event: &gpui::KeyDownEvent, _, cx| {
                                        if matches!(event.keystroke.key.as_str(), "enter" | "space")
                                        {
                                            if let Some(form) = &mut this.playset_form {
                                                if !form.disabled.remove(&enable_key_id) {
                                                    form.disabled.insert(enable_key_id.clone());
                                                }
                                            }
                                            cx.stop_propagation();
                                            cx.notify();
                                        }
                                    },
                                ))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(form) = &mut this.playset_form {
                                        if !form.disabled.remove(&enable_id) {
                                            form.disabled.insert(enable_id.clone());
                                        }
                                    }
                                    cx.stop_propagation();
                                    cx.notify();
                                })),
                        )
                    })
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.toggle_playset_member(&id, cx)),
                    )
                    .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            this.toggle_playset_member(&key_id, cx);
                            cx.stop_propagation();
                        }
                    })),
            );
        }
        if self.state.installed.is_empty() {
            body = body.child(
                div()
                    .rounded_lg()
                    .p(px(20.))
                    .bg(rgb(t.surface_elevated))
                    .text_size(px(13.))
                    .text_color(rgb(t.text_muted))
                    .child(tr("尚无由 Dawn 管理的模组，可以先保存空播放集。")),
            );
        }
        if let Some(error) = &form.error {
            body = body.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.danger))
                    .child(i18n::message(error)),
            );
        }
        if form.delete_confirm {
            body = body.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.warning))
                    .child(tr("删除只移除这个播放集，模组文件和存档保留。若当前启用，现有加载集合将保留为当前游戏配置。")),
            );
        }
        let mut footer = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.));
        if form.id.is_some() {
            footer = footer.child(
                secondary_button(
                    &self.state.theme,
                    if form.delete_confirm {
                        tr("确认删除配方")
                    } else {
                        tr("删除配方")
                    },
                )
                .id("playset-delete")
                .press_feedback()
                .on_click(cx.listener(|this, _, window, cx| {
                    let Some(form) = &mut this.playset_form else {
                        return;
                    };
                    if !form.delete_confirm {
                        form.delete_confirm = true;
                        cx.notify();
                        return;
                    }
                    let instance = form.instance_id.clone();
                    let id = form.id.clone().expect("editing playset");
                    match this.state.delete_playset(&instance, &id) {
                        Ok(()) => {
                            this.state.status = tr("播放集配方已删除，文件已保留").into();
                            this.state.set_toast(
                                ToastLevel::Success,
                                "播放集配方已删除，文件已保留",
                                this.state.status.clone(),
                            );
                            this.close_modal(window, cx);
                        }
                        Err(error) => {
                            this.state.set_toast(
                                ToastLevel::Error,
                                "删除播放集失败",
                                error.clone(),
                            );
                            if let Some(f) = &mut this.playset_form {
                                f.error = Some(error);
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
                    .child(tr("保存后不会自动启用")),
            );
        }
        footer = footer.child(
            div()
                .flex()
                .gap(px(8.))
                .child(
                    secondary_button(&self.state.theme, tr("取消"))
                        .id("playset-cancel")
                        .press_feedback()
                        .on_click(cx.listener(|this, _, window, cx| this.close_modal(window, cx))),
                )
                .child(
                    primary_button(&self.state.theme, tr("保存配方"))
                        .id("playset-save")
                        .press_feedback()
                        .on_click(
                            cx.listener(|this, _, window, cx| this.save_playset_form(window, cx)),
                        ),
                ),
        );
        gallery::modal_backdrop().child(motion::popup(
            div()
                .id("playset-dialog")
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
                .gap(px(18.))
                .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => {
                            this.close_modal(window, cx);
                            cx.stop_propagation();
                        }
                        "enter" if event.keystroke.modifiers.control => {
                            this.save_playset_form(window, cx);
                            cx.stop_propagation();
                        }
                        "tab" => {
                            if event.keystroke.modifiers.shift {
                                window.focus_prev(cx);
                            } else {
                                window.focus_next(cx);
                            }
                            if !this.modal_focus.contains_focused(window, cx)
                                && let Some(form) = &this.playset_form
                            {
                                window.focus(&form.name.read(cx).focus_handle(cx), cx);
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
                                .child(title),
                        )
                        .child(
                            secondary_button(&self.state.theme, tr("关闭"))
                                .id("playset-close")
                                .press_feedback()
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.close_modal(window, cx)),
                                ),
                        ),
                )
                .child(
                    div()
                        .id("playset-form-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .smooth_scroll("playset-form", &self.scrollers, cx)
                        .child(body),
                )
                .child(footer),
            "playset-dialog-enter",
            self.modal_closing,
            &self.state.theme,
        ))
    }
}
fn checkmark(color: u32) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut path = gpui::PathBuilder::stroke(px(1.8));
            path.move_to(gpui::point(
                bounds.origin.x + px(4.),
                bounds.origin.y + px(9.),
            ));
            path.line_to(gpui::point(
                bounds.origin.x + px(8.),
                bounds.origin.y + px(13.),
            ));
            path.line_to(gpui::point(
                bounds.origin.x + px(14.),
                bounds.origin.y + px(5.),
            ));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
        },
    )
    .size(px(18.))
}

fn northeast_arrow(color: u32) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut path = gpui::PathBuilder::stroke(px(1.6));
            path.move_to(bounds.origin + gpui::point(px(3.), px(12.)));
            path.line_to(bounds.origin + gpui::point(px(12.), px(3.)));
            path.move_to(bounds.origin + gpui::point(px(5.), px(3.)));
            path.line_to(bounds.origin + gpui::point(px(12.), px(3.)));
            path.line_to(bounds.origin + gpui::point(px(12.), px(10.)));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
        },
    )
    .size(px(15.))
}
