//! Application state and the read-only management workflows available before
//! the OpenSCP SDK lands.

use dawn_domain::{
    DiagnosticItem, DiagnosticLevel, GameInstallation, PlaysetSummary, SaveRegion, ScanSnapshot,
};
use dawn_platform as platform;
pub use dawn_platform::format::{format_bytes, format_ms};
use dawn_sdk::Sdk;
use dawn_store::{Settings, SettingsStore};
use dawn_theme::{AccentPreset, Look, Theme};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Mods,
    Saves,
    Playsets,
    Diagnostics,
    Settings,
}

impl Page {
    pub const ALL: [Page; 6] = [
        Page::Home,
        Page::Mods,
        Page::Saves,
        Page::Playsets,
        Page::Diagnostics,
        Page::Settings,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Page::Home => "首页",
            Page::Mods => "模组",
            Page::Saves => "存档",
            Page::Playsets => "播放集",
            Page::Diagnostics => "诊断",
            Page::Settings => "设置",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Home => "模组、存档与播放集概览",
            Page::Mods => "扫描游戏目录中的 package；SCMOD 管理等待 SDK",
            Page::Saves => "区域存档扫描、体检与目录定位",
            Page::Playsets => "内容库与启用配方；SDK 接入后开放切换",
            Page::Diagnostics => "只读环境检查与缺失能力说明",
            Page::Settings => "外观、路径与集成状态",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Page::Home => "⌂",
            Page::Mods => "包",
            Page::Saves => "档",
            Page::Playsets => "集",
            Page::Diagnostics => "诊",
            Page::Settings => "⚙",
        }
    }
}

pub struct DawnState {
    pub page: Page,
    pub settings: Settings,
    pub theme: Theme,
    pub scan: ScanSnapshot,
    pub data_dir: PathBuf,
    pub settings_path: PathBuf,
    pub sdk: Sdk,
    pub status: String,
    pub playset: PlaysetSummary,
    store: SettingsStore,
}

impl DawnState {
    pub fn bootstrap() -> Self {
        let data_dir = platform::app_data_dir();
        let config_dir = data_dir.join("config");
        let _ = std::fs::create_dir_all(&config_dir);
        let settings_path = config_dir.join("settings.json");
        let store = SettingsStore::new(settings_path.clone());
        let settings = store.load();
        let theme = Theme::resolve(settings.look, settings.accent);
        let scan = platform::scan(settings.game_root.as_deref(), settings.save_root.as_deref());

        let status = if scan.game.is_some() {
            format!(
                "就绪 · 已检测游戏 · {} 个区域存档 · {} 个未登记包",
                scan.saves.len(),
                scan.packages.len()
            )
        } else {
            "就绪 · 未检测到 SimCity 2013；当前为只读扫描".to_string()
        };

        Self {
            page: Page::Home,
            settings,
            theme,
            scan,
            data_dir,
            settings_path,
            sdk: Sdk::default(),
            status,
            playset: PlaysetSummary::default(),
            store,
        }
    }

    pub fn refresh(&mut self) {
        self.scan = platform::scan(
            self.settings.game_root.as_deref(),
            self.settings.save_root.as_deref(),
        );
        self.status = format!(
            "扫描完成 · {} 个区域存档 · {} 个未登记包",
            self.scan.saves.len(),
            self.scan.packages.len()
        );
        if !self.scan.errors.is_empty() {
            self.status = format!("{} · {} 个警告", self.status, self.scan.errors.len());
        }
    }

    pub fn set_page(&mut self, page: Page) {
        self.page = page;
    }

    pub fn set_look(&mut self, look: Look) {
        self.settings.look = look;
        self.theme = Theme::resolve(self.settings.look, self.settings.accent);
        self.persist_settings();
    }

    pub fn set_accent(&mut self, accent: AccentPreset) {
        self.settings.accent = accent;
        self.theme = Theme::resolve(self.settings.look, self.settings.accent);
        self.persist_settings();
    }

    pub fn reset_theme(&mut self) {
        self.settings.look = Look::Dark;
        self.settings.accent = AccentPreset::OpenScpBlue;
        self.theme = Theme::resolve(self.settings.look, self.settings.accent);
        self.persist_settings();
    }

    fn persist_settings(&mut self) {
        if let Err(error) = self.store.save(&self.settings) {
            self.status = error;
        } else {
            self.status = format!(
                "外观已保存 · {} / {}",
                match self.settings.look {
                    Look::Dark => "深色",
                    Look::Light => "浅色",
                },
                self.settings.accent.label()
            );
        }
    }

    pub fn open_game_dir(&self) -> Result<(), String> {
        match &self.scan.game {
            Some(game) => platform::open_path(std::path::Path::new(&game.root)),
            None => Err("尚未检测到游戏安装目录".to_string()),
        }
    }

    pub fn open_data_dir(&self) -> Result<(), String> {
        platform::open_path(std::path::Path::new(&self.data_dir))
    }

    pub fn open_save_root(&self) -> Result<(), String> {
        if self.scan.save_root.is_empty() {
            return Err("尚未定位存档目录".to_string());
        }
        platform::open_path(std::path::Path::new(&self.scan.save_root))
    }

    pub fn open_region(&self, region: &SaveRegion) -> Result<(), String> {
        platform::open_path(std::path::Path::new(&region.path))
    }

    pub fn game(&self) -> Option<&GameInstallation> {
        self.scan.game.as_ref()
    }

    pub fn diagnostics(&self) -> Vec<DiagnosticItem> {
        let mut items = Vec::new();

        match self.game() {
            Some(game) => items.push(DiagnosticItem {
                level: DiagnosticLevel::Ok,
                title: "游戏安装".to_string(),
                detail: format!(
                    "{} · 来源：{} · {} 个顶层包 · 产品：{}",
                    game.root,
                    game.source,
                    game.package_count,
                    if game.products.is_empty() {
                        "未知".to_string()
                    } else {
                        game.products.join(", ")
                    }
                ),
            }),
            None => items.push(DiagnosticItem {
                level: DiagnosticLevel::Error,
                title: "游戏安装".to_string(),
                detail: "未找到包含 SimCityData 的安装目录。请确认 EA App/Origin 安装位置。"
                    .to_string(),
            }),
        }

        if let Some(game) = self.game() {
            items.push(DiagnosticItem {
                level: DiagnosticLevel::Info,
                title: "游戏目录".to_string(),
                detail: format!(
                    "SimCityData：{} · exe：{}",
                    game.data_dir,
                    game.exe.as_deref().unwrap_or("未找到 SimCity.exe")
                ),
            });
        }

        items.push(DiagnosticItem {
            level: if self.scan.saves.is_empty() {
                DiagnosticLevel::Warn
            } else {
                DiagnosticLevel::Ok
            },
            title: "区域存档".to_string(),
            detail: if self.scan.save_root.is_empty() {
                "未定位到 Documents\\SimCity\\Games".to_string()
            } else {
                format!(
                    "{} · 找到 {} 个区域存档",
                    self.scan.save_root,
                    self.scan.saves.len()
                )
            },
        });

        items.push(DiagnosticItem {
            level: DiagnosticLevel::Warn,
            title: "OpenSCP SDK".to_string(),
            detail: "尚未接入。SCMOD 安装、依赖求解、冲突扫描、存档写入暂时不可用；当前只读扫描不受影响。"
                .to_string(),
        });

        items.push(DiagnosticItem {
            level: DiagnosticLevel::Ok,
            title: "待恢复事务".to_string(),
            detail: "无。当前阶段不写入游戏目录，也没有部署事务。".to_string(),
        });

        if self.scan.openscp_records > 0 {
            items.push(DiagnosticItem {
                level: DiagnosticLevel::Info,
                title: "OpenSCP 安装台账".to_string(),
                detail: format!(
                    "发现 {} 条记录（只读显示，尚未接管）",
                    self.scan.openscp_records
                ),
            });
        }

        for error in &self.scan.errors {
            items.push(DiagnosticItem {
                level: DiagnosticLevel::Warn,
                title: "扫描警告".to_string(),
                detail: error.clone(),
            });
        }

        items.push(DiagnosticItem {
            level: DiagnosticLevel::Info,
            title: "外观".to_string(),
            detail: format!(
                "{} · {}（默认 OpenSCP Blue #0878FE）",
                match self.theme.look {
                    Look::Dark => "深色",
                    Look::Light => "浅色",
                },
                self.theme.accent.label()
            ),
        });

        items.push(DiagnosticItem {
            level: DiagnosticLevel::Info,
            title: "数据目录".to_string(),
            detail: self.data_dir.to_string_lossy().into_owned(),
        });

        items
    }
}
