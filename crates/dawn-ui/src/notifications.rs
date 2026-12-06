use super::*;
use dawn_app::NotificationCategory;

impl DawnAppView {
    pub(super) fn start_native_package_install(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.content_busy {
            return;
        }
        let Some(target_picker) = self.state.native_target_dialog() else {
            self.state.set_toast(
                ToastLevel::Error,
                "无法安装原生 package",
                "请选择可用的游戏实例",
            );
            cx.notify();
            return;
        };
        let source_picker = self.state.native_source_dialog().set_parent(window);
        let target_picker = target_picker.set_parent(window);
        let instance = self.state.settings.active_instance.clone();
        self.content_busy = true;
        cx.spawn(async move |this, cx| {
            let selection = if let Some(source) = source_picker.pick_file().await {
                target_picker
                    .pick_folder()
                    .await
                    .map(|target| (source.path().to_path_buf(), target.path().to_path_buf()))
            } else {
                None
            };
            let _ = this.update(cx, |this, cx| {
                this.content_busy = false;
                let Some((source, target)) = selection else {
                    cx.notify();
                    return;
                };
                if this.state.settings.active_instance != instance {
                    this.state.set_toast(
                        ToastLevel::Error,
                        "安装目标已改变",
                        "请重新选择当前实例中的模组再安装。",
                    );
                    cx.notify();
                    return;
                }
                match this.state.install_native_package_from(source, target) {
                    Ok(()) => {
                        let status = this.state.status.clone();
                        this.state.refresh();
                        this.state.status = status;
                    }
                    Err(error) => {
                        this.state.status = error.clone();
                        if !this
                            .state
                            .toast
                            .as_ref()
                            .is_some_and(|toast| toast.detail == error)
                        {
                            this.state
                                .set_toast(ToastLevel::Error, "无法安装原生 package", error);
                        }
                    }
                }
                this.content_selected = None;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn start_scmod_install(
        &mut self,
        hash: String,
        allow_unverified: bool,
        cx: &mut Context<Self>,
    ) {
        if self.content_busy {
            return;
        }
        self.content_busy = true;
        self.dependency_retry = None;
        if let Some(instance) = self.state.settings.active_instance.clone() {
            self.state.record_install_attempt(
                &instance,
                &hash,
                dawn_app::InstallPhase::Installing,
                "",
            );
        }
        self.state.status = tr("正在校验并安装…").into();
        self.state.notify_event(
            NotificationCategory::Mods,
            ToastLevel::Info,
            "正在安装 SCMOD",
            "正在校验归档、依赖与安装目标，请稍候。",
        );
        let mut snapshot = self.state.clone();
        let instance = snapshot.settings.active_instance.clone();
        let name = snapshot
            .library
            .iter()
            .find(|p| p.archive_hash == hash)
            .map(|p| snapshot.content_text(&p.name).to_string())
            .unwrap_or_else(|| hash.clone());
        let retry_hash = hash.clone();
        let task = cx.background_executor().spawn(async move {
            let result = snapshot.install_scmod_with_options(&hash, allow_unverified);
            (snapshot, result)
        });
        cx.spawn(async move |this, cx| {
            let (snapshot, result) = task.await;
            let _ = this.update(cx, |this, cx| {
                this.content_busy = false;
                if let Some(instance) = instance.as_deref() {
                    this.state.record_install_attempt(
                        instance,
                        &retry_hash,
                        if result.is_ok() {
                            dawn_app::InstallPhase::Succeeded
                        } else {
                            dawn_app::InstallPhase::Failed
                        },
                        result.as_ref().err().cloned().unwrap_or_default(),
                    );
                }
                let target = snapshot
                    .active_instance()
                    .map(|i| i.name.clone())
                    .unwrap_or_default();
                if result.is_ok() && instance == this.state.settings.active_instance {
                    this.state.scan = snapshot.scan;
                    this.state.scp = snapshot.scp;
                    this.state.installed = snapshot.installed;
                    this.state.native_mods = snapshot.native_mods;
                    this.state.library = snapshot.library;
                    this.state.presentations = snapshot.presentations;
                    this.state.playsets = snapshot.playsets;
                    this.state.playset = snapshot.playset;
                }
                let (level, title, detail) = match result {
                    Ok(_) if allow_unverified => (
                        ToastLevel::Warning,
                        "SCMOD 已安装，仍有未验证项",
                        format!(
                            "{name} · {target}\n{}",
                            tr("已按你的选择完成安装，部分 Mod 依赖仍未核实。")
                        ),
                    ),
                    Ok(event) => (
                        ToastLevel::Success,
                        match event.change {
                            dawn_sdk::ModChange::Update { .. } => "SCMOD 更新成功",
                            dawn_sdk::ModChange::Unchanged => "SCMOD 已是当前修订",
                            _ => "SCMOD 安装成功",
                        },
                        format!("{name} · {target}"),
                    ),
                    Err(error) => {
                        if error.starts_with("dependency_unverified:") {
                            this.dependency_retry = Some((retry_hash, instance));
                        }
                        (
                            ToastLevel::Error,
                            "SCMOD 安装失败",
                            format!("{error}\n{name} · {target}"),
                        )
                    }
                };
                this.state.status = detail.clone();
                this.state.notify_event_for_instance(
                    NotificationCategory::Mods,
                    level,
                    title,
                    detail,
                    Some(target),
                );
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn notification_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let unread = self.state.notifications.unread();
        secondary_button(&self.state.theme, tr("通知"))
            .id("notifications-open")
            .press_feedback()
            .role(gpui::Role::Button)
            .focusable()
            .tab_stop(true)
            .child(if unread > 0 {
                format!("  {unread}")
            } else {
                String::new()
            })
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    this.open_notifications(window, cx);
                    cx.stop_propagation();
                }
            }))
            .on_click(cx.listener(|this, _, window, cx| this.open_notifications(window, cx)))
    }
    fn open_notifications(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.return_focus = window.focused(cx);
        self.notifications_open = true;
        self.state.mark_notifications_read();
        window.focus(&self.modal_focus, cx);
        cx.notify();
    }
    pub(super) fn notification_panel(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut categories = div().flex().flex_wrap().gap(px(6.));
        for (index, label) in ["全部", "模组", "游戏", "系统"].into_iter().enumerate() {
            categories = categories.child(
                segment_button(
                    &self.state.theme,
                    tr(label),
                    self.notification_category == index,
                )
                .id(("notification-category", index))
                .press_feedback()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.notification_category = index;
                    cx.notify();
                })),
            );
        }
        let mut results = div().flex().flex_wrap().gap(px(6.));
        for (index, label) in ["全部状态", "成功", "失败", "提示"].into_iter().enumerate()
        {
            results = results.child(
                segment_button(
                    &self.state.theme,
                    tr(label),
                    self.notification_result == index,
                )
                .id(("notification-result", index))
                .press_feedback()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.notification_result = index;
                    cx.notify();
                })),
            );
        }
        let mut messages = div().flex().flex_col().gap(px(10.));
        let mut count = 0;
        for item in &self.state.notifications.items {
            let category = match item.category {
                NotificationCategory::Mods => 1,
                NotificationCategory::Game => 2,
                NotificationCategory::System => 3,
            };
            let result = match item.level {
                ToastLevel::Success => 1,
                ToastLevel::Error => 2,
                _ => 3,
            };
            if self.notification_category != 0 && self.notification_category != category {
                continue;
            }
            if self.notification_result != 0 && self.notification_result != result {
                continue;
            }
            count += 1;
            let color = match item.level {
                ToastLevel::Success => t.success,
                ToastLevel::Error => t.danger,
                ToastLevel::Warning => t.warning,
                _ => t.info,
            };
            let label = match item.level {
                ToastLevel::Success => "成功",
                ToastLevel::Error => "失败",
                ToastLevel::Warning => "警告",
                _ => "提示",
            };
            messages = messages.child(
                div()
                    .flex_none()
                    .p(px(14.))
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
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(i18n::message(&item.title)),
                            )
                            .child(chip(
                                &self.state.theme,
                                tr(label),
                                color,
                                mix(color, t.surface, 0.12),
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.5))
                            .child(breakable_content_text(&i18n::message(&item.detail))),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(t.text_muted))
                            .child(format!(
                                "{} · {}",
                                format_ms(Some(item.time_ms)),
                                item.instance.as_deref().unwrap_or(tr("系统"))
                            )),
                    ),
            );
        }
        if count == 0 {
            messages = messages.child(
                div()
                    .p(px(28.))
                    .text_size(px(13.))
                    .text_color(rgb(t.text_muted))
                    .child(tr("暂无此类通知")),
            );
        }
        let panel = div()
            .id("notification-center")
            .role(gpui::Role::Dialog)
            .track_focus(&self.modal_focus)
            .w(px((f32::from(window.viewport_size().width) - 48.).min(560.)))
            .h(px(
                (f32::from(window.viewport_size().height) - 170.).max(240.)
            ))
            .p(px(20.))
            .rounded_xl()
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(t.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(14.))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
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
                            .text_size(px(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr("通知中心")),
                    )
                    .child(
                        text_button(&self.state.theme, tr("关闭"))
                            .id("notifications-close")
                            .press_feedback()
                            .on_click(
                                cx.listener(|this, _, window, cx| this.close_modal(window, cx)),
                            ),
                    ),
            )
            .child(categories)
            .child(results)
            .child(
                div()
                    .id("notifications-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .smooth_scroll("notification-history", &self.scrollers, cx)
                    .child(messages),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(t.text_muted))
                            .child(tr("本地保留最近 200 条消息")),
                    )
                    .child(
                        text_button(&self.state.theme, tr("清空历史"))
                            .id("notifications-clear")
                            .press_feedback()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.clear_notifications();
                                cx.notify();
                            })),
                    ),
            );
        div()
            .absolute()
            .inset_0()
            .bg(gpui::rgba(0x00000070))
            .flex()
            .items_start()
            .justify_end()
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
            .pt(px(130.))
            .pr(px(24.))
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_modal(window, cx)),
            )
            .child(motion::popup(
                panel,
                "notification-panel-enter",
                self.modal_closing,
                &self.state.theme,
            ))
    }
}
