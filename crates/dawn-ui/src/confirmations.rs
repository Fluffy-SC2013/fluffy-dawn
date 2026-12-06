use super::*;

pub(super) struct UninstallConfirmation {
    id: String,
    installed: bool,
    name: String,
    instance: Option<String>,
    cancel_focus: gpui::FocusHandle,
    remove_focus: gpui::FocusHandle,
}

impl DawnAppView {
    pub(super) fn open_uninstall_confirmation(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.content_busy || self.modal_closing {
            return;
        }
        let Some(item) = self
            .state
            .content_catalog()
            .into_iter()
            .find(|i| i.id == id)
        else {
            return;
        };
        self.return_focus = window.focused(cx);
        let cancel_focus = cx.focus_handle();
        window.focus(&cancel_focus, cx);
        self.uninstall_confirmation = Some(UninstallConfirmation {
            id,
            installed: item.managed,
            name: item.name,
            instance: self.state.settings.active_instance.clone(),
            cancel_focus,
            remove_focus: cx.focus_handle(),
        });
        cx.notify();
    }

    pub(super) fn content_remove_button(
        &self,
        item: &catalog::ContentItem,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = item.id.clone();
        let keyboard_id = id.clone();
        let label = match (item.managed, i18n::is_english()) {
            (true, true) => "Uninstall",
            (true, false) => "卸载",
            (false, true) => "Remove",
            (false, false) => "移除",
        };
        let primary = self.state.theme.tokens.primary;
        secondary_button(&self.state.theme, label)
            .id(gpui::SharedString::from(format!("content-remove-{id}")))
            .flex_none()
            .role(gpui::Role::Button)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_color(rgb(primary)))
            .press_feedback()
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        this.open_uninstall_confirmation(keyboard_id.clone(), window, cx);
                        cx.stop_propagation();
                    }
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_uninstall_confirmation(id.clone(), window, cx);
            }))
    }

    fn confirm_uninstall(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal_closing {
            return;
        }
        let Some(form) = &self.uninstall_confirmation else {
            return;
        };
        let id = form.id.clone();
        if form.instance != self.state.settings.active_instance {
            self.state.set_toast(
                ToastLevel::Error,
                "安装目标已改变",
                "请重新选择当前实例中的模组。",
            );
        } else if let Err(error) = if form.installed {
            self.state.uninstall_mod(&id)
        } else {
            self.state.remove_uninstalled_content(&id)
        } {
            self.state.set_toast(ToastLevel::Error, "卸载失败", error);
        } else {
            self.state.refresh();
            self.content_selected = None;
        }
        self.close_modal(window, cx);
    }

    pub(super) fn uninstall_confirmation_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let form = self
            .uninstall_confirmation
            .as_ref()
            .expect("confirmation open");
        let t = self.state.theme.tokens;
        let width = (f32::from(window.viewport_size().width) - 48.).clamp(280., 520.);
        let cancel = if i18n::is_english() {
            "Cancel"
        } else {
            "取消"
        };
        let remove = match (form.installed, i18n::is_english()) {
            (true, true) => "Force remove",
            (true, false) => "强制移除",
            (false, true) => "Remove",
            (false, false) => "移除",
        };
        gallery::modal_backdrop().occlude().child(motion::popup(
            div().id("uninstall-confirmation").role(gpui::Role::Dialog)
                .track_focus(&self.modal_focus)
                .w(px(width)).p(px(24.)).rounded_xl()
                .bg(rgb(t.surface)).border_1().border_color(rgb(t.border)).shadow_lg()
                .flex().flex_col().gap(px(18.))
                .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => { this.close_modal(window, cx); cx.stop_propagation(); }
                        "tab" => {
                            if let Some(form) = &this.uninstall_confirmation {
                                if form.cancel_focus.is_focused(window) {
                                    window.focus(&form.remove_focus, cx);
                                } else {
                                    window.focus(&form.cancel_focus, cx);
                                }
                            }
                            cx.stop_propagation();
                        }
                        "enter" | "space" => {
                            if let Some(form) = &this.uninstall_confirmation {
                                if form.remove_focus.is_focused(window) {
                                    this.confirm_uninstall(window, cx);
                                } else {
                                    this.close_modal(window, cx);
                                }
                            }
                            cx.stop_propagation();
                        }
                        _ => {}
                    }
                }))
                .child(div().text_size(px(24.)).font_weight(FontWeight::SEMIBOLD)
                    .child(match (form.installed, i18n::is_english()) {
                        (true,true) => "Uninstall this mod?", (true,false) => "卸载此 Mod？",
                        (false,true) => "Remove this content?", (false,false) => "移除此内容？",
                    }))
                .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(form.name.clone()))
                .child(div().text_size(px(14.)).line_height(relative(1.6)).text_color(rgb(t.text_muted))
                    .child(if !form.installed {
                        if i18n::is_english() { "Remove this uninstalled content from the current instance's list? You can import and install it again." }
                        else { "将此未安装内容从当前实例的列表中移除？之后仍可重新导入并安装。" }
                    } else if i18n::is_english() {
                        "Removing this mod may affect saves that use it, causing missing content or loading failures. It will also be removed from all playsets. You can install it again."
                    } else {
                        "卸载可能影响使用此 Mod 的存档，导致内容丢失或无法正常加载。它也会从所有播放集中移除，之后仍可重新安装。"
                    }))
                .child(div().flex().justify_end().gap(px(8.))
                    .child(secondary_button(&self.state.theme, cancel).id("uninstall-cancel")
                        .role(gpui::Role::Button).track_focus(&form.cancel_focus).tab_stop(true)
                        .focus_visible(|s| s.border_color(rgb(t.primary)))
                        .press_feedback().on_click(cx.listener(|this, _, window, cx| this.close_modal(window, cx))))
                    .child(primary_button(&self.state.theme, remove).id("uninstall-force")
                        .role(gpui::Role::Button).track_focus(&form.remove_focus).tab_stop(true)
                        .focus_visible(|s| s.border_1().border_color(rgb(t.text)))
                        .press_feedback().on_click(cx.listener(|this, _, window, cx| this.confirm_uninstall(window, cx))))),
            "uninstall-confirmation-enter", self.modal_closing, &self.state.theme,
        ))
    }
}
