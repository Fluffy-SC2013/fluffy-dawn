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
                        "请先在左侧选择游戏",
                    );
                }
                let Some(target) = target else {
                    return;
                };
                if this.state.settings.active_instance != instance {
                    this.state.set_toast(
                        ToastLevel::Error,
                        "安装目标已改变",
                        "请重新选择当前游戏中的模组再安装。",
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
        let keep_title = tr("地图和现有插件需要同一个文件");
        let keep_warning = format!(
            "{}\n\n{}\n\n{}",
            tr("游戏文件夹里已有 d3d9.dll，可能来自画面插件。这张地图也需要这个文件。"),
            tr(
                "选择「备份并切换」会使用地图的文件，原插件可能暂时失效。卸载最后一个需要该文件的模组后，Dawn 会恢复原文件。"
            ),
            tr("选择「保留原文件」会继续安装，但地图可能无法正常运行。"),
        );
        let keep = tr("保留原文件");
        let replace = tr("备份并切换");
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
                } else if checked.existing_file().is_some() {
                    let path = snapshot
                        .game()
                        .map(|g| PathBuf::from(&g.root).join("SimCity/d3d9.dll"))
                        .unwrap_or_default();
                    (
                        keep_title,
                        format!("{keep_warning}\n\n{name}\n{}", path.display()),
                        keep,
                    )
                } else {
                    break result;
                };
                let conflict = checked.existing_file().is_some();
                let answer = cx.update_window(handle, |_, window, cx| {
                    let mut choices = vec![
                        gpui::PromptButton::Cancel(cancel.into()),
                        gpui::PromptButton::Other(approve.into()),
                    ];
                    if conflict {
                        choices.push(gpui::PromptButton::Other(replace.into()));
                    }
                    window.prompt(
                        gpui::PromptLevel::Warning,
                        title,
                        Some(&detail),
                        &choices,
                        cx,
                    )
                });
                let choice = match answer {
                    Ok(rx) => rx.await.ok(),
                    Err(_) => None,
                };
                let switch = conflict && choice == Some(2);
                let approved = switch || choice == Some(1);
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
                if switch {
                    checked.approve_replacement();
                } else {
                    checked.approve_pending();
                }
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
    pub(super) fn history_link(
        &self,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        history_label(&self.state.theme)
            .id(id)
            .role(gpui::Role::Button)
            .focusable()
            .tab_stop(true)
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
        self.expanded_notice = None;
        self.notification_category = None;
        self.notification_result = None;
        self.scrollers.borrow_mut().remove("notification-history");
        self.state.notifications.popups.clear();
        self.state.dismiss_toast();
        self.state.mark_notifications_read();
        window.focus(&self.modal_focus, cx);
        cx.notify();
    }
    fn toggle_notice(&mut self, id: i64, cx: &mut Context<Self>) {
        self.expanded_notice = (self.expanded_notice != Some(id)).then_some(id);
        cx.notify();
    }
    pub(super) fn notification_panel(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;

        let status = |level| match level {
            ToastLevel::Success => (tr("成功"), t.success),
            ToastLevel::Error => (tr("失败"), t.danger),
            ToastLevel::Warning => (tr("警告"), t.warning),
            ToastLevel::Info => (tr("提示"), t.info),
        };
        let dot = |color| div().flex_none().size(px(7.)).rounded_full().bg(rgb(color));
        let mut categories = div()
            .flex_wrap()
            .flex_none()
            .flex()
            .gap(px(8.))
            .border_b_1()
            .border_color(rgb(t.border));
        for (index, (category, label)) in [
            (None, tr("全部")),
            (Some(NotificationCategory::Mods), tr("模组")),
            (Some(NotificationCategory::Game), tr("游戏")),
            (Some(NotificationCategory::System), tr("系统")),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = self.notification_category == category;
            categories = categories.child(
                div()
                    .id(("notification-category", index))
                    .role(gpui::Role::Button)
                    .aria_selected(selected)
                    .aria_label(label)
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .press_feedback()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(36.))
                    .px(px(14.))
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(if selected {
                        t.accent_foreground
                    } else {
                        t.text_muted
                    }))
                    .border_b_2()
                    .border_color(rgb(if selected {
                        t.accent_foreground
                    } else {
                        t.surface
                    }))
                    .hover(move |s| s.bg(rgb(t.surface_hover)).text_color(rgb(t.text)))
                    .focus(move |s| s.bg(rgb(t.surface_hover)).border_color(rgb(t.ring)))
                    .child(single_line(label.to_owned()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.notification_category = category;
                        this.expanded_notice = None;
                        this.scrollers.borrow_mut().remove("notification-history");
                        cx.notify();
                    })),
            );
        }
        let mut results = div()
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.text_muted))
                    .mr(px(6.))
                    .child(tr("状态")),
            );
        for (index, level) in [
            None,
            Some(ToastLevel::Success),
            Some(ToastLevel::Error),
            Some(ToastLevel::Warning),
            Some(ToastLevel::Info),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = self.notification_result == level;
            let label = level.map_or(tr("全部"), |v| status(v).0);
            results = results.child(
                div()
                    .id(("notification-result", index))
                    .role(gpui::Role::Button)
                    .aria_selected(selected)
                    .aria_label(format!("{} · {}", tr("状态"), label))
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .press_feedback()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(30.))
                    .px(px(10.))
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(t.surface))
                    .bg(rgb(t.surface))
                    .text_size(px(13.))
                    .text_color(rgb(t.text_muted))
                    .when(selected, |s| {
                        s.bg(rgb(t.accent_weak))
                            .text_color(rgb(t.accent_foreground))
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .hover(move |s| s.bg(rgb(t.surface_hover)).text_color(rgb(t.text)))
                    .focus(move |s| s.border_color(rgb(t.ring)))
                    .when_some(level, |s, v| s.child(dot(status(v).1)))
                    .child(single_line(label.to_owned()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.notification_result = level;
                        this.expanded_notice = None;
                        this.scrollers.borrow_mut().remove("notification-history");
                        cx.notify();
                    })),
            );
        }
        let mut messages = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .pr(px(6.));
        let mut last_date = String::new();
        for item in &self.state.notifications.items {
            if self
                .notification_category
                .is_some_and(|c| c != item.category)
                || self.notification_result.is_some_and(|r| r != item.level)
            {
                continue;
            }
            let stamp = format_ms(Some(item.time_ms));
            let (date, time) = stamp.split_once(' ').unwrap_or((tr("未知"), ""));
            if last_date != date {
                messages = messages.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .when(!last_date.is_empty(), |s| s.mt(px(10.)))
                        .py(px(4.))
                        .text_size(px(12.))
                        .text_color(rgb(t.text_muted))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(date.to_owned())
                        .child(div().flex_1().h(px(1.)).bg(rgb(t.border))),
                );
                last_date = date.to_owned();
            }
            let (_, color) = status(item.level);
            let id = item.id;
            let expanded = self.expanded_notice == Some(id);
            let brief = notice::summarize(item.level, &item.title, &item.detail);
            let interactive = brief.has_details;
            let row = notice_card(&self.state.theme, item, brief, time, color, expanded)
                .id(gpui::SharedString::from(format!("notice-{id}")))
                .when(interactive, |row| {
                    row.role(gpui::Role::Button)
                        .aria_expanded(expanded)
                        .focusable()
                        .tab_stop(true)
                        .cursor_pointer()
                        .hover(move |style| style.border_color(rgb(t.primary)))
                        .focus(move |style| style.border_color(rgb(t.ring)))
                        .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                this.toggle_notice(id, cx);
                                cx.stop_propagation();
                            }
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_notice(id, cx)))
                });
            messages = messages.child(row);
        }
        if last_date.is_empty() {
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
                        secondary_button(&self.state.theme, tr("关闭"))
                            .h(px(32.))
                            .id("notifications-close")
                            .role(gpui::Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .focus(move |s| s.border_color(rgb(t.ring)))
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
                    .when(!self.state.notifications.items.is_empty(), |s| {
                        s.child(
                            secondary_button(&self.state.theme, tr("清空历史"))
                                .h(px(32.))
                                .id("notifications-clear")
                                .role(gpui::Role::Button)
                                .focusable()
                                .tab_stop(true)
                                .focus(move |s| s.border_color(rgb(t.ring)))
                                .press_feedback()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.expanded_notice = None;
                                    this.state.clear_notifications();
                                    cx.notify();
                                })),
                        )
                    }),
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

pub(super) fn history_label(theme: &Theme) -> Div {
    let t = theme.tokens;
    div()
        .self_start()
        .py(px(3.))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .text_color(rgb(t.accent_foreground))
        .hover(move |s| s.text_color(rgb(t.text)))
        .focus(move |s| s.text_color(rgb(t.text)))
        .child(tr("查看通知"))
}

pub(super) fn notice_card(
    theme: &Theme,
    item: &dawn_app::SystemNotification,
    brief: notice::Notice,
    time: &str,
    color: u32,
    expanded: bool,
) -> Div {
    let t = theme.tokens;
    let heading = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(div().flex_none().rounded_full().size(px(7.)).bg(rgb(color)))
        .child(
            div()
                .flex_1()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .wrapped_text(brief.title),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(rgb(t.text_subtle))
                .child(time.to_owned()),
        )
        .when(brief.has_details, |row| {
            row.child(saves::disclosure_chevron(expanded, t.text_muted))
        });
    div()
        .w_full()
        .min_w_0()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(6.))
        .px(px(16.))
        .py(px(13.))
        .rounded_lg()
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.surface_elevated))
        .child(heading)
        .child(
            div()
                .pl(px(17.))
                .text_size(px(13.))
                .line_height(relative(1.5))
                .text_color(rgb(t.text_muted))
                .wrapped_text(brief.description),
        )
        .when(expanded && brief.has_details, |card| {
            card.child(
                div()
                    .mt(px(6.))
                    .rounded_md()
                    .bg(rgb(t.bg))
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr("详细信息")),
                    )
                    .child(
                        div()
                            .font_family(tk::FONT_MONO)
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .line_height(relative(1.55))
                            .wrapped_text(&item.detail),
                    ),
            )
        })
}
