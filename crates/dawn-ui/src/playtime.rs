use super::*;
use dawn_sdk::ProcessState;
use std::{collections::BTreeMap, path::PathBuf};
fn text(zh: &'static str, en: &'static str) -> &'static str {
    if i18n::is_english() { en } else { zh }
}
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
                    let mut targets: BTreeMap<String, (PathBuf, Option<PathBuf>)> = this
                        .playtime
                        .targets()
                        .into_iter()
                        .map(|(id, exe)| (id, (exe, None)))
                        .collect();
                    if let (Some(id), Some(game)) =
                        (&this.state.settings.active_instance, this.state.game())
                    {
                        if let Some(exe) = &game.exe {
                            targets.entry(id.clone()).or_insert((
                                PathBuf::from(exe),
                                Some(PathBuf::from(&game.data_dir)),
                            ));
                        }
                    }
                    (this.playtime.generation, targets)
                }) else {
                    break;
                };
                let tasks: Vec<_> = targets
                    .into_iter()
                    .map(|(id, (exe, data))| {
                        cx.background_executor().spawn(async move {
                            let result = (|| {
                                let exe = match data {
                                    Some(data) => {
                                        dawn_sdk::effective_executable(&data, Some(&exe))?
                                    }
                                    None => exe,
                                };
                                dawn_sdk::scan_game_process(&exe)
                            })();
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
                            this.playtime.observe(&id, result.as_ref().ok(), elapsed);
                            cx.notify();
                        })
                        .is_err()
                    {
                        return;
                    }
                }
                cx.background_executor().timer(millis(10_000)).await;
            }
        })
        .detach();
    }
    pub(super) fn launch_tracked_game(&mut self, box_id: Option<u64>) -> Result<u32, String> {
        let id = self
            .state
            .settings
            .active_instance
            .clone()
            .ok_or_else(|| tr("请选择可用的游戏实例").to_string())?;
        if self.playtime.owned(&id) || self.playtime.states.get(&id) == Some(&ProcessState::Running)
        {
            return Err(text("该实例的游戏已在运行", "This instance is already running").into());
        }
        let game = self.state.game().ok_or("Game instance missing")?;
        let executable = dawn_sdk::effective_executable(
            std::path::Path::new(&game.data_dir),
            game.exe.as_deref().map(std::path::Path::new),
        )?;
        let launched_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let pid = self.state.launch(box_id)?;
        self.playtime.launched(id, executable, pid, launched_ms);
        Ok(pid)
    }
    pub(super) fn game_launch_button(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let id = self.state.settings.active_instance.as_deref().unwrap_or("");
        let state = self.playtime.states.get(id);
        if state == Some(&ProcessState::Running) {
            return secondary_button(&self.state.theme, text("游戏中", "In game"))
                .id("game-running")
                .role(gpui::Role::Status)
                .flex_row_reverse()
                .gap(px(8.))
                .child(pause_icon(self.state.theme.tokens.text))
                .into_any_element();
        }
        if self.playtime.owned(id) {
            return disabled_secondary_button(
                &self.state.theme,
                text("检测暂不可用", "Status unavailable"),
            )
            .into_any_element();
        }
        if self.state.game().and_then(|g| g.exe.as_ref()).is_none() {
            return play_button(&self.state.theme, false).into_any_element();
        }
        play_button(&self.state.theme, true)
            .id("launch-game")
            .role(gpui::Role::Button)
            .focusable()
            .tab_stop(true)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    if let Err(error) = this.launch_tracked_game(None) {
                        this.state.status = error;
                    }
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(|this, _, _, cx| {
                if let Err(error) = this.launch_tracked_game(None) {
                    this.state.status = error;
                }
                cx.notify();
            }))
            .into_any_element()
    }
    pub(super) fn playtime_description(&self) -> String {
        let id = self.state.settings.active_instance.as_deref().unwrap_or("");
        let mut value = format!(
            "{} · {}",
            text("启动器累计游玩", "Launcher play time"),
            duration_text(self.playtime.total_ms(id))
        );
        if self.playtime.owned(id) {
            value.push_str(&format!(
                " · {} {}",
                text("本次已确认", "This session confirmed"),
                duration_text(self.playtime.session_ms(id))
            ));
        }
        if self.playtime.states.get(id) == Some(&ProcessState::Unknown) {
            value.push_str(text(
                " · 检测暂不可用，计时暂缓",
                " · Status unavailable; timing suspended",
            ));
        }
        if self.playtime.error.is_some() {
            value.push_str(text(" · 时长记录保存失败", " · Could not save play time"));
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
