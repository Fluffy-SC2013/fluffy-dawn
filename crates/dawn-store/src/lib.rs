//! Local settings persistence. SQLite inventory will be added after the SDK
//! integration; today the launcher only needs user preferences.

use dawn_theme::{AccentPreset, Look, Palette};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub schema: u32,
    #[serde(default = "legacy_onboarding_complete")]
    pub onboarding_complete: bool,
    pub look: Look,
    pub accent: AccentPreset,
    pub game_root: Option<String>,
    pub save_root: Option<String>,
    pub locale: String,
    pub palette: Palette,
    pub palette_accents: std::collections::BTreeMap<String, AccentPreset>,
    pub glow: bool,
    pub motion: bool,
    pub gradients: bool,
}

// A successfully parsed older configuration belongs to an existing user.
fn legacy_onboarding_complete() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: 2,
            onboarding_complete: false,
            palette: Palette::Brand,
            palette_accents: Default::default(),
            glow: true,
            motion: true,
            gradients: true,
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
        let mut settings: Settings = fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        if settings.schema < 2 {
            settings.schema = 2;
            if settings.palette == Palette::Sunrise && settings.accent == AccentPreset::Amber {
                settings.palette = Palette::Brand;
                settings.accent = AccentPreset::OpenScpBlue;
            }
        }
        settings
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_settings_gain_visual_defaults_without_losing_preferences() {
        let settings: Settings =
            serde_json::from_str(r#"{"locale":"en-US","accent":"violet"}"#).unwrap();
        assert_eq!(settings.locale, "en-US");
        assert!(settings.onboarding_complete);
        assert_eq!(settings.accent, AccentPreset::Violet);
        assert!(settings.motion && settings.gradients && settings.glow);
        assert_eq!(settings.palette, Palette::Brand);
    }
    #[test]
    fn new_and_incomplete_settings_require_onboarding() {
        assert!(!Settings::default().onboarding_complete);
        let pending: Settings =
            serde_json::from_str(r#"{"onboarding_complete":false,"locale":"en-US"}"#).unwrap();
        assert!(!pending.onboarding_complete);
        assert!(
            !serde_json::from_str::<Settings>(&serde_json::to_string(&pending).unwrap())
                .unwrap()
                .onboarding_complete
        );
    }

    #[test]
    fn onboarding_choices_survive_restart_and_remain_editable() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp")
            .join(format!(
                "dawn-onboarding-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        let store = SettingsStore::new(root.join("settings.json"));
        assert!(!store.load().onboarding_complete);
        let mut settings = store.load();
        settings.locale = "en-US".into();
        settings.accent = AccentPreset::Violet;
        settings.onboarding_complete = true;
        store.save(&settings).unwrap();
        let mut restarted = store.load();
        assert!(restarted.onboarding_complete);
        assert_eq!(restarted.locale, "en-US");
        assert_eq!(restarted.accent, AccentPreset::Violet);
        restarted.locale = "zh-CN".into();
        restarted.accent = AccentPreset::Green;
        store.save(&restarted).unwrap();
        assert!(store.load().onboarding_complete);
        assert_eq!(store.load().locale, "zh-CN");
        assert_eq!(store.load().accent, AccentPreset::Green);
        fs::remove_file(store.path()).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn appearance_preferences_round_trip() {
        let mut settings = Settings {
            palette: Palette::Ocean,
            motion: false,
            gradients: false,
            glow: false,
            ..Settings::default()
        };
        settings
            .palette_accents
            .insert("Deep Ocean".into(), AccentPreset::Pink);
        let read: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert_eq!(read.palette, Palette::Ocean);
        assert!(!read.motion && !read.gradients && !read.glow);
        assert_eq!(read.palette_accents["Deep Ocean"], AccentPreset::Pink);
    }
}
