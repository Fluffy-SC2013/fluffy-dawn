use super::*;

/// These declarations request installer adapters, not separately installed mods.
pub fn installer_capability(id: &str) -> Option<&'static str> {
    match id {
        "org.openscp.bundled-runtime" => Some("预编译运行环境"),
        "org.openscp.native-8k" => Some("原生 8K 适配"),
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
        self.restore_imported_mod(&id);
        self.library = dawn_sdk::load_library(&self.data_dir.join("scmod"));
        Ok(id)
    }
    fn content_scope(&self) -> String {
        self.game()
            .map(|g| {
                PathBuf::from(&g.root)
                    .canonicalize()
                    .unwrap_or_else(|_| PathBuf::from(&g.root))
                    .to_string_lossy()
                    .replace('\\', "/")
                    .to_lowercase()
            })
            .unwrap_or_default()
    }
    pub fn restore_imported_mod(&mut self, id: &str) {
        let scope = self.content_scope();
        if let Some(hidden) = self.settings.dismissed_mods.get_mut(&scope) {
            hidden.remove(id);
        }
        self.persist_settings();
    }
    pub fn content_catalog(&self) -> Vec<catalog::ContentItem> {
        let hidden = self.settings.dismissed_mods.get(&self.content_scope());
        let library: Vec<_> = self
            .library
            .iter()
            .filter(|p| {
                !hidden.is_some_and(|ids| ids.contains(&p.id))
                    || self.installed.iter().any(|m| m.id == p.id)
            })
            .cloned()
            .collect();
        catalog::with_presentations(
            &self.scan,
            &self.installed,
            &library,
            &self.presentations,
            &self.settings.locale,
        )
    }
    pub(super) fn dismiss_uninstalled_mod(&mut self, id: &str) {
        let scope = self.content_scope();
        self.settings
            .dismissed_mods
            .entry(scope)
            .or_default()
            .insert(id.into());
        self.persist_settings();
    }
    pub fn remove_uninstalled_content(&mut self, id: &str) -> Result<(), String> {
        if self.installed.iter().any(|m| m.id == id)
            || self.library.iter().filter(|p| p.id == id).any(|p| {
                self.game().is_some_and(|game| {
                    dawn_sdk::sdk_archive_installed(Path::new(&game.data_dir), id, &p.archive_hash)
                })
            })
        {
            return Err("该内容已安装，请使用卸载操作".into());
        }
        if !self.library.iter().any(|p| p.id == id) {
            return Err("未找到该内容，请重新扫描".into());
        }
        let mut settings = self.settings.clone();
        settings
            .dismissed_mods
            .entry(self.content_scope())
            .or_default()
            .insert(id.into());
        self.store.save(&settings)?;
        self.settings = settings;
        self.set_toast(
            ToastLevel::Success,
            "内容已移除",
            "已从当前实例的内容列表移除，可重新导入安装。",
        );
        Ok(())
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
    pub fn launch_requires_elevation(&self) -> Result<bool, String> {
        let stock = self
            .game()
            .and_then(|g| g.exe.as_deref())
            .ok_or("Game executable missing")?;
        #[cfg(windows)]
        return platform::launcher::is_1911(Path::new(stock)).map(|offline| !offline);
        #[cfg(not(windows))]
        {
            let _ = stock;
            Ok(false)
        }
    }
    pub fn execute_launch(&self, box_id: Option<u64>) -> Result<StartedGame, String> {
        self.execute_launch_authorized(box_id, false)
    }
    pub fn execute_launch_authorized(
        &self,
        box_id: Option<u64>,
        authorized: bool,
    ) -> Result<StartedGame, String> {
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
            dawn_sdk::read_scoped_city_environment(
                &self.selected_save_context()?,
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
        #[cfg(windows)]
        let elevated = !platform::launcher::is_1911(Path::new(stock))?;
        #[cfg(not(windows))]
        let elevated = false;
        if elevated && !authorized {
            return Err("Game launch requires confirmation in Dawn".into());
        }
        let pid = if let Some(box_id) = box_id {
            let context = self.selected_save_context()?;
            let (region, city) = self
                .scan
                .saves
                .iter()
                .find_map(|r| {
                    r.cities
                        .iter()
                        .find(|c| c.box_id == Some(box_id))
                        .map(|c| (r, c))
                })
                .ok_or("城市不属于当前存档身份")?;
            let handle = dawn_sdk::scoped_city(
                &context,
                Path::new(&region.path),
                city.uid.ok_or("城市槽位不存在")? as u64,
            )?;
            let plan = context
                .launch_city(&handle, Default::default())
                .map_err(|e| format!("{}: {e}", e.code()))?;
            #[cfg(windows)]
            if elevated {
                let args = plan
                    .args()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect::<Vec<_>>();
                let pid = platform::launcher::elevate(&executable, &args)?;
                return Ok(StartedGame { pid, executable });
            }
            let mut command = std::process::Command::new(&executable);
            command
                .current_dir(executable.parent().ok_or("Missing executable directory")?)
                .args(plan.args());
            let mut child = command.spawn().map_err(|e| e.to_string())?;
            let pid = child.id();
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            pid
        } else {
            #[cfg(windows)]
            if elevated {
                let args = dawn_sdk::launch_arguments(Path::new(stock), None)?;
                let pid = platform::launcher::elevate(&executable, &args)?;
                return Ok(StartedGame { pid, executable });
            }
            dawn_sdk::launch_game(&executable, None)?
        };
        Ok(StartedGame { pid, executable })
    }
    pub fn install_scmod(&mut self, hash: &str) -> Result<(), String> {
        self.install_scmod_with_options(hash, false).map(|_| ())
    }
    pub fn install_scmod_with_options(
        &mut self,
        hash: &str,
        allow_unverified_dependencies: bool,
    ) -> Result<dawn_sdk::ModInstallEvent, String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        self.ensure_selected_game_stopped()?;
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
        let previous = installed.iter().find(|m| m.id == package.id).cloned();
        if previous
            .as_ref()
            .is_some_and(|m| m.origin != dawn_scp::ModOrigin::Scmod)
        {
            return Err("同名记录不是 SCMOD，无法更新".into());
        }
        if previous.is_some() && !dawn_sdk::installed_receipt(&target, &package.id).is_file() {
            return Err("缺少 SDK 安装记录，无法安全更新，请先卸载再安装".into());
        }
        installed.retain(|m| m.id != package.id);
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
            if (path.exists()
                && !installed.iter().any(|m| {
                    m.files
                        .iter()
                        .any(|f| root.join(&f.install_path) == path && f.sha256 == payload.digest)
                })
                && !previous
                    .as_ref()
                    .is_some_and(|m| m.files.iter().any(|f| root.join(&f.install_path) == path)))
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
        let runtime_files = runtime_references(
            &package,
            &root,
            existing.as_ref().map_or(&[], |r| &r.installed),
        );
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
            runtime_files,
            playsets: previous
                .as_ref()
                .map(|m| m.playsets.clone())
                .unwrap_or_else(|| vec![active.clone()]),
        });
        let pos = playsets
            .iter()
            .position(|p| p.id == active)
            .ok_or("Active collection missing")?;
        if previous.is_some() {
            for playset in &mut playsets {
                for member in &mut playset.members {
                    if member.mod_id == package.id {
                        member.version = package.version.clone();
                        member.install_paths =
                            files.iter().map(|f| f.install_path.clone()).collect();
                        member.dependencies_ok = Some(unverified.is_empty());
                        playset.updated_at_ms = now;
                    }
                }
            }
        } else {
            playsets[pos].members.push(dawn_scp::PlaysetMember {
                mod_id: package.id.clone(),
                version: package.version.clone(),
                enabled: true,
                install_paths: files.iter().map(|f| f.install_path.clone()).collect(),
                dependencies_ok: Some(unverified.is_empty()),
            });
            playsets[pos].updated_at_ms = now;
        }
        refresh_package_hashes(&mut playsets, &installed);
        let mut snapshot = dawn_scp::ScpSnapshot {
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
        let result: Result<dawn_sdk::ModInstallEvent, String> = (|| {
            self.ensure_selected_game_stopped()?;
            if package.has_save_payloads {
                let context = self.selected_save_context()?;
                let plan = context
                    .prepare_install(
                        &library.join(hash).join("content.scmod"),
                        &staging,
                        Default::default(),
                        &Default::default(),
                        &Default::default(),
                    )
                    .map_err(|e| format!("{}: {e}", e.code()))?;
                if plan.archive_sha256() != hash {
                    return Err("Cached archive changed".into());
                }
                let event = plan
                    .install_with_event(|event, _| {
                        if !package.files.is_empty() {
                            sync_runtime_refs(&root, &mut snapshot.installed, &package.id)?;
                            dawn_scp::write(&root, &snapshot).map_err(|e| e.to_string())?;
                        }
                        serde_json::to_value(event).map_err(|e| e.to_string())
                    })
                    .map_err(|e| format!("{}: {e}", e.code()))?;
                return serde_json::from_value(event).map_err(|e| e.to_string());
            }
            let targets = dawn_sdk::InstallTargets {
                game_data: target.clone(),
                saves: PathBuf::from(&self.scan.save_root),
                updates: Default::default(),
            };
            let providers = dawn_sdk::provider_archives(&package, &self.library, &library);
            let plan = dawn_sdk::prepare_archive_with_providers(
                &library.join(hash).join("content.scmod"),
                &targets,
                &staging,
                &Default::default(),
                &Default::default(),
                &providers,
            )?;
            if plan.archive_sha256 != hash {
                return Err("Cached archive changed".into());
            }
            dawn_sdk::install_archive_with_event(&plan, &staging, |event, _| {
                if package.files.is_empty() && previous.is_none() {
                    Ok(event.clone())
                } else {
                    sync_runtime_refs(&root, &mut snapshot.installed, &package.id)?;
                    dawn_scp::write(&root, &snapshot)
                        .map(|_| event.clone())
                        .map_err(|e| e.to_string())
                }
            })
        })();
        // Only the unique staging child created by this invocation is removed.
        let _ = fs::remove_dir_all(&staging);
        let event = result?;
        self.restore_imported_mod(&package.id);
        self.refresh();
        Ok(event)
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
    fn bundled_runtime_supports_1_1_requirements() {
        let id = "org.openscp.bundled-runtime";
        assert!(installer_capability_supported(id, ">=1.1.0 <2.0.0"));
        assert!(!installer_capability_supported(id, ">=2.0.0"));
    }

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
                save_identity: None,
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
                    save_identity: None,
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
            assert!(state.remove_uninstalled_content(&package.id).is_err());
            let before = dawn_scp::read(&game).unwrap();
            let event = state
                .install_scmod_with_options(&package.archive_hash, true)
                .unwrap();
            assert!(matches!(event.change, dawn_sdk::ModChange::Unchanged));
            assert_eq!(
                before.playsets[0].members.len(),
                dawn_scp::read(&game).unwrap().playsets[0].members.len()
            );
            let package = if let Some(update) = std::env::var_os("OPENSCP_UPDATE_SCMOD") {
                let mut snapshot = dawn_scp::read(&game).unwrap();
                snapshot.playsets[0].members[0].enabled = false;
                let inventory = dawn_scp::ScpSnapshot {
                    generated_at_ms: 0,
                    game: snapshot.manifest.game,
                    active_playset: snapshot.manifest.active_playset,
                    package_set_hash: snapshot.manifest.package_set_hash,
                    installed: snapshot.installed,
                    playsets: snapshot.playsets,
                };
                dawn_scp::write(&game, &inventory).unwrap();
                let update =
                    dawn_sdk::import_archive(Path::new(&update), &data_dir.join("scmod")).unwrap();
                let event = state
                    .install_scmod_with_options(&update.archive_hash, true)
                    .unwrap();
                assert!(matches!(event.change, dawn_sdk::ModChange::Update { .. }));
                let after = dawn_scp::read(&game).unwrap();
                assert_eq!(
                    after.installed.iter().filter(|m| m.id == update.id).count(),
                    1
                );
                assert!(!after.playsets[0].members[0].enabled);
                assert_eq!(after.playsets[0].members.len(), 1);
                update
            } else {
                package
            };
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
            let files = module.files.clone();
            state.uninstall_mod(&package.id).unwrap();
            assert_eq!(state.toast.as_ref().unwrap().title, "Mod 已卸载");
            assert!(!state.content_catalog().iter().any(|i| i.id == package.id));
            state.settings = state.store.load();
            state.refresh();
            assert!(!state.content_catalog().iter().any(|i| i.id == package.id));
            state.restore_imported_mod(&package.id);
            state.remove_uninstalled_content(&package.id).unwrap();
            assert_eq!(state.toast.as_ref().unwrap().title, "内容已移除");
            assert!(!state.content_catalog().iter().any(|i| i.id == package.id));
            state.settings = state.store.load();
            assert!(!state.content_catalog().iter().any(|i| i.id == package.id));
            assert!(
                data_dir
                    .join("scmod")
                    .join(&package.archive_hash)
                    .join("content.scmod")
                    .is_file()
            );
            state.restore_imported_mod(&package.id);
            assert_eq!(
                state
                    .content_catalog()
                    .iter()
                    .filter(|i| i.id == package.id)
                    .count(),
                1
            );
            let removed = dawn_scp::read(&game).unwrap();
            assert!(!removed.installed.iter().any(|m| m.id == package.id));
            assert!(
                removed
                    .playsets
                    .iter()
                    .all(|p| p.members.iter().all(|m| m.mod_id != package.id))
            );
            assert!(files.iter().all(|f| !game.join(&f.install_path).exists()));
            assert!(!dawn_sdk::sdk_archive_installed(
                &target,
                &package.id,
                &package.archive_hash
            ));
            assert!(
                data_dir
                    .join("scmod")
                    .join(&package.archive_hash)
                    .join("content.scmod")
                    .is_file()
            );

            state
                .install_scmod_with_options(&package.archive_hash, true)
                .unwrap();
            assert!(files.iter().all(|f| game.join(&f.install_path).is_file()));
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

// The SDK may merge a card into an existing provider. Synchronize the actual
// committed bytes for all owners inside the SDK rollback boundary.
fn sync_runtime_refs(
    root: &Path,
    installed: &mut [dawn_scp::InstalledMod],
    id: &str,
) -> Result<(), String> {
    let Some(current) = installed.iter().find(|m| m.id == id) else {
        return Ok(());
    };
    let mut hashes = std::collections::BTreeMap::new();
    for file in &current.runtime_files {
        let path = root.join(&file.install_path);
        if path.is_file() {
            hashes.insert(file.install_path.clone(), dawn_sdk::hash_file(&path)?);
        }
    }
    for module in installed {
        if module.id == id {
            module
                .runtime_files
                .retain(|f| hashes.contains_key(&f.install_path));
        }
        for file in &mut module.runtime_files {
            if let Some(hash) = hashes.get(&file.install_path) {
                file.sha256.clone_from(hash);
            }
        }
    }
    Ok(())
}

/// Resolve references independently of which archive supplied the provider.
/// The SDK commit callback fills in the deployed hashes before publication.
fn runtime_references(
    package: &dawn_sdk::ImportedMod,
    root: &Path,
    installed: &[dawn_scp::InstalledMod],
) -> Vec<dawn_scp::ScpFile> {
    dawn_sdk::PROVIDERS
        .iter()
        .filter_map(|&(id, path)| {
            let requested = package.requires.iter().any(|dep| dep.id == id)
                || (id == "org.openscp.native-8k" && package.extensions.contains_key(id));
            if !requested {
                return None;
            }
            let existing = installed
                .iter()
                .flat_map(|m| &m.runtime_files)
                .find(|file| file.install_path == path);
            // Pre-existing files owned outside Dawn remain external across reinstalls.
            let external = root.join(path).exists()
                && existing.is_none_or(|file| file.role == "external-runtime");
            let name = path.rsplit('/').next()?;
            Some(dawn_scp::ScpFile {
                release_path: format!("payload/runtime/{name}"),
                install_name: name.into(),
                install_path: path.into(),
                sha256: String::new(),
                size: 0,
                kind: "bundled-runtime".into(),
                role: if external {
                    "external-runtime"
                } else {
                    "shared-runtime"
                }
                .into(),
            })
        })
        .collect()
}

#[cfg(test)]
mod runtime_lifecycle_tests {
    use super::*;
    #[test]
    fn shared_runtime_uninstall_preserves_other_owner_then_removes_last_reference() {
        let root = std::env::temp_dir().join(format!(
            "dawn-runtime-{}-{}",
            std::process::id(),
            platform::format::now_ms()
        ));
        let game = root.join("game");
        let data = game.join("SimCityData");
        let saves = root.join("saves");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&saves).unwrap();
        let runtime = data.join("openscp-panel-runtime-v1.package");
        fs::write(&runtime, b"synthetic runtime").unwrap();
        let hash = dawn_sdk::hash_file(&runtime).unwrap();
        let package: dawn_sdk::ImportedMod=serde_json::from_value(serde_json::json!({
            "id":"org.dawn.a","version":"1.0.0","name":{},"kinds":["building"],"archive_hash":"a".repeat(64),
            "files":[],"presentation":{"description":{},"authors":[],"license":null,"avatar":null,"gallery":[]},"requires":[],"optional":[],"conflicts":[],"platforms":["windows-x86"],
            "build_ids":[],"products":[],"has_save_payloads":false,
            "extensions":{"org.openscp.bundled-runtime":{"version":1,"runtime":null,
                "ui":[{"name":"openscp-panel-runtime-v1.package","sha256":hash,"candidate":"payload/runtime/panel"}]}}
        })).unwrap();
        assert!(runtime_references(&package, &game, &[]).is_empty());
        let mut package = package;
        package.requires.push(dawn_sdk::Requirement {
            id: "org.openscp.panel-runtime".into(),
            version: ">=1.0.0 <2.0.0".into(),
        });
        package.extensions.clear();
        let mut refs = runtime_references(&package, &game, &[]);
        assert_eq!(refs[0].role, "external-runtime");
        refs[0].role = "shared-runtime".into();
        refs[0].sha256 = hash;
        let exe = game.join("SimCity/SimCity-HalfCoast-8192-Frontage.exe");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, b"synthetic runtime").unwrap();
        let receipt = game.join(".openscp-map-runtime.json");
        fs::write(&receipt, b"synthetic receipt").unwrap();
        let mut executable = refs[0].clone();
        executable.install_name = "SimCity-HalfCoast-8192-Frontage.exe".into();
        executable.install_path = "SimCity/SimCity-HalfCoast-8192-Frontage.exe".into();
        refs.push(executable);
        let mut modules: Vec<dawn_scp::InstalledMod> = (0..20)
            .map(|index| {
                serde_json::from_value(serde_json::json!({
                    "id":format!("org.dawn.provider-user{index}"),
                    "version":"1.0.0","origin":"scmod","runtime_files":refs
                }))
                .unwrap()
            })
            .collect();
        for index in 0..80 {
            let name = format!("plain{index}.package");
            let mut file = refs[0].clone();
            file.install_path = format!("SimCityData/{name}");
            file.install_name = name;
            file.role = "building-main".into();
            file.kind = "dbpf-package".into();
            fs::write(game.join(&file.install_path), b"synthetic runtime").unwrap();
            modules.push(
                serde_json::from_value(serde_json::json!({
                    "id":format!("org.dawn.plain{index}"),
                    "version":"1.0.0","origin":"scmod","files":[file]
                }))
                .unwrap(),
            );
        }
        assert_eq!(
            runtime_references(&package, &game, &modules)[0].role,
            "shared-runtime"
        );
        let snapshot = dawn_scp::ScpSnapshot {
            generated_at_ms: 0,
            game: dawn_scp::ScpGame {
                id: "simcity-2013".into(),
                data_dir: "SimCityData".into(),
                build_id: None,
                products: vec![],
            },
            active_playset: None,
            package_set_hash: dawn_scp::empty_package_set_hash(),
            installed: modules,
            playsets: vec![],
        };
        dawn_scp::write(&game, &snapshot).unwrap();
        let settings = Settings {
            instances: vec![GameInstance {
                id: "test".into(),
                name: "Test".into(),
                game_root: game.to_string_lossy().into(),
                save_root: saves.to_string_lossy().into(),
                version_label: String::new(),
                icon: 0,
                custom_icon: None,
                save_identity: None,
            }],
            active_instance: Some("test".into()),
            ..Default::default()
        };
        let store = SettingsStore::new(root.join("settings.json"));
        let mut state = DawnState {
            page: Page::Mods,
            theme: Theme::resolve(settings.look, settings.accent),
            scan: instances::scan_selected(&settings),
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
        for index in 0..19 {
            state
                .uninstall_mod(&format!("org.dawn.provider-user{index}"))
                .unwrap();
            assert!(runtime.is_file() && exe.is_file() && receipt.is_file());
        }
        state.uninstall_mod("org.dawn.provider-user19").unwrap();
        assert!(!runtime.exists());
        assert!(!exe.exists() && !receipt.exists());
        let remaining = dawn_scp::read(&game).unwrap();
        assert_eq!(remaining.installed.len(), 80);
        assert!(
            remaining.installed.iter().all(
                |m| m.runtime_files.is_empty() && game.join(&m.files[0].install_path).is_file()
            )
        );
    }
}
