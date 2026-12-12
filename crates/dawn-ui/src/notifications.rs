use super::*;
use dawn_app::NotificationCategory;

use std::path::PathBuf;

pub(super) enum ImportSource {
    Archive,
    Package,
    Drop(Vec<PathBuf>),
}

#[derive(Default)]
struct ImportBatch {
    archives: Vec<PathBuf>,
    packages: Vec<PathBuf>,
    unsupported: Vec<PathBuf>,
}
impl ImportBatch {
    fn classify(paths: Vec<PathBuf>) -> Self {
        let mut batch = Self::default();
        for path in paths {
            match path.extension().and_then(|e| e.to_str()) {
                Some(ext) if ext.eq_ignore_ascii_case("scmod") => batch.archives.push(path),
                Some(ext) if ext.eq_ignore_ascii_case("package") => batch.packages.push(path),
                _ => batch.unsupported.push(path),
            }
        }
        batch
    }
}
impl DawnAppView {
    pub(super) fn start_import(
        &mut self,
        source: ImportSource,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.content_busy {
            self.state
                .set_toast(ToastLevel::Info, "正在校验…", "请稍后重试");
            cx.notify();
            return;
        }
        let mut batch = ImportBatch::default();
        let picker = match source {
            ImportSource::Archive => Some(self.state.scmod_dialog().set_parent(window)),
            ImportSource::Package => Some(self.state.native_source_dialog().set_parent(window)),
            ImportSource::Drop(paths) => {
                batch = ImportBatch::classify(paths);
                None
            }
        };
        let target_picker = self
            .state
            .native_target_dialog()
            .map(|dialog| dialog.set_parent(window));
        let instance = self.state.settings.active_instance.clone();
        let root = self.state.data_dir.join("scmod");
        self.content_busy = true;
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            if let Some(picker) = picker {
                batch = ImportBatch::classify(
                    picker
                        .pick_file()
                        .await
                        .into_iter()
                        .map(|s| s.path().to_path_buf())
                        .collect(),
                );
            }
            let ImportBatch {
                archives,
                packages,
                unsupported,
            } = batch;
            for source in archives {
                let root = root.clone();
                let result = executor
                    .spawn(async move { dawn_app::import_archive(&source, &root) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(package) => {
                            this.content_cache.replace(Default::default());
                            this.state.library =
                                dawn_app::load_library(&this.state.data_dir.join("scmod"));
                            this.content_category = Category::All;
                            this.content_page = 0;
                            this.content_sort = 0;
                            this.state.restore_imported_mod(&package.id);
                            let catalog = this.state.content_catalog();
                            let selected = catalog
                                .iter()
                                .find(|i| i.archive_hash.as_deref() == Some(&package.archive_hash));
                            this.content_selected = selected.map(|i| i.id.clone());
                            this.content_page = catalog
                                .iter()
                                .position(|i| Some(&i.id) == this.content_selected.as_ref())
                                .unwrap_or(0)
                                / this.content_page_size;
                            this.state.status = tr("导入完成，请查看详情后安装。").into();
                            let name = this.state.content_text(&package.name).to_string();
                            this.state.notify_event(
                                dawn_app::NotificationCategory::Mods,
                                ToastLevel::Success,
                                "SCMOD 导入成功",
                                name,
                            );
                        }
                        Err(error) => {
                            this.state.status = error.clone();
                            this.state.notify_event(
                                dawn_app::NotificationCategory::Mods,
                                ToastLevel::Error,
                                "SCMOD 导入失败",
                                error,
                            );
                        }
                    }
                    cx.notify();
                });
            }

            let missing_target = !packages.is_empty() && target_picker.is_none();
            let target = match target_picker {
                Some(dialog) if !packages.is_empty() => dialog.pick_folder().await,
                _ => None,
            };
            let _ = this.update(cx, |this, cx| {
                this.content_busy = false;
                cx.notify();
                for path in unsupported {
                    this.state.set_toast(
                        ToastLevel::Error,
                        "仅支持 .scmod 和 .package",
                        path.display().to_string(),
                    );
                }
                if missing_target {
                    this.state.set_toast(
                        ToastLevel::Error,
                        "无法安装原生 package",
                        "请选择可用的游戏实例",
                    );
                }
                let Some(target) = target else {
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
                for source in packages {
                    match this
                        .state
                        .install_native_package_from(source, target.path().to_path_buf())
                    {
                        Ok(()) => {
                            let status = this.state.status.clone();
                            this.state.refresh();
                            this.state.status = status;
                        }
                        Err(error) => this.state.status = error,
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
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.content_busy {
            return;
        }
        self.content_busy = true;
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
        let handle = window.window_handle();
        let title = tr("是否信任这个新版 OpenSCP 运行库？");
        let warning = tr(
            "Dawn 无法验证发布者。这个文件会随游戏运行，其他地图也会使用它。请与发布者提供的指纹核对。无法确认来源时，请取消安装。确认后，Dawn 会为当前 Windows 用户记住这个版本和文件。",
        );
        let cancel = tr("取消");
        let approve = tr("信任此文件并安装");
        let keep_title = tr("保留当前游戏的运行库？");
        let keep_warning = tr(
            "Dawn 无法判断当前运行库的版本。该文件与本实例之前记录的一致。如果你确认它兼容这张地图，可以只安装地图并保留该文件。此选择仅本次有效。不确定时请选择取消。",
        );
        let keep = tr("保留现有文件并继续");
        let cancelled = tr("已取消安装");
        cx.spawn(async move |this, cx| {
            let mut review = dawn_app::RuntimeReview::default();
            let result = loop {
                let archive = hash.clone();
                let (next, mut checked, result) = cx
                    .background_executor()
                    .spawn(async move {
                        let result = snapshot.install_scmod_reviewed(&archive, &mut review);
                        (snapshot, review, result)
                    })
                    .await;
                snapshot = next;
                let (title, detail, approve) = if let Some(request) = checked.pending() {
                    (
                        title,
                        format!(
                            "{warning}\n\nMod · {}\n{}\nSimCity/d3d9.dll\nSHA-256 · {}",
                            request.mod_id, request.contract, request.sha256
                        ),
                        approve,
                    )
                } else if let Some(fingerprint) = checked.existing_file() {
                    let path = snapshot
                        .game()
                        .map(|g| PathBuf::from(&g.root).join("SimCity/d3d9.dll"))
                        .unwrap_or_default();
                    (
                        keep_title,
                        format!(
                            "{keep_warning}\n\nMod · {name}\n{}\nSHA-256 · {fingerprint}",
                            path.display()
                        ),
                        keep,
                    )
                } else {
                    break result;
                };
                let answer = cx.update_window(handle, |_, window, cx| {
                    window.prompt(
                        gpui::PromptLevel::Warning,
                        title,
                        Some(&detail),
                        &[
                            gpui::PromptButton::Cancel(cancel.into()),
                            gpui::PromptButton::Other(approve.into()),
                        ],
                        cx,
                    )
                });
                let approved = match answer {
                    Ok(rx) => rx.await.ok() == Some(1),
                    Err(_) => false,
                };
                let unchanged = this
                    .update(cx, |this, _| {
                        this.state.active_instance() == snapshot.active_instance()
                    })
                    .unwrap_or(false);
                if !approved || !unchanged {
                    let _ = this.update(cx, |this, cx| {
                        this.content_busy = false;
                        if let Some(instance) = instance.as_deref() {
                            this.state.clear_install_attempt(instance, &hash);
                        }
                        this.state.status = cancelled.to_owned();
                        cx.notify();
                    });
                    return;
                }
                checked.approve_pending();
                review = checked;
            };
            let result = result.map_err(|error| {
                let path = snapshot
                    .data_dir
                    .join("scmod")
                    .join(&hash)
                    .join("content.scmod");
                if error.contains(path.to_string_lossy().as_ref()) {
                    format!("{error}\nMod · {name}")
                } else {
                    format!("{error}\nMod · {name}\n{}", path.display())
                }
            });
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
                    Ok(event) => (
                        ToastLevel::Success,
                        match event.change {
                            dawn_sdk::ModChange::Update { .. } => "SCMOD 更新成功",
                            dawn_sdk::ModChange::Unchanged => "SCMOD 已是当前修订",
                            _ => "SCMOD 安装成功",
                        },
                        format!("{name} · {target}"),
                    ),
                    Err(error) => (
                        ToastLevel::Error,
                        "SCMOD 安装失败",
                        format!("{error}\n{target}"),
                    ),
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

#[test]
fn mixed_drop_routes_each_file_once() {
    let batch = ImportBatch::classify(
        ["a.SCMOD", "b.Package", "c.scmod", "bad.zip", "no_ext"]
            .map(PathBuf::from)
            .to_vec(),
    );
    assert_eq!(batch.archives, ["a.SCMOD", "c.scmod"].map(PathBuf::from));
    assert_eq!(batch.packages, [PathBuf::from("b.Package")]);
    assert_eq!(batch.unsupported, ["bad.zip", "no_ext"].map(PathBuf::from));
}
