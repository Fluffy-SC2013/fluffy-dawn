//! Local settings persistence. SQLite inventory will be added after the SDK
//! integration; today the launcher only needs user preferences.

use dawn_theme::{AccentPreset, Look};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub schema: u32,
    pub look: Look,
    pub accent: AccentPreset,
    pub game_root: Option<String>,
    pub save_root: Option<String>,
    pub locale: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: 1,
            look: Look::Dark,
            accent: AccentPreset::OpenScpBlue,
            game_root: None,
            save_root: None,
            locale: "zh-CN".to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Settings {
        fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, settings: &Settings) -> Result<(), String> {
        let parent = self
            .path
            .parent()
            .ok_or_else(|| "设置路径没有父目录".to_string())?;
        fs::create_dir_all(parent).map_err(|error| format!("创建配置目录失败：{error}"))?;
        let text = serde_json::to_string_pretty(settings)
            .map_err(|error| format!("序列化设置失败：{error}"))?;
        let temp = self.path.with_extension("json.tmp");
        fs::write(&temp, text).map_err(|error| format!("写入设置失败：{error}"))?;
        if self.path.exists() {
            fs::remove_file(&self.path).map_err(|error| format!("替换设置失败：{error}"))?;
        }
        fs::rename(&temp, &self.path).map_err(|error| format!("提交设置失败：{error}"))
    }
}
