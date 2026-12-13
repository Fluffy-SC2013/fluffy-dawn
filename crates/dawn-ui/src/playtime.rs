use super::*;
use dawn_sdk::ProcessState;
use std::path::PathBuf;
pub(super) fn duration_text(ms: u64) -> String {
    let seconds = ms / 1000;
    if i18n::is_english() {
        format!(
            "{}h {}m {}s",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!(
            "{} 小时 {} 分 {} 秒",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    }
}
impl DawnAppView {
    pub(super) fn start_process_polling(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let Ok((generation, targets)) = this.update(cx, |this, _| {
                    let targets: Vec<_> = this
                        .state
                        .settings
                        .instances
                        .iter()
                        .map(|instance| (instance.id.clone(), PathBuf::from(&instance.game_root)))
                        .collect();
                    (this.playtime.generation, targets)
                }) else {
                    break;
                };
                let tasks: Vec<_> = targets
                    .into_iter()
                    .map(|(id, exe)| {
                        cx.background_executor().spawn(async move {
                            let result = dawn_sdk::scan_installation_process(&exe);
                            (id, result, std::time::Instant::now())
                        })
                    })
                    .collect();
                for task in tasks {
                    let (id, result, sampled_at) = task.await;
                    if this
                        .update(cx, |this, cx| {
                            if this.playtime.generation != generation {
                                return;
                            }
                            let elapsed = this.playtime.observation_time(sampled_at);
                            let event = this.launch_status.observe(&id,
                                result.as_ref().ok().map(|s| s.state), elapsed);
                            let name = this.state.settings.instances.iter().find(|i| i.id == id)
                                .map(|i| i.name.clone()).unwrap_or_else(|| id.clone());
                            #[cfg(windows)]
                            match event {
                                dawn_app::launch_status::LaunchEvent::Running if this.state.settings.auto_tray => {
                                    if !this.tray_sessions.contains(&id) {
                                        match dawn_platform::launcher::hide_to_tray() {
                                            Ok(()) => { this.tray_sessions.insert(id.clone()); }
                                            Err(error) => this.state.set_toast(ToastLevel::Warning, "Tray unavailable", error),
                                        }
                                    }
                                }
                                dawn_app::launch_status::LaunchEvent::Exited => {
                                    if this.tray_sessions.remove(&id) && this.tray_sessions.is_empty() {
                                        dawn_platform::launcher::restore();
                                    }
                                }
                                _ => {}
                            }
                            match event {
                                dawn_app::launch_status::LaunchEvent::Exited => {
                                    this.state.notify_event_for_instance(
                                        dawn_app::NotificationCategory::Game, ToastLevel::Success,
                                        "游戏已成功退出", format!("{name} · 游戏进程已退出"), Some(name));
                                }
                                dawn_app::launch_status::LaunchEvent::Delayed |
                                dawn_app::launch_status::LaunchEvent::TimedOut |
                                dawn_app::launch_status::LaunchEvent::DetectionFailed => {
                                    use dawn_app::launch_status::LaunchEvent;
                                    let (title, detail) = match event {
                                        LaunchEvent::DetectionFailed => ("无法确认游戏是否打开", "请先检查游戏是否已在运行，再点首页的「重新扫描」。"),
                                        LaunchEvent::TimedOut => ("等了 3 分钟，仍未找到游戏", "请从原来的快捷方式启动一次。如果也打不开，请先修复游戏。"),
                                        _ if result.as_ref().ok().is_none_or(|s| s.state == ProcessState::Unknown) =>
                                            ("暂时无法检查游戏状态", "请查看任务栏是否已有游戏窗口。Dawn 会继续检查，请勿重复启动。"),
                                        _ => ("还没看到游戏打开", "请检查任务栏里的授权或登录提示。如果游戏一闪就关，请用原来的快捷方式试一次。"),
                                    };
                                    this.state.notify_event_for_instance(
                                        dawn_app::NotificationCategory::Game, ToastLevel::Warning,
                                        title, format!("{}\n{name}", tr(detail)), Some(name));
                                }
                                _ => {}
                            }
                            this.playtime.observe(&id, result.as_ref().ok(), elapsed);
                            cx.notify();
                        })
                        .is_err()
                    {
                        return;
                    }
                }
                cx.background_executor().timer(millis(2_000)).await;
            }
        })
        .detach();
    }
    pub(super) fn launch_tracked_game_authorized(
        &mut self,
        box_id: Option<u64>,
        authorized: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.state.settings.active_instance.clone() else {
            self.state
                .set_toast(ToastLevel::Warning, "启动游戏失败", "请先添加游戏");
            cx.notify();
            return;
        };
        if self.launching.contains(&id)
            || self.launch_status.waiting(&id)
            || self.playtime.owned(&id)
            || self.playtime.states.get(&id) == Some(&ProcessState::Running)
        {
            self.state.set_toast(
                ToastLevel::Info,
                "游戏已在运行",
                "请在任务栏中切换到游戏窗口。",
            );
            cx.notify();
            return;
        }
        self.launching.insert(id.clone());
        let launch_window = window.window_handle();
        let requested_root = self.state.game().map(|g| g.root.clone());
        let snapshot = self.state.clone();
        let instance_name = self.state.active_instance().map(|i| i.name.clone());
        let launched_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let task = cx
            .background_executor()
            .spawn(async move { snapshot.execute_launch_authorized(box_id, authorized) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            if !authorized && result.as_ref().err().map(String::as_str) == Some(dawn_sdk::ELEVATION_REQUIRED) {
                let _ = cx.update_window(launch_window, |_, window, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.launching.remove(&id);
                        if this.state.settings.active_instance.as_ref() == Some(&id)
                            && this.state.game().map(|g| &g.root) == requested_root.as_ref()
                        {
                            this.request_launch_permission(box_id, window, cx);
                        }
                        cx.notify();
                    });
                });
                return;
            }
            let _ = this.update(cx, |this, cx| {
                this.launching.remove(&id);
                if let Ok(started) = &result {
                    this.launch_status.requested(
                        id.clone(),
                        this.playtime.observation_time(std::time::Instant::now()),
                    );
                    this.playtime.launched(
                        id,
                        started.executable.clone(),
                        started.pid,
                        launched_ms,
                    );
                }
                let _ = this
                    .state
                    .record_launch_result_for_instance(result, instance_name);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn game_launch_button(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let id = self.state.settings.active_instance.as_deref().unwrap_or("");
        if self.launching.contains(id) || self.launch_status.waiting(id) {
            return disabled_secondary_button(&self.state.theme, tr("正在启动…"))
                .into_any_element();
        }
        let state = self.playtime.states.get(id);
        if state == Some(&ProcessState::Running) {
            return secondary_button(&self.state.theme, tr("游戏中"))
                .id("game-running")
                .role(gpui::Role::Status)
                .flex_row_reverse()
                .gap(px(8.))
                .child(pause_icon(self.state.theme.tokens.text))
                .into_any_element();
        }
        play_button(&self.state.theme, true)
            .id("launch-game")
            .press_feedback()
            .role(gpui::Role::Button)
            .focusable()
            .tab_stop(true)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    this.launch_tracked_game(None, window, cx);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(|this, _, window, cx| {
                this.launch_tracked_game(None, window, cx);
                cx.notify();
            }))
            .into_any_element()
    }
    pub(super) fn playtime_description(&self) -> String {
        let id = self.state.settings.active_instance.as_deref().unwrap_or("");
        let mut value = format!(
            "{} · {}",
            tr("启动器累计游玩"),
            duration_text(self.playtime.total_ms(id))
        );
        if self.playtime.states.get(id) == Some(&ProcessState::Running) {
            value.push_str(&format!(
                " · {} {}",
                tr("本次已确认"),
                duration_text(self.playtime.session_ms(id))
            ));
        }
        if self.playtime.states.get(id) == Some(&ProcessState::Unknown) {
            value.push_str(tr(" · 检测暂不可用，计时暂缓"));
        }
        if self.playtime.error.is_some() {
            value.push_str(tr(" · 时长记录保存失败"));
        }
        value
    }
}
fn pause_icon(color: u32) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut path = gpui::PathBuilder::stroke(px(2.));
            for x in [5., 12.] {
                path.move_to(bounds.origin + gpui::point(px(x), px(3.)));
                path.line_to(bounds.origin + gpui::point(px(x), px(15.)));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
        },
    )
    .size(px(18.))
    .flex_none()
}

#[cfg(test)]
mod localization_tests {
    use super::*;
    #[test]
    fn durations_follow_current_locale() {
        i18n::set_locale("en-US");
        assert_eq!(duration_text(3_661_000), "1h 1m 1s");
        i18n::set_locale("zh-CN");
        assert_eq!(duration_text(3_661_000), "1 小时 1 分 1 秒");
    }
}
