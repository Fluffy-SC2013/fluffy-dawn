use super::*;
use gpui::Focusable;
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged, text_input};
use std::collections::BTreeSet;

pub(super) enum EditorMode {
    New,
    Clone(String),
    Edit(String),
}
pub(super) struct PlaysetForm {
    instance_id: String,
    id: Option<String>,
    source_id: Option<String>,
    name: gpui::Entity<EditableTextState>,
    members: BTreeSet<String>,
    error: Option<String>,
    delete_confirm: bool,
    _subscription: gpui::Subscription,
}
impl DawnAppView {
    fn open_playset(&mut self, mode: EditorMode, window: &mut Window, cx: &mut Context<Self>) {
        if self.content_busy {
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
        let (id, source_id) = match mode {
            EditorMode::New => (None, None),
            EditorMode::Clone(id) => (None, Some(id)),
            EditorMode::Edit(id) => (Some(id.clone()), Some(id)),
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
        let name = cx.new(|cx| EditableTextState::new(StringStorage::from(initial), cx));
        let subscription = cx.subscribe(&name, |_, _, _: &TextChanged, cx| cx.notify());
        self.return_focus = window.focused(cx);
        window.focus(&name.read(cx).focus_handle(cx), cx);
        self.playset_form = Some(PlaysetForm {
            instance_id,
            id,
            source_id,
            name,
            members,
            error: None,
            delete_confirm: false,
            _subscription: subscription,
        });
        cx.notify();
    }
    fn save_playset_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &self.playset_form else {
            return;
        };
        let draft = dawn_app::PlaysetDraft {
            instance_id: form.instance_id.clone(),
            id: form.id.clone(),
            source_id: form.source_id.clone(),
            name: form.name.read(cx).as_str().into(),
            members: form.members.iter().cloned().collect(),
        };
        match self.state.save_playset(&draft) {
            Ok(_) => {
                self.state.status = tr("播放集配方已保存，尚未启用").into();
                self.page_generation += 1;
                self.close_modal(window, cx);
            }
            Err(error) => {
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
    pub(super) fn page_playsets(&self, cx: &mut Context<Self>) -> Div {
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
                .child(primary_button(&self.state.theme,tr("新建播放集")).id("playset-create").focusable().tab_stop(true)
                    .on_key_down(cx.listener(|this,event:&gpui::KeyDownEvent,window,cx|{if matches!(event.keystroke.key.as_str(),"enter"|"space") {this.open_playset(EditorMode::New,window,cx);cx.stop_propagation();}}))
                    .on_click(cx.listener(|this,_,window,cx|this.open_playset(EditorMode::New,window,cx)))))
            .child(banner(&self.state.theme,tr("保存配方，准备下一次游玩"),tr("可新建、克隆和编辑未启用的播放集。保存只更新配方；实际切换与游戏文件部署尚未开放。"),t.info));
        let mut list = div().flex().flex_wrap().items_start().gap(px(16.));
        for playset in &self.state.playsets {
            let name = i18n::collection_name(
                &playset.name,
                playset.id == "default" && playset.name == "原版体验",
            );
            let enabled = playset.members.iter().filter(|m| m.enabled).count();
            let mut tile = card(&self.state.theme)
                .w(px(300.))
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
            let clone_id = playset.id.clone();
            let mut actions = div().flex().flex_wrap().gap(px(8.)).child(
                secondary_button(&self.state.theme, tr("克隆"))
                    .id(gpui::SharedString::from(format!(
                        "clone-playset-{}",
                        playset.id
                    )))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_playset(EditorMode::Clone(clone_id.clone()), window, cx)
                    })),
            );
            if !playset.active {
                let id = playset.id.clone();
                actions = actions.child(
                    secondary_button(&self.state.theme, tr("编辑配方"))
                        .id(gpui::SharedString::from(format!("edit-playset-{id}")))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_playset(EditorMode::Edit(id.clone()), window, cx)
                        })),
                );
            }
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
                .child(text_button(&self.state.theme,tr("清空选择")).id("playset-clear-members").on_click(cx.listener(|this,_,_,cx|{if let Some(f)=&mut this.playset_form {f.members.clear();}cx.notify();}))));
        let mut modules = self.state.installed.iter().collect::<Vec<_>>();
        modules.sort_by_key(|m| self.state.content_text(&m.name).to_lowercase());
        for module in modules {
            let selected = form.members.contains(&module.id);
            let id = module.id.clone();
            let key_id = id.clone();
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
                    .child(tr("只删除播放集配方，模组文件和存档都会保留。")),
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
                            this.close_modal(window, cx);
                        }
                        Err(error) => {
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
                        .on_click(cx.listener(|this, _, window, cx| this.close_modal(window, cx))),
                )
                .child(
                    primary_button(&self.state.theme, tr("保存配方"))
                        .id("playset-save")
                        .on_click(
                            cx.listener(|this, _, window, cx| this.save_playset_form(window, cx)),
                        ),
                ),
        );
        gallery::modal_backdrop().child(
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
                        .child(body),
                )
                .child(footer),
        )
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
