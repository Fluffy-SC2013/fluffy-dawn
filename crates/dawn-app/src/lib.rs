//! Application state, local content management, and SDK-independent workflows.

pub mod catalog;
mod map_diagnostic;
pub use map_diagnostic::MapCheck;
mod instance_images;
mod instances;
pub use instances::check_installation;
mod notifications;
mod playsets;
pub mod playtime;
mod presentation;
mod process_guard;
pub use notifications::{
    InstallAttempt, InstallPhase, NotificationCategory, NotificationCenter, SystemNotification,
};
mod runtime_review;
mod scmod;
pub use dawn_scp::Playset as ManagedPlayset;
pub use dawn_sdk::{ImportedMod, Presentation, import_archive, load_library};
pub use dawn_store::GameInstance;
pub use playsets::PlaysetDraft;
pub use runtime_review::RuntimeReview;
pub use scmod::launch_error;
pub use scmod::{installer_capability, installer_capability_supported};

use dawn_domain::{
    DiagnosticItem, DiagnosticLevel, GameInstallation, PlaysetSummary, SaveRegion, ScanSnapshot,
};
use dawn_platform as platform;
pub use dawn_platform::format::{format_bytes, format_ms};
use dawn_scp::ScpError;
use dawn_sdk::Sdk;
use dawn_store::{Settings, SettingsStore};
use dawn_theme::{AccentPreset, Look, Palette, Theme};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub(crate) static CONTENT_WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Clone, Debug)]
pub enum ScpUiStatus {
    Missing,
    Synced {
        generation: u64,
        mods: usize,
        playsets: usize,
        active: Option<String>,
    },
    Unsupported(String),
    Invalid(String),
    Error(String),
}

impl ScpUiStatus {
    pub fn label(&self) -> &'static str {
        match self {
            ScpUiStatus::Missing => "未创建",
            ScpUiStatus::Synced { .. } => "已同步",
            ScpUiStatus::Unsupported(_) => "版本不支持",
            ScpUiStatus::Invalid(_) => "校验失败",
            ScpUiStatus::Error(_) => "读取失败",
        }
    }

    pub fn detail(&self) -> String {
        match self {
            ScpUiStatus::Missing => "尚未生成；安装或手动同步后创建".to_string(),
            ScpUiStatus::Synced {
                generation,
                mods,
                playsets,
                active,
            } => format!(
                "generation {generation} · {mods} 个模组 · {playsets} 个播放集 · 活动 {}",
                active.as_deref().unwrap_or("无")
            ),
            ScpUiStatus::Unsupported(message)
            | ScpUiStatus::Invalid(message)
            | ScpUiStatus::Error(message) => message.clone(),
        }
    }
}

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
            Page::Mods => "扫描本地 package，导入与管理 SCMOD",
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

#[derive(Clone, Debug)]
pub struct NativeMod {
    pub id: String,
    pub name: String,
    pub install_path: String,
    pub sha256: String,
    pub size: u64,
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ToastLevel {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct ToastMessage {
    pub level: ToastLevel,
    pub title: String,
    pub detail: String,
}

#[derive(Clone)]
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
    pub playsets: Vec<ManagedPlayset>,
    pub scp: ScpUiStatus,
    pub native_mods: Vec<NativeMod>,
    pub installed: Vec<dawn_scp::InstalledMod>,
    pub library: Vec<ImportedMod>,
    pub presentations: Vec<dawn_sdk::InstalledPresentation>,
    pub toast: Option<ToastMessage>,
    pub notifications: NotificationCenter,
    store: SettingsStore,
}

impl DawnState {
    pub fn bootstrap() -> Self {
        let (_, _, load) = Self::prepare_startup();
        load()
    }

    /// Read display preferences before scheduling game and library scans off the UI thread.
    pub fn prepare_startup() -> (Theme, bool, impl FnOnce() -> Self + Send + 'static) {
        let data_dir = platform::app_data_dir();
        let config_dir = data_dir.join("config");
        let _ = std::fs::create_dir_all(&config_dir);
        let settings_path = config_dir.join("settings.json");
        let store = SettingsStore::new(settings_path.clone());
        let mut settings = store.load();
        if option_env!("DAWN_INTERNAL_X86_PAIR").is_some()
            && let Some(root) = data_dir.parent()
            && let Some(instance) = settings.instances.iter_mut().find(|i| i.id == "sdk-07")
        {
            instance.game_root = root.to_string_lossy().into_owned();
            if let Some(saves) = platform::default_save_root() {
                instance.save_root = saves.to_string_lossy().into_owned();
            }
            settings.sync_instance_paths();
        }
        let theme = Theme::resolve(settings.look, settings.accent).with_palette(settings.palette);
        (theme, settings.motion, move || {
            if option_env!("DAWN_INTERNAL_X86_PAIR").is_some()
                && let Some(root) = data_dir.parent()
            {
                dawn_sdk::warm_menu_indexes(root);
            }
            let scan = instances::scan_selected(&settings);
            let (scp, native_mods, installed) = read_scp(&scan);
            let (playsets, playset) = playsets::load_selected(&scan);
            let (library, presentations) = presentation::load(&data_dir, &scan, &installed);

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
                notifications: NotificationCenter::load(&data_dir),
                data_dir,
                settings_path,
                sdk: Sdk,
                status,
                playset,
                playsets,
                scp,
                native_mods,
                installed,
                library,
                presentations,
                toast: None,
                store,
            }
        })
    }

    pub fn refresh(&mut self) {
        self.scan = instances::scan_selected(&self.settings);
        let (scp, native_mods, catalog_records) = read_scp(&self.scan);
        self.scp = scp;
        self.native_mods = native_mods;
        self.installed = catalog_records;
        (self.library, self.presentations) =
            presentation::load(&self.data_dir, &self.scan, &self.installed);
        self.reload_playsets();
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
        self.theme = Theme::resolve(self.settings.look, self.settings.accent)
            .with_palette(self.settings.palette);
        self.persist_settings();
    }

    pub fn set_accent(&mut self, accent: AccentPreset) {
        self.settings.accent = accent;
        self.settings
            .palette_accents
            .insert(self.settings.palette.label().into(), accent);
        self.theme = Theme::resolve(self.settings.look, self.settings.accent)
            .with_palette(self.settings.palette);
        self.persist_settings();
    }

    pub fn reset_theme(&mut self) {
        self.settings.palette = Palette::Brand;
        self.settings.palette_accents.clear();
        self.settings.glow = Settings::default().glow;
        self.settings.motion = true;
        self.settings.gradients = true;
        self.settings.look = Look::Dark;
        self.settings.accent = AccentPreset::OpenScpBlue;
        self.theme = Theme::resolve(self.settings.look, self.settings.accent)
            .with_palette(self.settings.palette);
        self.persist_settings();
    }

    pub fn set_palette(&mut self, palette: Palette) {
        self.settings
            .palette_accents
            .insert(self.settings.palette.label().into(), self.settings.accent);
        self.settings.palette = palette;
        self.settings.accent = self
            .settings
            .palette_accents
            .get(palette.label())
            .copied()
            .unwrap_or(match palette {
                Palette::Brand => AccentPreset::OpenScpBlue,
                Palette::Horizon => AccentPreset::Violet,
                Palette::Sunrise => AccentPreset::Amber,
                Palette::Neon | Palette::Ocean => AccentPreset::Teal,
            });
        self.theme = Theme::resolve(self.settings.look, self.settings.accent).with_palette(palette);
        self.persist_settings();
    }
    pub fn toggle_glow(&mut self) {
        self.settings.glow = !self.settings.glow;
        self.persist_settings();
    }
    pub fn toggle_motion(&mut self) {
        self.settings.motion = !self.settings.motion;
        self.persist_settings();
    }
    pub fn toggle_gradients(&mut self) {
        self.settings.gradients = !self.settings.gradients;
        self.persist_settings();
    }

    /// Persist the initial choices before dismissing onboarding.
    pub fn complete_onboarding(
        &mut self,
        locale: &str,
        accent: AccentPreset,
    ) -> Result<(), String> {
        if !matches!(locale, "zh-CN" | "en-US") {
            return Err("Unsupported language".into());
        }
        let mut settings = self.settings.clone();
        settings.locale = locale.into();
        settings.accent = accent;
        settings.palette = Palette::Brand;
        settings
            .palette_accents
            .insert(Palette::Brand.label().into(), accent);
        settings.onboarding_complete = true;
        self.store.save(&settings)?;
        self.theme = Theme::resolve(settings.look, accent).with_palette(settings.palette);
        self.settings = settings;
        self.page = Page::Home;
        Ok(())
    }

    pub fn toggle_locale(&mut self) {
        self.settings.locale = if self.settings.locale == "en-US" {
            "zh-CN"
        } else {
            "en-US"
        }
        .into();
        self.persist_settings();
    }

    pub fn set_auto_tray(&mut self, enabled: bool) {
        self.settings.auto_tray = enabled;
        self.persist_settings();
    }
    fn persist_settings(&mut self) {
        // The changed control already confirms success. Avoid generating a
        // duplicate history entry and covering the next setting with a toast.
        if let Err(error) = self.store.save(&self.settings) {
            self.set_toast(ToastLevel::Error, "设置未能保存，请重试", error);
        }
    }

    pub fn open_content_location(&self, path: &str) -> Result<(), String> {
        let parent = Path::new(path).parent().ok_or("文件路径无效")?;
        platform::open_path(parent)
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
            return Err("尚未定位存档文件夹".to_string());
        }
        platform::open_path(std::path::Path::new(&self.scan.save_root))
    }

    pub fn open_region(&self, region: &SaveRegion) -> Result<(), String> {
        platform::open_path(std::path::Path::new(&region.path))
    }

    pub fn scp_path(&self) -> Option<PathBuf> {
        self.scan
            .game
            .as_ref()
            .map(|game| Path::new(&game.root).join(dawn_scp::SCP_DIR))
    }

    pub fn open_scp_dir(&self) -> Result<(), String> {
        let path = self
            .scp_path()
            .ok_or_else(|| "尚未检测到游戏安装目录".to_string())?;
        if !path.is_dir() {
            return Err("`.scp` 目录尚未生成".to_string());
        }
        platform::open_path(&path)
    }

    /// Writes the game-side `.scp` metadata from the current launcher state.
    /// Existing installed records and playsets are preserved; the writer only
    /// refreshes hashes/generation. Future install transactions will call it
    /// after a successful deployment.
    pub fn sync_scp(&mut self) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        let Some(game) = self.scan.game.clone() else {
            return Err("尚未检测到游戏安装目录".to_string());
        };
        self.ensure_selected_game_stopped()?;

        let root = PathBuf::from(&game.root);
        let root_canon = root
            .canonicalize()
            .map_err(|error| format!("游戏安装文件夹不可用：{error}"))?;
        let existing = if root_canon.join(dawn_scp::SCP_DIR).is_dir() {
            match dawn_scp::read(&root_canon) {
                Ok(read) => Some(read),
                Err(error) => {
                    let message = format!("读取 .scp 失败：{} ({})", error, error.code());
                    self.scp = scp_status_from_error(&error);
                    self.set_toast(ToastLevel::Error, "无法同步 .scp", message.clone());
                    return Err(message);
                }
            }
        } else {
            None
        };

        let now = platform::format::now_ms();
        let installed = existing
            .as_ref()
            .map(|read| read.installed.clone())
            .unwrap_or_default();
        let mut playsets = existing
            .as_ref()
            .map(|read| read.playsets.clone())
            .unwrap_or_default();
        let active_id = existing
            .as_ref()
            .and_then(|read| read.manifest.active_playset.clone())
            .or_else(|| {
                playsets
                    .iter()
                    .find(|playset| playset.active)
                    .map(|playset| playset.id.clone())
            })
            .unwrap_or_else(|| "default".to_string());
        let had_active = playsets.iter().any(|playset| playset.active);
        if !playsets.iter().any(|playset| playset.id == active_id) {
            playsets.push(dawn_scp::Playset {
                id: active_id.clone(),
                name: self.playset.name.clone(),
                active: !had_active,
                updated_at_ms: now,
                package_set_hash: dawn_scp::empty_package_set_hash(),
                members: Vec::new(),
            });
        }
        refresh_package_hashes(&mut playsets, &installed);
        let active_hash = playsets
            .iter()
            .find(|playset| playset.id == active_id)
            .map(|playset| playset.package_set_hash.clone())
            .unwrap_or_else(dawn_scp::empty_package_set_hash);

        let snapshot = dawn_scp::ScpSnapshot {
            generated_at_ms: now,
            game: current_game_metadata(&root_canon, &game),
            active_playset: Some(active_id.clone()),
            package_set_hash: active_hash,
            installed: installed.clone(),
            playsets: playsets.clone(),
        };

        match dawn_scp::write(&root_canon, &snapshot) {
            Ok(report) => {
                self.scp = ScpUiStatus::Synced {
                    generation: report.generation,
                    mods: installed.len(),
                    playsets: playsets.len(),
                    active: Some(active_id.clone()),
                };
                let (_, native_mods, catalog_records) = read_scp(&self.scan);
                self.native_mods = native_mods;
                self.installed = catalog_records;
                self.reload_playsets();
                self.status = format!("已写入 .scp 元数据 · generation {}", report.generation);
                self.set_toast(
                    ToastLevel::Success,
                    "已同步 .scp",
                    format!(
                        "{} 个模组 · {} 个播放集 · generation {}",
                        installed.len(),
                        playsets.len(),
                        report.generation
                    ),
                );
                Ok(())
            }
            Err(error) => {
                let message = format!("写入 .scp 失败：{} ({})", error, error.code());
                self.scp = scp_status_from_error(&error);
                self.status = message.clone();
                self.set_toast(ToastLevel::Error, "写入 .scp 失败", message.clone());
                Err(message)
            }
        }
    }

    pub fn install_native_package_from(
        &mut self,
        source: PathBuf,
        target_dir: PathBuf,
    ) -> Result<(), String> {
        let file = source.display().to_string();
        self.install_native_package_inner(source, target_dir)
            .map_err(|error| {
                let (level, title) = match error.as_str() {
                    "该 package 已由 Dawn 管理" => (ToastLevel::Info, "无需重复安装"),
                    "请选择 SimCityData、SimCityUserData 或它们的子目录"
                    | "不能把 package 安装到 .scp 元数据目录" => {
                        (ToastLevel::Error, "目标文件夹不合适")
                    }
                    _ => (ToastLevel::Error, "无法安装原生 package"),
                };
                let detail = format!("{error}\n{file}");
                self.set_toast(level, title, detail.clone());
                detail
            })
    }

    fn install_native_package_inner(
        &mut self,
        source: PathBuf,
        target_dir: PathBuf,
    ) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        let Some(game) = self.scan.game.clone() else {
            return Err("尚未检测到游戏安装目录".to_string());
        };
        self.ensure_selected_game_stopped()?;

        if !source.is_file()
            || !source
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("package"))
        {
            return Err("请选择 .package 文件".to_string());
        }

        let root = PathBuf::from(&game.root);
        let root_canon = root
            .canonicalize()
            .map_err(|error| format!("游戏安装文件夹不可用：{error}"))?;
        let target_canon = target_dir
            .canonicalize()
            .map_err(|error| format!("目标文件夹不可用：{error}"))?;
        if !target_canon.starts_with(&root_canon) {
            return Err("目标文件夹必须位于游戏安装目录内".to_string());
        }
        if target_canon == root_canon {
            return Err("请选择 SimCityData、SimCityUserData 或它们的子目录".to_string());
        }
        if target_canon.starts_with(root_canon.join(dawn_scp::SCP_DIR)) {
            return Err("不能把 package 安装到 .scp 元数据目录".to_string());
        }

        let file_name = source
            .file_name()
            .ok_or_else(|| "源文件没有文件名".to_string())?
            .to_string_lossy()
            .into_owned();
        let final_path = target_canon.join(&file_name);
        if final_path.exists() {
            return Err(format!("目标已存在同名文件：{}", final_path.display()));
        }
        let size = fs::metadata(&source)
            .map_err(|error| format!("读取源文件失败：{error}"))?
            .len();
        let sha256 = sha256_file(&source)?;

        let existing = if root_canon.join(dawn_scp::SCP_DIR).is_dir() {
            match dawn_scp::read(&root_canon) {
                Ok(read) => Some(read),
                Err(error) => {
                    return Err(format!("读取 .scp 失败：{} ({})", error, error.code()));
                }
            }
        } else {
            None
        };
        let mut installed = existing
            .as_ref()
            .map(|read| read.installed.clone())
            .unwrap_or_default();
        let mut playsets = existing
            .as_ref()
            .map(|read| read.playsets.clone())
            .unwrap_or_default();
        let local_id = format!("local.{sha256}");
        if installed.iter().any(|module| module.id == local_id) {
            return Err("该 package 已由 Dawn 管理".to_string());
        }

        let now = platform::format::now_ms();
        let active_id = existing
            .as_ref()
            .and_then(|read| read.manifest.active_playset.clone())
            .or_else(|| {
                playsets
                    .iter()
                    .find(|playset| playset.active)
                    .map(|playset| playset.id.clone())
            })
            .unwrap_or_else(|| "default".to_string());
        let had_active = playsets.iter().any(|playset| playset.active);
        if !playsets.iter().any(|playset| playset.id == active_id) {
            playsets.push(dawn_scp::Playset {
                id: active_id.clone(),
                name: self.playset.name.clone(),
                active: !had_active,
                updated_at_ms: now,
                package_set_hash: dawn_scp::empty_package_set_hash(),
                members: Vec::new(),
            });
        }

        let display_name = source
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .filter(|stem| !stem.trim().is_empty())
            .unwrap_or_else(|| file_name.clone());
        let install_path = relative_install_path(&root_canon, &final_path)?;
        installed.push(dawn_scp::InstalledMod {
            runtime_files: vec![],
            id: local_id.clone(),
            version: "0.0.0-local".to_string(),
            origin: dawn_scp::ModOrigin::NativePackage,
            name: BTreeMap::from([
                ("zh-CN".to_string(), display_name.clone()),
                ("en-US".to_string(), display_name),
            ]),
            content_kinds: vec!["mixed".to_string()],
            dependencies: dawn_scp::ScpDependencies::default(),
            files: vec![dawn_scp::ScpFile {
                restore_sha256: None,
                release_path: file_name.clone(),
                install_name: file_name.clone(),
                install_path: install_path.clone(),
                sha256: sha256.clone(),
                size,
                kind: "native-package".to_string(),
                role: "legacy-package".to_string(),
            }],
            playsets: vec![active_id.clone()],
        });
        let active_pos = playsets
            .iter()
            .position(|playset| playset.id == active_id)
            .ok_or_else(|| "活动播放集不存在".to_string())?;
        playsets[active_pos].members.push(dawn_scp::PlaysetMember {
            mod_id: local_id.clone(),
            version: "0.0.0-local".to_string(),
            enabled: true,
            install_paths: vec![install_path],
            dependencies_ok: None,
        });
        playsets[active_pos].updated_at_ms = now;
        refresh_package_hashes(&mut playsets, &installed);
        let active_hash = playsets[active_pos].package_set_hash.clone();

        let temp_path = target_canon.join(format!(".{file_name}.dawn-tmp-{}", std::process::id()));
        if temp_path.exists() {
            let _ = fs::remove_file(&temp_path);
        }
        fs::copy(&source, &temp_path).map_err(|error| format!("复制 package 失败：{error}"))?;
        let copied_sha = sha256_file(&temp_path)?;
        if copied_sha != sha256 {
            let _ = fs::remove_file(&temp_path);
            return Err("复制后的 package 校验失败".to_string());
        }
        if let Err(error) = fs::rename(&temp_path, &final_path) {
            let _ = fs::remove_file(&temp_path);
            return Err(format!("提交 package 失败：{error}"));
        }

        let snapshot = dawn_scp::ScpSnapshot {
            generated_at_ms: now,
            game: current_game_metadata(&root_canon, &game),
            active_playset: Some(active_id),
            package_set_hash: active_hash,
            installed: installed.clone(),
            playsets,
        };

        match dawn_scp::write(&root_canon, &snapshot) {
            Ok(report) => {
                let (_, native_mods, catalog_records) = read_scp(&self.scan);
                self.native_mods = native_mods;
                self.installed = catalog_records;
                self.reload_playsets();
                self.scp = ScpUiStatus::Synced {
                    generation: report.generation,
                    mods: installed.len(),
                    playsets: snapshot.playsets.len(),
                    active: snapshot.active_playset.clone(),
                };
                self.status = format!("已安装原生 package · {}", file_name);
                self.set_toast(
                    ToastLevel::Warning,
                    "原生 package 已安装，但兼容性未知",
                    format!(
                        "已安装到 {}。原生 package 没有清单、依赖或冲突信息，可能与其他 Mod 或存档不兼容；建议先备份存档。",
                        target_canon.display()
                    ),
                );
                Ok(())
            }
            Err(error) => {
                let _ = fs::remove_file(&final_path);
                Err(format!("写入 .scp 失败：{} ({})", error, error.code()))
            }
        }
    }

    pub fn uninstall_mod(&mut self, id: &str) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        let Some(game) = self.scan.game.clone() else {
            return Err("尚未检测到游戏安装目录".to_string());
        };
        self.ensure_selected_game_stopped()?;
        let root = PathBuf::from(&game.root);
        let root_canon = root
            .canonicalize()
            .map_err(|error| format!("游戏安装文件夹不可用：{error}"))?;
        let read = dawn_scp::read(&root_canon)
            .map_err(|error| format!("读取 .scp 失败：{} ({})", error, error.code()))?;
        let Some(module) = read
            .installed
            .iter()
            .find(|module| module.id == id)
            .cloned()
        else {
            return Err("未找到该原生 package 记录".to_string());
        };
        let backup_dir = self.data_dir.join("backups").join("mods").join(format!(
            "{}-{}",
            platform::format::now_ms(),
            std::process::id()
        ));
        let name = self.content_text(&module.name);
        let owner = if name.is_empty() || name == id {
            id.to_string()
        } else {
            format!("{name} ({id})")
        };
        let file_error =
            |reason: &str, path: &Path| format!("{reason}\nMod · {owner}\n{}", path.display());
        let mut paths = Vec::new();
        let mut restore = None;
        for file in module.files.iter().chain(&module.runtime_files) {
            if (file.kind == "bundled-runtime" && file.role == "external-runtime")
                || read.installed.iter().any(|other| {
                    other.id != id
                        && other
                            .files
                            .iter()
                            .chain(&other.runtime_files)
                            .any(|f| f.install_path.eq_ignore_ascii_case(&file.install_path))
                })
            {
                continue;
            }
            let path = root_canon.join(&file.install_path);
            if path
                .try_exists()
                .map_err(|e| file_error(&e.to_string(), &path))?
            {
                let path = path
                    .canonicalize()
                    .map_err(|e| file_error(&e.to_string(), &path))?;
                if !path.starts_with(&root_canon) || !path.is_file() {
                    return Err(file_error("Mod 文件必须位于当前游戏中", &path));
                }
                if sha256_file(&path).map_err(|e| file_error(&e, &path))? != file.sha256 {
                    return Err(file_error("Mod 文件已被修改，无法安全卸载", &path));
                }
                if let Some(hash) = &file.restore_sha256 {
                    if !file.install_path.eq_ignore_ascii_case("SimCity/d3d9.dll")
                        || !path.to_string_lossy().eq_ignore_ascii_case(
                            &root_canon.join("SimCity/d3d9.dll").to_string_lossy(),
                        )
                    {
                        return Err("graphics_backup_invalid".into());
                    }
                    let backup = runtime_review::verified_graphics_backup(
                        &self.data_dir,
                        &root_canon,
                        hash,
                    )?;
                    restore = Some((backup, path.clone(), hash.clone()));
                }
                paths.push(path);
            } else if let Some(hash) = &file.restore_sha256 {
                // A removed map DLL still needs its original restored. Never follow
                // a redirected game subdirectory to recreate a missing file.
                let parent = root_canon.join("SimCity");
                if !file.install_path.eq_ignore_ascii_case("SimCity/d3d9.dll")
                    || parent.canonicalize().ok().as_ref() != Some(&parent)
                {
                    return Err("graphics_restore_failed".into());
                }
                let backup =
                    runtime_review::verified_graphics_backup(&self.data_dir, &root_canon, hash)?;
                restore = Some((backup, path, hash.clone()));
            }
        }
        // Remove the map receipt along with its last owned executable.
        if paths.iter().any(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        }) && let Ok(runtime) = dawn_sdk::effective_executable(Path::new(&game.data_dir), None)
            && paths.contains(&runtime)
        {
            let receipt = root_canon.join(".openscp-map-runtime.json");
            if receipt.exists() {
                let canonical = receipt.canonicalize().map_err(|e| e.to_string())?;
                if !canonical.starts_with(&root_canon) || !canonical.is_file() {
                    return Err("Runtime receipt must remain inside the game root".into());
                }
                paths.push(canonical);
            }
        }
        if module.origin == dawn_scp::ModOrigin::Scmod {
            let receipt = dawn_sdk::installed_receipt(Path::new(&game.data_dir), id);
            if receipt.exists() {
                let receipt = receipt.canonicalize().map_err(|e| e.to_string())?;
                if !receipt.starts_with(&root_canon) {
                    return Err("安装记录必须位于当前游戏中".into());
                }
                paths.push(receipt);
            }
        }
        // Verifying large mod files may take long enough for an external launch.
        self.ensure_selected_game_stopped()?;
        fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
        let mut backups: Vec<(PathBuf, PathBuf)> = Vec::new();
        for (index, source) in paths.iter().enumerate() {
            let backup = backup_dir.join(format!(
                "{index}-{}",
                source.file_name().unwrap().to_string_lossy()
            ));
            if let Err(error) = fs::copy(source, &backup).and_then(|_| fs::remove_file(source)) {
                for (source, backup) in &backups {
                    let _ = fs::copy(backup, source);
                }
                return Err(file_error(&format!("卸载失败：{error}"), source));
            }
            backups.push((source.clone(), backup));
        }
        if let Some((backup, destination, hash)) = &restore
            && let Err(error) = runtime_review::restore_graphics(backup, destination, hash)
        {
            for (source, copy) in &backups {
                if !source.exists() {
                    let _ = fs::copy(copy, source);
                }
            }
            return Err(error);
        }
        let mut installed = read.installed;
        installed.retain(|module| module.id != id);
        let mut playsets = read.playsets;
        for playset in &mut playsets {
            playset.members.retain(|member| member.mod_id != id);
        }
        refresh_package_hashes(&mut playsets, &installed);
        let active_id = read.manifest.active_playset.clone();
        let active_hash = active_id
            .as_ref()
            .and_then(|active| {
                playsets
                    .iter()
                    .find(|playset| &playset.id == active)
                    .map(|playset| playset.package_set_hash.clone())
            })
            .unwrap_or_else(dawn_scp::empty_package_set_hash);
        let snapshot = dawn_scp::ScpSnapshot {
            generated_at_ms: platform::format::now_ms(),
            game: current_game_metadata(&root_canon, &game),
            active_playset: active_id.clone(),
            package_set_hash: active_hash,
            installed: installed.clone(),
            playsets,
        };
        if let Err(error) = dawn_scp::write(&root_canon, &snapshot) {
            if let Some((_, destination, hash)) = &restore
                && !backups.iter().any(|(source, _)| source == destination)
                && sha256_file(destination).as_ref() == Ok(hash)
            {
                let _ = fs::remove_file(destination);
            }
            for (source, backup) in &backups {
                let _ = fs::copy(backup, source);
            }
            return Err(format!("写入 .scp 失败：{} ({})", error, error.code()));
        }

        let (_, native_mods, catalog_records) = read_scp(&self.scan);
        self.native_mods = native_mods;
        self.installed = catalog_records;
        self.reload_playsets();
        self.dismiss_uninstalled_mod(id);
        self.refresh();
        self.status = format!("Mod 已卸载 · {}", module.id);
        self.set_toast(
            ToastLevel::Success,
            "Mod 已卸载",
            format!(
                "已从播放集中移除，可重新安装。文件备份：{}",
                backup_dir.display()
            ),
        );
        Ok(())
    }

    pub fn open_native_mod(&self, module: &NativeMod) -> Result<(), String> {
        let Some(game) = &self.scan.game else {
            return Err("尚未检测到游戏安装目录".to_string());
        };
        let root = Path::new(&game.root);
        let path = root.join(&module.install_path);
        let parent = path.parent().unwrap_or(root);
        platform::open_path(parent)
    }

    pub fn set_toast(
        &mut self,
        level: ToastLevel,
        title: impl Into<String>,
        detail: impl Into<String>,
    ) {
        let title = title.into();
        let category = if title.contains("package") || title.contains("SCMOD") {
            NotificationCategory::Mods
        } else {
            NotificationCategory::System
        };
        self.notify_event(category, level, title, detail);
    }

    pub fn dismiss_toast(&mut self) {
        self.toast = None;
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
                    if self.settings.locale == "en-US" {
                        match game.source.as_str() {
                            "设置中的手动路径" => "Custom installation folder",
                            "常见安装路径" => "Standard installation folder",
                            "目录扫描" => "Folder scan",
                            "32 位注册表" => "32-bit registry",
                            "64 位注册表" => "64-bit registry",
                            other => other,
                        }
                    } else {
                        &game.source
                    },
                    game.package_count,
                    if game.products.is_empty() {
                        if self.settings.locale == "en-US" {
                            "Unknown"
                        } else {
                            "未知"
                        }
                        .to_string()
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
                title: "游戏文件夹".to_string(),
                detail: format!(
                    "SimCityData：{} · exe：{}",
                    game.data_dir,
                    game.exe
                        .as_deref()
                        .unwrap_or(if self.settings.locale == "en-US" {
                            "SimCity.exe not found"
                        } else {
                            "未找到 SimCity.exe"
                        })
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
            level: DiagnosticLevel::Ok,
            title: "OpenSCP SDK".to_string(),
            detail: if self.settings.locale=="en-US" {"OpenSCP SDK 0.3.13 integrated: SCMOD verification, presentation media, declared dependencies, save metadata and game launch. Save editing and collection switching are not enabled."} else {"已接入 OpenSCP SDK 0.3.13：SCMOD 校验、展示媒体、声明依赖检查、存档信息与游戏启动。存档编辑和播放集切换尚未开放。"}
                .to_string(),
        });

        let (scp_level, scp_detail) = match &self.scp {
            ScpUiStatus::Missing => (
                DiagnosticLevel::Info,
                self.scp_path()
                    .map(|path| format!("未创建（可选）；路径：{}", path.display()))
                    .unwrap_or_else(|| "未创建（未检测到游戏）".to_string()),
            ),
            ScpUiStatus::Synced { .. } => (DiagnosticLevel::Ok, self.scp.detail()),
            ScpUiStatus::Unsupported(message)
            | ScpUiStatus::Invalid(message)
            | ScpUiStatus::Error(message) => (DiagnosticLevel::Error, message.clone()),
        };
        items.push(DiagnosticItem {
            level: scp_level,
            title: "游戏侧 .scp".to_string(),
            detail: scp_detail,
        });

        items.push(DiagnosticItem {
            level: DiagnosticLevel::Ok,
            title: "待恢复事务".to_string(),
            detail: "无。当前阶段不修改包集合；`.scp` 元数据写入是显式操作。".to_string(),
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

fn read_scp(scan: &ScanSnapshot) -> (ScpUiStatus, Vec<NativeMod>, Vec<dawn_scp::InstalledMod>) {
    let Some(game) = &scan.game else {
        return (ScpUiStatus::Missing, Vec::new(), Vec::new());
    };
    let root = Path::new(&game.root);
    if !root.join(dawn_scp::SCP_DIR).is_dir() {
        return (ScpUiStatus::Missing, Vec::new(), Vec::new());
    }
    match dawn_scp::read(root) {
        Ok(read) => {
            let native_mods = native_mods_from(&read);
            let status = ScpUiStatus::Synced {
                generation: read.manifest.generation,
                mods: read.installed.len(),
                playsets: read.playsets.len(),
                active: read.manifest.active_playset.clone(),
            };
            (status, native_mods, read.installed)
        }
        Err(error) => (scp_status_from_error(&error), Vec::new(), Vec::new()),
    }
}

fn native_mods_from(read: &dawn_scp::ScpRead) -> Vec<NativeMod> {
    let active = read.manifest.active_playset.as_deref().or_else(|| {
        read.playsets
            .iter()
            .find(|playset| playset.active)
            .map(|playset| playset.id.as_str())
    });
    read.installed
        .iter()
        .filter(|module| module.origin == dawn_scp::ModOrigin::NativePackage)
        .map(|module| {
            let enabled = active
                .and_then(|id| read.playsets.iter().find(|playset| playset.id == id))
                .and_then(|playset| {
                    playset
                        .members
                        .iter()
                        .find(|member| member.mod_id == module.id)
                })
                .map(|member| member.enabled)
                .unwrap_or(true);
            let name = module
                .name
                .get("zh-CN")
                .or_else(|| module.name.get("en-US"))
                .cloned()
                .unwrap_or_else(|| module.id.clone());
            let file = module.files.first();
            NativeMod {
                id: module.id.clone(),
                name,
                install_path: file
                    .map(|file| file.install_path.clone())
                    .unwrap_or_default(),
                sha256: file.map(|file| file.sha256.clone()).unwrap_or_default(),
                size: file.map(|file| file.size).unwrap_or(0),
                enabled,
            }
        })
        .collect()
}

fn refresh_package_hashes(
    playsets: &mut [dawn_scp::Playset],
    installed: &[dawn_scp::InstalledMod],
) {
    for playset in playsets {
        playset.package_set_hash = package_hash_for(playset, installed);
    }
}

fn package_hash_for(playset: &dawn_scp::Playset, installed: &[dawn_scp::InstalledMod]) -> String {
    let mut entries = Vec::new();
    for member in &playset.members {
        if !member.enabled {
            continue;
        }
        let Some(module) = installed.iter().find(|module| module.id == member.mod_id) else {
            continue;
        };
        for file in &module.files {
            entries.push((file.install_name.clone(), file.sha256.clone()));
        }
    }
    dawn_scp::package_set_hash(&entries)
}

fn current_game_metadata(root: &Path, game: &GameInstallation) -> dawn_scp::ScpGame {
    let data = Path::new(&game.data_dir);
    dawn_scp::ScpGame {
        id: "simcity-2013".into(),
        data_dir: relative_data_dir(root, game),
        build_id: platform::installation_build(data),
        products: platform::installation_products(data),
    }
}

fn relative_data_dir(root: &Path, game: &GameInstallation) -> String {
    Path::new(&game.data_dir)
        .strip_prefix(root)
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| "SimCityData".to_string())
}

fn relative_install_path(root: &Path, path: &Path) -> Result<String, String> {
    path.strip_prefix(root)
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .map_err(|_| "目标文件必须位于游戏安装目录内".to_string())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|error| format!("打开文件失败：{error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("读取文件失败：{error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn scp_status_from_error(error: &ScpError) -> ScpUiStatus {
    let message = format!("{} ({})", error, error.code());
    match error {
        ScpError::NotInitialized => ScpUiStatus::Missing,
        ScpError::UnsupportedFormat(_) => ScpUiStatus::Unsupported(message),
        ScpError::InvalidLayout(_) | ScpError::InvalidJson(_) | ScpError::HashMismatch(_) => {
            ScpUiStatus::Invalid(message)
        }
        ScpError::Io(_) => ScpUiStatus::Error(message),
    }
}

impl DawnState {
    pub fn native_source_dialog(&self) -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_title(if self.settings.locale == "en-US" {
                "Choose a native .package mod"
            } else {
                "选择原生 .package 模组"
            })
            .add_filter("SimCity package", &["package"])
    }
    pub fn native_target_dialog(&self) -> Option<rfd::AsyncFileDialog> {
        let game = self.game()?;
        Some(
            rfd::AsyncFileDialog::new()
                .set_title(if self.settings.locale == "en-US" {
                    "Choose an installation folder"
                } else {
                    "选择安装目标文件夹"
                })
                .set_directory(&game.data_dir),
        )
    }
}

pub mod launch_status;
