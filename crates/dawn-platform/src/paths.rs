use std::path::{Path, PathBuf};

pub fn is_portable() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            exe.parent()
                .map(|parent| parent.join("portable.flag").is_file())
        })
        .unwrap_or(false)
}

pub fn app_data_dir() -> PathBuf {
    if is_portable()
        && let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        return parent.join("data");
    }
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("FluffyDawn")
}

pub fn default_save_root() -> Option<PathBuf> {
    dirs::document_dir().map(|docs| docs.join("SimCity").join("Games"))
}

pub fn open_path(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("路径不存在：{}", path.display()));
    }
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("无法打开资源管理器：{error}"))
    }
    #[cfg(not(windows))]
    {
        Err("当前版本仅支持 Windows".to_string())
    }
}
