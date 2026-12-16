//! Windows-facing discovery and file scanning. Read-only by design.

pub mod format;
mod game;
pub use game::{installation_build, installation_executable, installation_products};
mod packages;
mod paths;
mod saves;

use dawn_domain::ScanSnapshot;
use std::path::PathBuf;

pub use paths::{app_data_dir, default_save_root, is_portable, legacy_app_data_dir, open_path};

pub fn ensure_game_stopped(game: &dawn_domain::GameInstallation) -> Result<(), String> {
    let selected = game.exe.as_ref().map(PathBuf::from);
    dawn_sdk::ensure_selected_stopped(std::path::Path::new(&game.root), selected.as_slice())
}

pub fn scan(game_root: Option<&str>, save_root: Option<&str>) -> ScanSnapshot {
    scan_with_identity(game_root, save_root, None)
}
pub fn scan_with_identity(
    game_root: Option<&str>,
    save_root: Option<&str>,
    identity: Option<&str>,
) -> ScanSnapshot {
    let game = game::detect(game_root);
    let (packages, openscp_records) = match &game {
        Some(installation) => packages::scan(PathBuf::from(&installation.data_dir).as_path()),
        None => (Vec::new(), 0),
    };

    let save_path = save_root
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .or_else(default_save_root)
        .unwrap_or_else(|| PathBuf::from(""));

    let (saves, errors) = if save_path.as_os_str().is_empty() {
        (Vec::new(), vec!["未找到文档目录，无法定位存档".to_string()])
    } else {
        match game
            .as_ref()
            .and_then(|g| g.exe.as_ref().map(|exe| (g, exe)))
        {
            Some((g, exe)) => match dawn_sdk::resolve_save_context(
                std::path::Path::new(exe),
                std::path::Path::new(&g.data_dir),
                &save_path,
                identity,
            ) {
                Ok(context) => saves::scan_context(&context),
                Err(error) => (vec![], vec![error]),
            },
            None => (vec![], vec!["存档分组未确定：请先在左侧选择游戏。".into()]),
        }
    };

    ScanSnapshot {
        game,
        packages,
        saves,
        errors,
        openscp_records,
        save_root: save_path.to_string_lossy().into_owned(),
        scanned_at_ms: format::now_ms(),
    }
}

#[cfg(windows)]
pub mod launcher;
