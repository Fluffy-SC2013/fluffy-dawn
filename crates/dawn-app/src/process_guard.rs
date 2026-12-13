use super::*;

impl DawnState {
    pub(super) fn ensure_selected_game_stopped(&self) -> Result<(), String> {
        let game = self.game().ok_or("请先在左侧选择游戏")?;
        platform::ensure_game_stopped(Path::new(&game.root))
    }
}
