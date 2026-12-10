//! Local settings persistence. SQLite inventory will be added after the SDK
//! integration; today the launcher only needs user preferences.

use dawn_theme::{AccentPreset, Look, Palette};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameInstance {
    pub id: String,
    pub name: String,
    pub game_root: String,
    pub save_root: String,
    #[serde(default)]
    pub save_identity: Option<String>,
    #[serde(default)]
    pub version_label: String,
    #[serde(default)]
    pub icon: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_icon: Option<String>,
}

impl GameInstance {
    /// User-supplied edition remarks select the SDK's local browsing convention,
    /// not an inferred account or proof of game authorization.
    pub fn effective_save_identity(&self) -> Option<&str> {
        if let Some(binding) = self.save_identity.as_deref() {
            return Some(binding);
        }
        match self.version_label.trim() {
            "正版" | "正版游戏" | "retail" | "Retail" => Some("other"),
            "离线版游戏" | "离线版" | "1911" | "Razor1911" => Some("1911"),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub schema: u32,
    pub dismissed_mods: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    #[serde(default = "legacy_onboarding_complete")]
    pub onboarding_complete: bool,
    pub look: Look,
    pub accent: AccentPreset,
    pub game_root: Option<String>,
    pub save_root: Option<String>,
    pub instances: Vec<GameInstance>,
    pub active_instance: Option<String>,
    pub locale: String,
    pub palette: Palette,
    pub palette_accents: std::collections::BTreeMap<String, AccentPreset>,
    pub glow: bool,
    pub motion: bool,
    pub auto_tray: bool,
    pub gradients: bool,
}

// A successfully parsed older configuration belongs to an existing user.
fn legacy_onboarding_complete() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: 3,
            dismissed_mods: Default::default(),
            onboarding_complete: false,
            palette: Palette::Brand,
            palette_accents: Default::default(),
            glow: true,
            motion: true,
            auto_tray: false,
            gradients: true,
            look: Look::Dark,
            accent: AccentPreset::OpenScpBlue,
            game_root: None,
            save_root: None,
            instances: Vec::new(),
            active_instance: None,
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
        let value: Option<serde_json::Value> = fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let legacy_paths = value.as_ref().is_some_and(|v| v.get("instances").is_none());
        let mut settings: Settings = value
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        if settings.schema < 2 {
            settings.schema = 2;
            if settings.palette == Palette::Sunrise && settings.accent == AccentPreset::Amber {
                settings.palette = Palette::Brand;
                settings.accent = AccentPreset::OpenScpBlue;
            }
        }
        if settings.schema < 3 || legacy_paths {
            if settings.instances.is_empty()
                && let Some(root) = settings.game_root.clone().filter(|p| !p.trim().is_empty())
            {
                settings.instances.push(GameInstance {
                    id: "migrated-default".into(),
                    name: "SimCity".into(),
                    game_root: root,
                    save_root: settings.save_root.clone().unwrap_or_default(),
                    version_label: String::new(),
                    icon: 0,
                    custom_icon: None,
                    save_identity: None,
                });
                settings.active_instance = Some("migrated-default".into());
            }
            settings.schema = 3;
        }
        settings.sync_instance_paths();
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

impl Settings {
    pub fn current_instance(&self) -> Option<&GameInstance> {
        self.active_instance
            .as_ref()
            .and_then(|id| self.instances.iter().find(|i| &i.id == id))
    }
    /// Legacy path fields are mirrors only; the selected instance is authoritative.
    pub fn sync_instance_paths(&mut self) {
        let instance = self.current_instance().cloned();
        self.game_root = instance.as_ref().map(|i| i.game_root.clone());
        self.save_root = instance
            .as_ref()
            .map(|i| i.save_root.clone())
            .filter(|p| !p.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migrates_legacy_paths_and_retains_instance_selection_after_restart() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/instance-migration-20261203")
            .join(format!(
                "{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        fs::create_dir_all(&root).unwrap();
        let store = SettingsStore::new(root.join("settings.json"));
        fs::write(store.path(),r#"{"schema":2,"game_root":"D:/Games/Offline","save_root":"D:/Saves/A","locale":"en-US"}"#).unwrap();
        let mut settings = store.load();
        assert_eq!(settings.instances.len(), 1);
        assert_eq!(settings.schema, 3);
        assert_eq!(
            settings.current_instance().unwrap().game_root,
            "D:/Games/Offline"
        );
        settings.instances.push(GameInstance {
            id: "second".into(),
            name: "Test version".into(),
            game_root: "D:/Games/Test".into(),
            save_root: "D:/Saves/B".into(),
            version_label: "Testing".into(),
            icon: 3,
            custom_icon: Some(format!("{}.png", "a".repeat(64))),
            save_identity: None,
        });
        settings.active_instance = Some("second".into());
        settings.sync_instance_paths();
        store.save(&settings).unwrap();
        let read = store.load();
        assert_eq!(read.instances.len(), 2);
        assert_eq!(read.current_instance().unwrap().name, "Test version");
        assert_eq!(read.current_instance().unwrap().icon, 3);
        assert_eq!(
            read.current_instance().unwrap().custom_icon,
            settings.current_instance().unwrap().custom_icon
        );
        assert_eq!(read.game_root.as_deref(), Some("D:/Games/Test"));
        assert_eq!(read.save_root.as_deref(), Some("D:/Saves/B"));
        settings.active_instance = Some("missing".into());
        settings.sync_instance_paths();
        assert!(settings.game_root.is_none());
    }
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

#[cfg(test)]
mod save_identity_policy_tests {
    use super::*;
    #[test]
    fn known_remarks_select_browsing_policy_but_binding_has_priority() {
        let mut instance = GameInstance {
            id: "test".into(),
            name: "arbitrary".into(),
            game_root: "D:/game".into(),
            save_root: "D:/Games".into(),
            save_identity: None,
            version_label: "正版".into(),
            icon: 0,
            custom_icon: None,
        };
        assert_eq!(instance.effective_save_identity(), Some("other"));
        instance.version_label = "离线版游戏".into();
        assert_eq!(instance.effective_save_identity(), Some("1911"));
        instance.save_identity = Some("0000000000000001".into());
        assert_eq!(instance.effective_save_identity(), Some("0000000000000001"));
        instance.save_identity = None;
        instance.version_label = "自定义未知版本".into();
        instance.name = "正版游戏".into();
        assert_eq!(instance.effective_save_identity(), None);
    }
}

#[cfg(test)]
mod auto_tray_tests {
    use super::*;
    #[test]
    fn old_settings_default_off_and_enabled_setting_round_trips() {
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert!(!old.auto_tray);
        let enabled = Settings {
            auto_tray: true,
            ..old
        };
        let restored: Settings =
            serde_json::from_str(&serde_json::to_string(&enabled).unwrap()).unwrap();
        assert!(restored.auto_tray);
    }
}
