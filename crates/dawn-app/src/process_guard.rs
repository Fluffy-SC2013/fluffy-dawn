use super::*;

impl DawnState {
    pub(super) fn ensure_selected_game_stopped(&self) -> Result<(), String> {
        let game = self.game().ok_or("请选择可用的游戏实例")?;
        platform::ensure_game_stopped(Path::new(&game.root))
    }
}
