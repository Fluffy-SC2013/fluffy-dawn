use super::*;

/// These declarations request installer adapters, not separately installed mods.
pub fn installer_capability(id: &str) -> Option<&'static str> {
    match id {
        "org.openscp.map-runtime" => Some("地图运行环境适配"),
        "org.openscp.map-ui" => Some("共享地图 UI 合并"),
        "org.openscp.panel-runtime" => Some("面板运行环境适配"),
        _ => None,
    }
}
pub fn installer_capability_supported(id: &str, version: &str) -> bool {
    dawn_sdk::installer_capability_version(id)
        .is_some_and(|supported| dawn_sdk::matches_version(version, supported))
}

#[derive(Debug)]
pub struct StartedGame {
    pub pid: u32,
    pub executable: PathBuf,
}
impl DawnState {
    pub fn scmod_dialog(&self) -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_title(if self.settings.locale == "en-US" {
                "Import SCMOD"
            } else {
                "导入 SCMOD"
            })
            .add_filter("SCMOD", &["scmod"])
    }
    pub fn import_scmod(&mut self, source: &Path) -> Result<String, String> {
        let package = dawn_sdk::import_archive(source, &self.data_dir.join("scmod"))?;
        let id = package.id.clone();
        self.library = dawn_sdk::load_library(&self.data_dir.join("scmod"));
        Ok(id)
    }
    pub fn content_media(&self, media: &dawn_sdk::Media) -> Option<PathBuf> {
        dawn_sdk::media_path(&self.data_dir.join("scmod"), media)
    }
    pub fn content_item_media(
        &self,
        item: &catalog::ContentItem,
        media: &dawn_sdk::Media,
    ) -> Option<PathBuf> {
        dawn_sdk::media_path(
            item.media_root
                .as_deref()
                .unwrap_or(&self.data_dir.join("scmod")),
            media,
        )
    }
    pub fn open_media(&self, path: &Path) -> Result<(), String> {
        let root = self
            .data_dir
            .join("scmod")
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let path = path.canonicalize().map_err(|e| e.to_string())?;
        if !path.starts_with(root) {
            return Err("Image is outside the content library".into());
        }
        platform::open_path(&path)
    }
    pub fn content_text<'a>(&self, values: &'a BTreeMap<String, String>) -> &'a str {
        dawn_sdk::localized(values, &self.settings.locale)
    }
    pub fn launch(&mut self, box_id: Option<u64>) -> Result<u32, String> {
        let result = self.execute_launch(box_id);
        self.record_launch_result(result)
    }
    pub fn record_launch_result(
        &mut self,
        result: Result<StartedGame, String>,
    ) -> Result<u32, String> {
        let instance = self.active_instance().map(|i| i.name.clone());
        self.record_launch_result_for_instance(result, instance)
    }
    pub fn record_launch_result_for_instance(
        &mut self,
        result: Result<StartedGame, String>,
        instance: Option<String>,
    ) -> Result<u32, String> {
        match result {
            Ok(started) => {
                self.status = if self.settings.locale == "en-US" {
                    format!("Game process started · PID {}", started.pid)
                } else {
                    format!("已创建游戏进程 · PID {}", started.pid)
                };
                self.notify_event_for_instance(
                    NotificationCategory::Game,
                    ToastLevel::Success,
                    "游戏进程已启动",
                    self.status.clone(),
                    instance,
                );
                Ok(started.pid)
            }
            Err(error) => {
                self.status = error.clone();
                self.notify_event_for_instance(
                    NotificationCategory::Game,
                    ToastLevel::Error,
                    "启动游戏失败",
                    error.clone(),
                    instance,
                );
                Err(error)
            }
        }
    }
    pub fn execute_launch(&self, box_id: Option<u64>) -> Result<StartedGame, String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        let game = self.game().ok_or("未找到游戏主程序，请检查游戏根目录。")?;
        let stock = game
            .exe
            .as_deref()
            .ok_or("未找到游戏主程序，请检查游戏根目录。")?;
        let environment = if let Some(box_id) = box_id {
            let matches: Vec<_> = self
                .scan
                .saves
                .iter()
                .flat_map(|r| {
                    r.cities
                        .iter()
                        .filter(move |c| c.box_id == Some(box_id))
                        .map(move |c| (r, c))
                })
                .collect();
            if matches.len() != 1 {
                return Err("无法唯一定位城市存档，请刷新存档列表。".into());
            }
            let (region, city) = matches[0];
            dawn_sdk::read_city_launch_environment(
                Path::new(&region.path),
                city.uid.ok_or("City UID missing")? as u64,
                box_id,
            )?
        } else {
            None
        };
        let map_environments: Vec<u32> = self
            .library
            .iter()
            .chain(self.presentations.iter().map(|p| &p.package))
            .filter(|p| {
                self.installed
                    .iter()
                    .any(|m| super::catalog::package_matches(m, p))
            })
            .filter_map(|p| p.extensions.get("org.openscp.map-runtime"))
            .flat_map(|value| {
                // Existing archives used one object; newer SDK manifests can declare a list.
                value
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_else(|| std::slice::from_ref(value))
            })
            .filter_map(|value| {
                value
                    .get("environment")?
                    .as_u64()
                    .and_then(|v| u32::try_from(v).ok())
            })
            .collect();
        let executable = dawn_sdk::select_launch_executable(
            Path::new(&game.data_dir),
            Path::new(stock),
            environment,
            &map_environments,
        )?;
        let pid = dawn_sdk::launch_game(&executable, box_id)?;
        Ok(StartedGame { pid, executable })
    }
    pub fn install_scmod(&mut self, hash: &str) -> Result<(), String> {
        self.install_scmod_with_options(hash, false)
    }
    pub fn install_scmod_with_options(
        &mut self,
        hash: &str,
        allow_unverified_dependencies: bool,
    ) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        if platform::game_running() {
            return Err("Close SimCity before installing content.".into());
        }
        // Rebuild the plan from the verified archive, never from cached JSON.
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Invalid archive identity".into());
        }
        let library = self.data_dir.join("scmod");
        let package =
            dawn_sdk::import_archive(&library.join(hash).join("content.scmod"), &library)?;
        if package.archive_hash != hash {
            return Err("Cached archive changed".into());
        }
        if !package.has_save_payloads && package.files.is_empty() {
            return Err("No installable payloads".into());
        }
        for file in &package.files {
            dawn_sdk::install_name(&file.digest, &file.naming)?;
        }
        let game = self.game().cloned().ok_or("Game folder not found")?;
        if !package.platforms.iter().any(|p| p == "windows-x86") {
            return Err("Package does not support Windows x86".into());
        }
        if package.products.iter().any(|p| !game.products.contains(p)) {
            return Err("A required game product is missing".into());
        }
        let root = PathBuf::from(&game.root)
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let target = PathBuf::from(&game.data_dir)
            .canonicalize()
            .map_err(|e| e.to_string())?;
        if !target.starts_with(&root) || target == root {
            return Err("Invalid SimCityData directory".into());
        }
        let existing = if root.join(dawn_scp::SCP_DIR).exists() {
            Some(dawn_scp::read(&root).map_err(|e| e.to_string())?)
        } else {
            None
        };
        let mut installed = existing
            .as_ref()
            .map(|r| r.installed.clone())
            .unwrap_or_default();
        if installed.iter().any(|m| m.id == package.id) {
            return Err(
                "This mod is already installed. Updating installed SCMODs is not supported yet."
                    .into(),
            );
        }
        let mut unverified = Vec::new();
        for dependency in &package.requires {
            if let Some(version) = dawn_sdk::installer_capability_version(&dependency.id) {
                if !dawn_sdk::matches_version(&dependency.version, version) {
                    return Err(format!(
                        "Unsupported installer capability version: {} {}",
                        dependency.id, dependency.version
                    ));
                }
                continue;
            }
            let record = installed.iter().find(|m| m.id == dependency.id);
            let reason = match record {
                None => {
                    if self.settings.locale == "en-US" {
                        "not registered with Dawn; existing unregistered files cannot be identified"
                    } else {
                        "Dawn 未登记此依赖，无法识别已有未登记文件"
                    }
                }
                Some(module)
                    if !dawn_sdk::matches_version(&dependency.version, &module.version) =>
                {
                    if self.settings.locale == "en-US" {
                        "registered version does not match"
                    } else {
                        "已登记版本不符合声明范围"
                    }
                }
                Some(module)
                    if module.files.is_empty()
                        || !module.files.iter().all(|file| {
                            root.join(&file.install_path)
                                .canonicalize()
                                .is_ok_and(|path| {
                                    path.starts_with(&root)
                                        && dawn_sdk::hash_file(&path)
                                            .is_ok_and(|hash| hash == file.sha256)
                                })
                        }) =>
                {
                    if self.settings.locale == "en-US" {
                        "registered files are missing or differ from their recorded hashes"
                    } else {
                        "已登记文件缺失或哈希不一致"
                    }
                }
                Some(_) => continue,
            };
            unverified.push(format!(
                "{} {}: {}",
                dependency.id, dependency.version, reason
            ));
        }
        if !unverified.is_empty() && !allow_unverified_dependencies {
            let heading = if self.settings.locale == "en-US" {
                "dependency_unverified: Dawn paused installation because declared mod dependencies or installer capabilities could not be verified. This is not an SDK compatibility verdict. Details follow."
            } else {
                "dependency_unverified: Dawn 暂停安装：清单声明的 Mod 依赖或安装器能力尚未核实。这不是 SDK 对地图可用性的判定。具体原因如下。"
            };
            return Err(format!("{heading}\n{}", unverified.join("\n")));
        }
        for other in &installed {
            if package
                .conflicts
                .iter()
                .any(|d| d.id == other.id && dawn_sdk::matches_version(&d.version, &other.version))
                || other.dependencies.conflicts.iter().any(|d| {
                    d.id == package.id && dawn_sdk::matches_version(&d.version, &package.version)
                })
            {
                return Err(format!("Declared conflict: {}", other.id));
            }
        }
        let now = platform::format::now_ms();
        let mut playsets = existing
            .as_ref()
            .map(|r| r.playsets.clone())
            .unwrap_or_default();
        let active = existing
            .as_ref()
            .and_then(|r| r.manifest.active_playset.clone())
            .unwrap_or_else(|| "default".into());
        if !playsets.iter().any(|p| p.id == active) {
            playsets.push(dawn_scp::Playset {
                id: active.clone(),
                name: self.playset.name.clone(),
                active: true,
                updated_at_ms: now,
                package_set_hash: dawn_scp::empty_package_set_hash(),
                members: vec![],
            });
        }
        let requirements = |values: &[dawn_sdk::Requirement]| {
            values
                .iter()
                .filter(|d| dawn_sdk::installer_capability_version(&d.id).is_none())
                .map(|d| dawn_scp::ScpDependency {
                    id: d.id.clone(),
                    version: d.version.clone(),
                })
                .collect()
        };
        let native_names = dawn_sdk::native_install_names(&package, &library)?;
        let mut files = Vec::new();
        for payload in &package.files {
            let name = native_names
                .get(&payload.path)
                .ok_or("Cached payload plan changed")?
                .clone();
            let path = target.join(&name);
            if path.exists()
                || files
                    .iter()
                    .any(|f: &dawn_scp::ScpFile| f.install_name == name)
            {
                return Err(format!("Target already exists or is duplicated: {name}"));
            }
            files.push(dawn_scp::ScpFile {
                release_path: payload.path.clone(),
                install_name: name,
                install_path: relative_install_path(&root, &path)?,
                sha256: payload.digest.clone(),
                size: payload.size,
                kind: "dbpf-package".into(),
                role: payload.role.clone(),
            });
        }
        installed.push(dawn_scp::InstalledMod {
            id: package.id.clone(),
            version: package.version.clone(),
            origin: dawn_scp::ModOrigin::Scmod,
            name: package.name.clone(),
            content_kinds: package.kinds.clone(),
            dependencies: dawn_scp::ScpDependencies {
                requires: requirements(&package.requires),
                optional: requirements(&package.optional),
                conflicts: requirements(&package.conflicts),
            },
            files: files.clone(),
            playsets: vec![active.clone()],
        });
        let pos = playsets
            .iter()
            .position(|p| p.id == active)
            .ok_or("Active collection missing")?;
        playsets[pos].members.push(dawn_scp::PlaysetMember {
            mod_id: package.id.clone(),
            version: package.version.clone(),
            enabled: true,
            install_paths: files.iter().map(|f| f.install_path.clone()).collect(),
            dependencies_ok: Some(unverified.is_empty()),
        });
        playsets[pos].updated_at_ms = now;
        refresh_package_hashes(&mut playsets, &installed);
        let snapshot = dawn_scp::ScpSnapshot {
            generated_at_ms: now,
            game: dawn_scp::ScpGame {
                id: "simcity-2013".into(),
                data_dir: relative_data_dir(&root, &game),
                build_id: existing
                    .as_ref()
                    .and_then(|r| r.manifest.game.build_id.clone()),
                products: game.products.clone(),
            },
            active_playset: Some(active),
            package_set_hash: playsets[pos].package_set_hash.clone(),
            installed,
            playsets,
        };
        let staging = target.join(format!(".dawn-scmod-{}-{now}", std::process::id()));
        fs::create_dir(&staging).map_err(|e| e.to_string())?;
        let result: Result<(), String> = (|| {
            if platform::game_running() {
                return Err("Game started during installation".into());
            }
            let targets = dawn_sdk::InstallTargets {
                game_data: target.clone(),
                saves: PathBuf::from(&self.scan.save_root),
                updates: Default::default(),
            };
            let plan = dawn_sdk::prepare_archive(
                &library.join(hash).join("content.scmod"),
                &targets,
                &staging,
                &Default::default(),
                &Default::default(),
            )?;
            if plan.archive_sha256 != hash {
                return Err("Cached archive changed".into());
            }
            dawn_sdk::install_archive(&plan, &staging, |_| {
                if package.files.is_empty() {
                    Ok(())
                } else {
                    dawn_scp::write(&root, &snapshot)
                        .map(|_| ())
                        .map_err(|e| e.to_string())
                }
            })
        })();
        // Only the unique staging child created by this invocation is removed.
        let _ = fs::remove_dir_all(&staging);
        result?;
        self.refresh();
        Ok(())
    }
}

/// Publish without replacing any existing file, then commit the inventory.
/// Rollback only removes paths published by this transaction.
#[cfg(test)]
fn publish_staged(
    staging: &Path,
    target: &Path,
    files: &[dawn_scp::ScpFile],
    commit: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let mut published = Vec::new();
    let result = (|| {
        for file in files {
            let destination = target.join(&file.install_name);
            fs::hard_link(
                staging.join(format!("{}.package", file.sha256)),
                &destination,
            )
            .map_err(|e| e.to_string())?;
            published.push(destination.clone());
            if dawn_sdk::hash_file(&destination)? != file.sha256 {
                return Err("Installed package readback failed".into());
            }
        }
        commit()
    })();
    if let Err(error) = result {
        let mut failed = Vec::new();
        for path in published {
            if let Err(e) = fs::remove_file(&path) {
                failed.push(format!("{}: {e}", path.display()));
            }
        }
        if !failed.is_empty() {
            return Err(format!("{error}; rollback failed: {}", failed.join("; ")));
        }
        return Err(error);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_map_scmod_installs_through_the_normal_dawn_entry_and_registers_only_bundled_files() {
        let Some(source) = std::env::var_os("OPENSCP_MAP_SOURCE_DIR").map(PathBuf::from) else {
            return;
        };
        let Some(archive) = std::env::var_os("OPENSCP_MAP_SCMOD").map(PathBuf::from) else {
            return;
        };
        let root = PathBuf::from(std::env::var_os("TMP").unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tmp")
                .into_os_string()
        }))
        .join("dawn-scmod-entry-tests")
        .join(format!(
            "dawn-entry-{}-{}",
            std::process::id(),
            platform::format::now_ms()
        ));
        let game = root.join("game");
        let target = game.join("SimCityData");
        let saves = root.join("saves");
        let data_dir = root.join("data");
        fs::create_dir_all(&target).unwrap();
        fs::create_dir_all(game.join("SimCity")).unwrap();
        fs::create_dir_all(&saves).unwrap();
        fs::create_dir_all(&data_dir).unwrap();
        let stock = std::env::var_os("OPENSCP_STOCK_EXE")
            .map(PathBuf::from)
            .expect("stock executable fixture");
        let stock_bytes = fs::read(stock).unwrap();
        fs::write(game.join("SimCity/SimCity.exe"), &stock_bytes).unwrap();
        for (name, old) in [
            (
                "000_LauncherTweak.package",
                "000_LauncherTweak-c5069eb6.package",
            ),
            (
                "openscp-panel-runtime-v1.package",
                "openscp-panel-runtime-v1-037c514d.package",
            ),
        ] {
            fs::copy(
                source.parent().unwrap().join("archive").join(old),
                target.join(name),
            )
            .unwrap();
        }
        let settings = Settings {
            instances: vec![GameInstance {
                id: "test".into(),
                name: "Test".into(),
                game_root: game.to_string_lossy().into(),
                save_root: saves.to_string_lossy().into(),
                version_label: String::new(),
                icon: 0,
                custom_icon: None,
            }],
            active_instance: Some("test".into()),
            ..Default::default()
        };
        let scan = instances::scan_selected(&settings);
        let (scp, native_mods, installed) = read_scp(&scan);
        let (playsets, playset) = playsets::load_selected(&scan);
        let settings_path = data_dir.join("settings.json");
        let mut state = DawnState {
            page: Page::Mods,
            theme: Theme::resolve(settings.look, settings.accent),
            settings,
            scan,
            notifications: NotificationCenter::load(&data_dir),
            data_dir: data_dir.clone(),
            settings_path: settings_path.clone(),
            sdk: Sdk,
            status: String::new(),
            playset,
            playsets,
            scp,
            native_mods,
            installed,
            library: vec![],
            presentations: vec![],
            toast: None,
            store: SettingsStore::new(settings_path),
        };
        let package = dawn_sdk::import_archive(&archive, &data_dir.join("scmod")).unwrap();
        assert!(
            package
                .requires
                .iter()
                .all(|r| installer_capability_supported(&r.id, &r.version))
        );
        state.install_scmod(&package.archive_hash).unwrap();
        let record = dawn_scp::read(&game).unwrap();
        let module = record
            .installed
            .iter()
            .find(|m| m.id == package.id)
            .unwrap();
        assert_eq!(module.files.len(), package.files.len());
        assert!(module.dependencies.requires.is_empty());
        for file in &module.files {
            assert_eq!(
                dawn_sdk::hash_file(&game.join(&file.install_path)).unwrap(),
                file.sha256
            );
        }
        assert!(game.join(".openscp-map-runtime.json").is_file());
        let executable =
            dawn_sdk::effective_executable(&target, Some(&game.join("SimCity/SimCity.exe")))
                .unwrap();
        assert_eq!(
            executable.file_name().unwrap(),
            "SimCity-HalfCoast-8192-Frontage.exe"
        );
        assert_eq!(
            fs::read(game.join("SimCity/SimCity.exe")).unwrap(),
            stock_bytes
        );
    }

    #[test]
    fn registry_sdk_future_and_legacy_filter_install_names_match_host_inventory() {
        let Some(archives) = std::env::var_os("OPENSCP_COMPAT_SCMODS") else {
            return;
        };
        let archives: Vec<PathBuf> =
            serde_json::from_slice(archives.to_string_lossy().as_bytes()).unwrap();
        for archive in archives {
            let root = PathBuf::from(std::env::var_os("TMP").unwrap()).join(format!(
                "dawn-sdk-normal-entry-{}-{}",
                std::process::id(),
                platform::format::now_ms()
            ));
            let game = root.join("game");
            let target = game.join("SimCityData");
            let saves = root.join("saves");
            let data_dir = root.join("data");
            fs::create_dir_all(&target).unwrap();
            fs::create_dir_all(game.join("SimCity")).unwrap();
            fs::create_dir_all(&saves).unwrap();
            fs::create_dir_all(&data_dir).unwrap();
            fs::copy(
                std::env::var_os("OPENSCP_STOCK_EXE").unwrap(),
                game.join("SimCity/SimCity.exe"),
            )
            .unwrap();
            let settings = Settings {
                instances: vec![GameInstance {
                    id: "test".into(),
                    name: "Test".into(),
                    game_root: game.to_string_lossy().into(),
                    save_root: saves.to_string_lossy().into(),
                    version_label: String::new(),
                    icon: 0,
                    custom_icon: None,
                }],
                active_instance: Some("test".into()),
                ..Default::default()
            };
            let scan = instances::scan_selected(&settings);
            let (scp, native_mods, installed) = read_scp(&scan);
            let (playsets, playset) = playsets::load_selected(&scan);
            let settings_path = data_dir.join("settings.json");
            let mut state = DawnState {
                page: Page::Mods,
                theme: Theme::resolve(settings.look, settings.accent),
                settings,
                scan,
                notifications: NotificationCenter::load(&data_dir),
                data_dir: data_dir.clone(),
                settings_path: settings_path.clone(),
                sdk: Sdk,
                status: String::new(),
                playset,
                playsets,
                scp,
                native_mods,
                installed,
                library: vec![],
                presentations: vec![],
                toast: None,
                store: SettingsStore::new(settings_path),
            };

            let package = dawn_sdk::import_archive(&archive, &data_dir.join("scmod")).unwrap();
            state
                .install_scmod_with_options(&package.archive_hash, true)
                .unwrap();
            let record = dawn_scp::read(&game).unwrap();
            let module = record
                .installed
                .iter()
                .find(|m| m.id == package.id)
                .unwrap();
            assert_eq!(module.files.len(), package.files.len());
            for file in &module.files {
                assert!(file.install_name.starts_with("000_"));
                assert_eq!(
                    dawn_sdk::hash_file(&game.join(&file.install_path)).unwrap(),
                    file.sha256
                );
            }
        }
    }
    #[test]
    fn deployment_rolls_back_on_commit_failure_and_never_overwrites_existing_content() {
        let root = PathBuf::from(std::env::var_os("TMP").unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tmp")
                .into_os_string()
        }))
        .join("dawn-deployment-tests")
        .join(format!(
            "{}-{}",
            std::process::id(),
            platform::format::now_ms()
        ));
        let stage = root.join("stage");
        let target = root.join("game/SimCityData");
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir_all(&target).unwrap();
        let source = stage.join("source");
        fs::write(&source, b"synthetic package").unwrap();
        let hash = dawn_sdk::hash_file(&source).unwrap();
        fs::rename(&source, stage.join(format!("{hash}.package"))).unwrap();
        let file = dawn_scp::ScpFile {
            release_path: "fixture".into(),
            install_name: "OpenSCP_fixture.package".into(),
            install_path: "SimCityData/OpenSCP_fixture.package".into(),
            sha256: hash,
            size: 17,
            kind: "dbpf-package".into(),
            role: "fixture".into(),
        };
        let files = vec![file];
        assert!(
            publish_staged(&stage, &target, &files, || Err(
                "injected inventory failure".into()
            ))
            .is_err()
        );
        assert_eq!(fs::read_dir(&target).unwrap().count(), 0);
        let destination = target.join(&files[0].install_name);
        fs::write(&destination, b"unmanaged content").unwrap();
        let mut committed = false;
        assert!(
            publish_staged(&stage, &target, &files, || {
                committed = true;
                Ok(())
            })
            .is_err()
        );
        assert!(!committed);
        assert_eq!(fs::read(&destination).unwrap(), b"unmanaged content");
        fs::remove_file(&destination).unwrap();
        publish_staged(&stage, &target, &files, || Ok(())).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"synthetic package");
    }
}
