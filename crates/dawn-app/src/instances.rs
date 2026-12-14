use super::*;

pub(super) fn scan_selected(settings: &Settings) -> ScanSnapshot {
    if let Some(instance) = settings.current_instance() {
        platform::scan_with_identity(
            Some(&instance.game_root),
            Some(&instance.save_root),
            instance.effective_save_identity(),
        )
    } else {
        ScanSnapshot::default()
    }
}
pub fn check_installation(root: &Path) -> Result<PathBuf, String> {
    if !root.is_absolute() || !root.is_dir() {
        return Err("找不到游戏安装文件夹。请检查硬盘是否已连接，再点「浏览」重新选择。".into());
    }
    if !root.join("SimCityData").is_dir() {
        if root
            .parent()
            .is_some_and(|parent| parent.join("SimCityData").is_dir())
        {
            return Err("选得太深了。请返回上一层，选中能看到 SimCityData 的文件夹。".into());
        }
        return Err(
            "这里没有 SimCityData。请打开游戏安装文件夹，看到 SimCityData 后直接点「选择文件夹」。"
                .into(),
        );
    }
    platform::installation_executable(root).ok_or_else(||
        "找到了 SimCityData，但缺少 SimCity.exe。请检查是否选对了游戏安装文件夹，或修复游戏后重试。".into())
}

impl DawnState {
    pub fn active_instance(&self) -> Option<&GameInstance> {
        self.settings.current_instance()
    }
    pub fn default_save_folder(&self) -> String {
        platform::default_save_root()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
    pub fn instance_folder_dialog(&self, saves: bool) -> rfd::AsyncFileDialog {
        let title = match (self.settings.locale == "en-US", saves) {
            (true, false) => "Choose the game folder containing SimCityData",
            (true, true) => "Choose the save folder (Games)",
            (false, false) => "选择游戏安装文件夹（看到 SimCityData 就停下）",
            (false, true) => "选择存档文件夹（Games）",
        };
        rfd::AsyncFileDialog::new().set_title(title)
    }
    pub fn save_instance(&mut self, mut instance: GameInstance) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        instance.name = instance.name.trim().to_string();
        instance.version_label = instance.version_label.trim().to_string();
        if instance.name.is_empty() || instance.name.chars().count() > 80 {
            return Err("请给游戏起个名字，最多 80 个字。".into());
        }
        let folder = Path::new(instance.game_root.trim().trim_matches('"'));
        check_installation(folder)?;
        let root = folder
            .canonicalize()
            .map_err(|_| "无法打开游戏安装文件夹，请检查读取权限。")?;
        let saves = Path::new(instance.save_root.trim().trim_matches('"'));
        if !saves.is_absolute() || saves.is_file() {
            return Err(
                "请点「浏览」选择存档文件夹，通常是「文档」里的 SimCity 下的 Games。".into(),
            );
        }
        if saves.join("SimCityData").is_dir()
            || saves
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("SimCityData"))
            || saves.join("SimCity.exe").is_file()
        {
            return Err("存档位置选成了游戏文件夹。请改选「文档」里的 SimCity 下的 Games，或选择你存放城市的文件夹。".into());
        }
        instance.save_root = saves.to_string_lossy().into_owned();
        let canonical = root.to_string_lossy();
        instance.game_root = if let Some(unc) = canonical.strip_prefix(r"\\?\UNC\") {
            format!(r"\\{unc}")
        } else {
            canonical
                .strip_prefix(r"\\?\")
                .unwrap_or(&canonical)
                .to_string()
        };
        instance.icon = instance.icon.min(3);
        if instance.icon == 3
            && instance
                .custom_icon
                .as_deref()
                .and_then(|name| self.instance_image_path(name))
                .is_none()
        {
            return Err("请重新选择自定义游戏图片".into());
        }
        if self.settings.instances.iter().any(|i| {
            i.id != instance.id
                && Path::new(&i.game_root).canonicalize().is_ok_and(|p| {
                    p.to_string_lossy()
                        .eq_ignore_ascii_case(&root.to_string_lossy())
                })
        }) {
            return Err("这个游戏已经添加过了，请在左侧选择它。".into());
        }
        if instance.id.is_empty() {
            instance.id = format!(
                "instance-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|e| e.to_string())?
                    .as_nanos()
            );
        }
        let mut next = self.settings.clone();
        if let Some(old) = next.instances.iter_mut().find(|i| i.id == instance.id) {
            *old = instance;
        } else {
            next.active_instance = Some(instance.id.clone());
            next.instances.push(instance);
        }
        next.sync_instance_paths();
        self.store.save(&next)?;
        self.settings = next;
        self.refresh();
        Ok(())
    }
    pub fn select_instance(&mut self, id: &str) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        if !self.settings.instances.iter().any(|i| i.id == id) {
            return Err("在列表里找不到这个游戏".into());
        }
        let mut next = self.settings.clone();
        next.active_instance = Some(id.into());
        next.sync_instance_paths();
        self.store.save(&next)?;
        self.settings = next;
        self.refresh();
        Ok(())
    }
    /// Remove a registration only. Game content and saves stay untouched.
    pub fn forget_instance(&mut self, id: &str) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        let mut next = self.settings.clone();
        next.instances.retain(|i| i.id != id);
        if next.active_instance.as_deref() == Some(id) {
            next.active_instance = next.instances.first().map(|i| i.id.clone());
        }
        next.sync_instance_paths();
        self.store.save(&next)?;
        self.settings = next;
        self.refresh();
        Ok(())
    }
}

impl DawnState {
    pub fn selected_save_context(&self) -> Result<dawn_sdk::save_context::Context, String> {
        let instance = self.active_instance().ok_or("请先选择游戏")?;
        let game = self.game().ok_or("游戏文件夹不可用")?;
        dawn_sdk::resolve_save_context(
            Path::new(game.exe.as_deref().ok_or("游戏程序不存在")?),
            Path::new(&game.data_dir),
            Path::new(&instance.save_root),
            instance.effective_save_identity(),
        )
    }
    pub fn preview_scoped_city(
        &self,
        region: &Path,
        slot: u64,
    ) -> Result<dawn_sdk::CityPreview, String> {
        let context = self.selected_save_context()?;
        let game = self.game().ok_or("游戏文件夹不可用")?;
        dawn_sdk::read_scoped_city_preview(Path::new(&game.data_dir), &context, region, slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_game_folder_levels_and_missing_files() {
        let root =
            std::env::temp_dir().join(format!("Dawn {}：Cites of Tomorrow", std::process::id()));
        let data = root.join("SimCityData");
        fs::create_dir_all(&data).unwrap();
        assert!(check_installation(&data).unwrap_err().contains("上一层"));
        assert!(
            check_installation(&root)
                .unwrap_err()
                .contains("SimCity.exe")
        );
        fs::create_dir_all(root.join("SimCity")).unwrap();
        let exe = root.join("SimCity/SimCity.exe");
        fs::write(&exe, b"fixture").unwrap();
        assert_eq!(check_installation(&root).unwrap(), exe);
        fs::remove_file(exe).unwrap();
        fs::remove_dir(root.join("SimCity")).unwrap();
        fs::remove_dir(data).unwrap();
        fs::remove_dir(root).unwrap();
    }
    fn fixture(suite: &str) -> (PathBuf, DawnState) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/instance-scope-20261203")
            .join(suite)
            .join(format!(
                "{}-{}",
                std::process::id(),
                platform::format::now_ms()
            ));
        let mut settings = Settings::default();
        for name in ["A", "B"] {
            let game = root.join(name);
            let saves = root.join(format!("saves-{name}"));
            fs::create_dir_all(game.join("SimCityData")).unwrap();
            fs::create_dir_all(game.join("SimCity")).unwrap();
            fs::write(game.join("SimCity/SimCity.exe"), b"fixture").unwrap();
            fs::create_dir_all(&saves).unwrap();
            fs::write(
                game.join("SimCityData").join(format!("{name}.package")),
                b"synthetic",
            )
            .unwrap();
            settings.instances.push(GameInstance {
                id: name.into(),
                name: name.into(),
                game_root: game.to_string_lossy().into_owned(),
                save_root: saves.to_string_lossy().into_owned(),
                version_label: String::new(),
                icon: 0,
                custom_icon: None,
                save_identity: None,
            });
        }
        settings.active_instance = Some("A".into());
        settings.sync_instance_paths();
        let store = SettingsStore::new(root.join("config/settings.json"));
        store.save(&settings).unwrap();
        let state = DawnState {
            page: Page::Home,
            theme: Theme::resolve(settings.look, settings.accent),
            scan: scan_selected(&settings),
            settings,
            data_dir: root.join("data"),
            settings_path: store.path().to_path_buf(),
            sdk: Sdk,
            status: String::new(),
            playset: Default::default(),
            playsets: vec![],
            scp: ScpUiStatus::Missing,
            native_mods: vec![],
            installed: vec![],
            library: vec![],
            presentations: vec![],
            toast: None,
            notifications: Default::default(),
            store,
        };
        (root, state)
    }

    #[test]
    fn switch_palette_preserves_mode_and_restores_saved_settings() {
        let (_, mut state) = fixture("palettes");
        state.set_accent(AccentPreset::Amber);
        let blue = state.theme.tokens.bg;
        state.set_palette(Palette::Sunrise);
        assert_ne!(blue, state.theme.tokens.bg);
        state.set_palette(Palette::Brand);
        assert_eq!(blue, state.theme.tokens.bg);
        assert_eq!(state.theme.accent, AccentPreset::Amber);
        state.set_look(Look::Light);
        state.set_palette(Palette::Ocean);
        let saved = state.store.load();
        assert_eq!(saved.look, Look::Light);
        assert_eq!(saved.palette, Palette::Ocean);
        let restored = Theme::resolve(saved.look, saved.accent).with_palette(saved.palette);
        assert_eq!(restored.tokens.bg, state.theme.tokens.bg);
        state.reset_theme();
        state.set_palette(Palette::Sunrise);
        state.set_palette(Palette::Brand);
        assert_eq!(state.theme.accent, AccentPreset::OpenScpBlue);
        assert!(state.notifications.popups.is_empty());
    }

    #[test]
    fn switching_and_forgetting_instances_keeps_installations_separate() {
        let (root, mut state) = fixture("instances");
        assert_eq!(state.scan.packages[0].name, "A.package");
        let mut other = state.settings.instances[1].clone();
        let mut mistaken = other.clone();
        mistaken.save_root = mistaken.game_root.clone();
        assert!(
            state
                .save_instance(mistaken)
                .unwrap_err()
                .contains("存档位置")
        );
        other.name = "B edited".into();
        state.save_instance(other).unwrap();
        let saved = state.store.load();
        assert_eq!(saved.instances[1].name, "B edited");
        assert_eq!(saved.active_instance.as_deref(), Some("A"));
        assert!(saved.save_root.unwrap().ends_with("saves-A"));
        assert_eq!(state.scan.packages[0].name, "A.package");
        state.select_instance("B").unwrap();
        assert_eq!(state.scan.packages[0].name, "B.package");
        assert!(state.scan.save_root.ends_with("saves-B"));
        assert_eq!(state.store.load().active_instance.as_deref(), Some("B"));
        let mut duplicate = state.settings.instances[0].clone();
        duplicate.id.clear();
        assert!(state.save_instance(duplicate).is_err());
        assert_eq!(state.settings.instances.len(), 2);
        state.forget_instance("A").unwrap();
        assert!(root.join("A/SimCityData/A.package").is_file());
        state.forget_instance("B").unwrap();
        assert!(state.scan.game.is_none());
        assert!(state.scan.saves.is_empty());
        assert!(state.scan.packages.is_empty());
        assert!(root.join("B/SimCityData/B.package").is_file());
    }
}
