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
            (false, false) => "选择包含 SimCityData 的游戏目录",
            (false, true) => "选择存档目录（Games）",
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
            return Err("实例名称需要 1–80 个字符".into());
        }
        let root = Path::new(instance.game_root.trim())
            .canonicalize()
            .map_err(|_| "游戏目录不存在".to_string())?;
        if !root.join("SimCityData").is_dir() {
            return Err("请选择包含 SimCityData 的游戏根目录".into());
        }
        if !Path::new(instance.save_root.trim()).is_absolute() {
            return Err("请选择存档目录的绝对路径".into());
        }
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
            return Err("请重新选择自定义实例图片".into());
        }
        instance.save_root = instance.save_root.trim().to_string();
        if self.settings.instances.iter().any(|i| {
            i.id != instance.id
                && Path::new(&i.game_root).canonicalize().is_ok_and(|p| {
                    p.to_string_lossy()
                        .eq_ignore_ascii_case(&root.to_string_lossy())
                })
        }) {
            return Err("这个游戏目录已有实例，请选择另一个版本的目录".into());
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
            return Err("未找到游戏实例".into());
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switching_and_forgetting_instances_keeps_installations_separate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/instance-scope-20261203")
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
        let mut state = DawnState {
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
        assert_eq!(state.scan.packages[0].name, "A.package");
        let mut other = state.settings.instances[1].clone();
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

impl DawnState {
    pub fn selected_save_context(&self) -> Result<dawn_sdk::save_context::Context, String> {
        let instance = self.active_instance().ok_or("请选择游戏实例")?;
        let game = self.game().ok_or("游戏目录不可用")?;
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
        dawn_sdk::read_scoped_city_preview(&self.selected_save_context()?, region, slot)
    }
}
