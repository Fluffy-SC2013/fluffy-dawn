//! Windows-facing discovery and file scanning. Read-only by design.

pub mod format;
mod game;
mod packages;
mod paths;
mod saves;

use dawn_domain::ScanSnapshot;
use std::path::PathBuf;

pub use paths::{app_data_dir, default_save_root, is_portable, legacy_app_data_dir, open_path};

pub fn game_running() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        let Ok(output) = Command::new("tasklist")
            .creation_flags(0x08000000) // CREATE_NO_WINDOW for process discovery.
            .args(["/FO", "CSV", "/NH"])
            .output()
        else {
            return false;
        };
        let text = String::from_utf8_lossy(&output.stdout).to_ascii_lowercase();
        text.lines()
            .any(|line| line.trim_start_matches('"').starts_with("simcity"))
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn scan(game_root: Option<&str>, save_root: Option<&str>) -> ScanSnapshot {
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
        saves::scan(&save_path)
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
