use super::*;

// DW-9. Request an ordinary existing-file handle, then immediately drop it.
// No creation, truncation, data writes, permission changes or retained locks.
fn check_delta_access(region: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(region)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if name.starts_with("sldelta") && name.ends_with(".mfs") && entry.file_type()?.is_file() {
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(entry.path())
                .map_err(|e| std::io::Error::new(e.kind(), format!("{name} ({e})")))?;
        }
    }
    Ok(())
}

pub fn launch_error(error: &str) -> String {
    if error.starts_with("launch.") {
        return error.to_owned();
    }
    if error.contains("os error 1223") {
        return "已取消 Windows 授权。要启动游戏，请重试并确认授权。".into();
    }
    if error == "Another content operation is in progress" {
        return "正在更新游戏文件，请稍后再试。".into();
    }
    if error.is_ascii() || error.contains("os error") {
        return format!("无法打开游戏。请检查文件权限，或用原来的快捷方式试一次。\n{error}");
    }
    error.to_owned()
}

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
            "已从当前游戏的内容列表移除，可重新导入安装。",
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
    pub fn launch(&mut self, box_id: Option<u64>) -> Result<(), String> {
        let result = self.execute_launch(box_id);
        self.record_launch_result(result)
    }
    pub fn record_launch_result(&mut self, result: Result<(), String>) -> Result<(), String> {
        let instance = self.active_instance().map(|i| i.name.clone());
        self.record_launch_result_for_instance(result, instance)
    }
    pub fn record_launch_result_for_instance(
        &mut self,
        result: Result<(), String>,
        instance: Option<String>,
    ) -> Result<(), String> {
        match result {
            Ok(()) => {
                self.status = "正在等待游戏打开，请留意 Windows 或 EA 的提示。".into();
                self.notify_event_for_instance(
                    NotificationCategory::Game,
                    ToastLevel::Info,
                    "正在启动游戏",
                    self.status.clone(),
                    instance,
                );
                Ok(())
            }
            Err(error) => {
                self.status = error.clone();
                self.notify_event_for_instance(
                    NotificationCategory::Game,
                    ToastLevel::Error,
                    "启动游戏失败",
                    launch_error(&error),
                    instance,
                );
                Err(error)
            }
        }
    }
    fn checked_game_exe(&self) -> Result<PathBuf, String> {
        let instance = self.active_instance().ok_or("请先添加游戏")?;
        let exe = super::instances::check_installation(Path::new(&instance.game_root))?;
        if self
            .game()
            .and_then(|game| game.exe.as_deref())
            .map(Path::new)
            != Some(exe.as_path())
        {
            return Err("游戏文件已变化，请在首页点「重新扫描」后再启动。".into());
        }
        Ok(exe)
    }
    pub fn execute_launch(&self, box_id: Option<u64>) -> Result<(), String> {
        self.execute_launch_authorized(box_id, false)
    }
    pub fn execute_launch_authorized(
        &self,
        box_id: Option<u64>,
        authorized: bool,
    ) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        let stock = self.checked_game_exe()?;
        self.ensure_selected_game_stopped()?;
        let game = self.game().ok_or("请先添加游戏")?;
        self.check_map_entry(Path::new(&game.root))?;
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
            &stock,
            environment,
            &map_environments,
        )?;
        #[cfg(not(windows))]
        let _ = authorized;
        // DW-9 portable build only. Both the city and menu paths must use
        // the exact pair staged next to this launcher, including UAC retry.
        if let Some(pair) = option_env!("DAWN_INTERNAL_X86_PAIR") {
            let matches = std::env::current_exe().ok().is_some_and(|launcher| {
                launcher.parent().is_some_and(|root| {
                    let dir = root.join("SimCity");
                    executable.canonicalize().is_ok_and(|path| {
                        dir.join("SimCity.exe").canonicalize().ok().as_ref() == Some(&path)
                    })
                        && pair.split_once('/').is_some_and(|(exe, dll)| {
                            dawn_sdk::hash_file(&executable).ok().as_deref() == Some(exe)
                                && dawn_sdk::hash_file(&dir.join("d3d9.dll")).ok().as_deref() == Some(dll)
                                && dir.join("OpenSCP-map-runtime.ini").is_file()
                        })
                })
            });
            if !matches {
                return Err(if self.settings.locale == "en-US" {
                    "Select the game folder bundled with this internal build. If the game or runtime has changed, restore the original test bundle."
                } else {
                    "请选择内测版自带的游戏目录。如果游戏或运行库已更换，请恢复原内测包。"
                }.into());
            }
            for region in &self.scan.saves {
                if box_id.is_some_and(|id| !region.cities.iter().any(|c| c.box_id == Some(id))) {
                    continue;
                }
                if let Err(err) = check_delta_access(Path::new(&region.path)) {
                    return Err(if self.settings.locale == "en-US" {
                        format!("Dawn cannot open the save for reading and writing. Close any other game window and check folder permissions. No save was changed.\n{err}")
                    } else {
                        format!("无法以读写方式打开存档。请关闭其他游戏窗口并检查目录权限。存档未改动。\n{err}")
                    });
                }
            }
        }
        if let Some(box_id) = box_id {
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
                .ok_or("城市不属于当前存档分组")?;
            let handle = dawn_sdk::scoped_city(
                &context,
                Path::new(&region.path),
                city.uid.ok_or("城市槽位不存在")? as u64,
            )?;
            let plan = dawn_sdk::selected_city_plan(&context, &handle, &executable)?;
            #[cfg(windows)]
            if authorized {
                let args = plan
                    .args()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect::<Vec<_>>();
                return platform::launcher::elevate(&executable, &args);
            }
            dawn_sdk::spawn_direct(plan.command())
        } else {
            #[cfg(windows)]
            if authorized {
                let args = dawn_sdk::launch_arguments(&executable, None)?;
                return platform::launcher::elevate(&executable, &args);
            }
            dawn_sdk::launch_game(&executable, None)
        }
    }
    pub fn install_scmod(&mut self, hash: &str) -> Result<(), String> {
        self.install_scmod_event(hash).map(|_| ())
    }
    pub fn install_scmod_event(&mut self, hash: &str) -> Result<dawn_sdk::ModInstallEvent, String> {
        self.install_scmod_reviewed(hash, &mut RuntimeReview::default())
    }
    pub fn install_scmod_reviewed(
        &mut self,
        hash: &str,
        review: &mut RuntimeReview,
    ) -> Result<dawn_sdk::ModInstallEvent, String> {
        review.pending = None;
        review.existing = None;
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
        let game = self.game().cloned().ok_or("Game folder not found")?;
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
        let metadata = current_game_metadata(&root, &game);
        let environment = dawn_sdk::manager::Environment {
            platform: "windows-x86".into(),
            build_id: metadata.build_id.clone().unwrap_or_default(),
            products: metadata.products.iter().cloned().collect(),
        };
        let mut targets = dawn_sdk::InstallTargets {
            game_data: PathBuf::from(&game.data_dir),
            saves: PathBuf::from(&self.scan.save_root),
            updates: Default::default(),
        };
        let mut graph = dawn_sdk::resolve_install(&library, &package, &environment, &targets)?;
        if let Some(catalog) = graph.native_releases() {
            review.configure(catalog)?;
        }
        let mut deployments = std::collections::BTreeMap::new();
        for (id, digest) in graph.deployments() {
            let item = if digest == hash {
                package.clone()
            } else {
                let archive = library.join(digest).join("content.scmod");
                dawn_sdk::import_archive(&archive, &library)
                    .map_err(|error| format!("{error}\nMod · {id}"))?
            };
            if item.id != id || item.archive_hash != digest {
                return Err("Cached archive changed".into());
            }
            if let Some(old) = installed.iter().find(|m| m.id == id)
                && (old.origin != dawn_scp::ModOrigin::Scmod
                    || !dawn_sdk::installed_receipt(&target, id).is_file())
            {
                return Err(format!("Missing SDK ownership: {id}"));
            }
            if item.has_save_payloads {
                targets.saves = self
                    .selected_save_context()?
                    .effective_save_root()
                    .to_owned();
            }
            let refs = runtime_references(&item, &root, &installed);
            deployments.insert(digest.to_owned(), (item, refs));
        }
        if let Some(hash) = &review.preserve
            && dawn_sdk::hash_file(&root.join("SimCity/d3d9.dll"))
                .ok()
                .as_ref()
                != Some(hash)
        {
            return Err("graphics_file_changed".into());
        }
        if let Some(hash) = &review.replace {
            runtime_review::backup_graphics(&self.data_dir, &root, hash)?;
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
        let staging = target.join(format!(".dawn-scmod-{}-{now}", std::process::id()));
        self.ensure_selected_game_stopped()?;
        fs::create_dir(&staging).map_err(|e| e.to_string())?;
        let result = dawn_sdk::manager::install(
            &graph,
            &targets,
            &staging,
            &dawn_sdk::limits(),
            &Default::default(),
            |_, events, deployed| {
                let event = events
                    .iter()
                    .find(|e| e.current.archive_sha256.as_str() == hash)
                    .ok_or("Missing root installation event")?
                    .clone();
                let mut changed = Vec::new();
                for next in events {
                    let (package, runtime_files) = deployments
                        .remove(next.current.archive_sha256.as_str())
                        .ok_or("Unexpected deployment")?;
                    let previous = installed.iter().find(|m| m.id == package.id).cloned();
                    if package.files.is_empty() && previous.is_none() {
                        continue;
                    }
                    installed.retain(|m| m.id != package.id);
                    changed.push(package.id.clone());
                    let mut files = Vec::new();
                    for payload in &package.files {
                        let path = &deployed
                            .iter()
                            .find(|f| {
                                f.archive_path == payload.path
                                    && f.sha256 == payload.digest
                                    && f.destination.starts_with(&target)
                            })
                            .ok_or_else(|| {
                                format!(
                                    "Missing deployed package: {} · {}",
                                    package.id, payload.path
                                )
                            })?
                            .destination;
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .ok_or_else(|| {
                                format!("Invalid package name: {} · {}", package.id, path.display())
                            })?
                            .to_owned();
                        files.push(dawn_scp::ScpFile {
                            restore_sha256: None,
                            release_path: payload.path.clone(),
                            install_name: name,
                            install_path: relative_install_path(&root, path)?,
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
                                    member.dependencies_ok = Some(true);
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
                            dependencies_ok: Some(true),
                        });
                        playsets[pos].updated_at_ms = now;
                    }
                }
                if changed.is_empty() {
                    return Ok((event, changed));
                }
                for id in &changed {
                    sync_runtime_refs(&root, &mut installed, id)?;
                }
                if review.replace.is_some() || review.preserve.is_some() {
                    for file in installed
                        .iter_mut()
                        .flat_map(|m| &mut m.runtime_files)
                        .filter(|f| f.install_path.eq_ignore_ascii_case("SimCity/d3d9.dll"))
                    {
                        file.restore_sha256.clone_from(&review.replace);
                        file.role = if review.replace.is_some() {
                            "shared-runtime"
                        } else {
                            "external-runtime"
                        }
                        .into();
                    }
                }
                let pos = playsets
                    .iter()
                    .position(|p| p.id == active)
                    .ok_or("Active collection missing")?;
                refresh_package_hashes(&mut playsets, &installed);
                let snapshot = dawn_scp::ScpSnapshot {
                    generated_at_ms: now,
                    game: metadata,
                    active_playset: Some(active),
                    package_set_hash: playsets[pos].package_set_hash.clone(),
                    installed,
                    playsets,
                };
                review.remember()?;
                dawn_scp::write(&root, &snapshot).map_err(|e| e.to_string())?;
                Ok((event, changed))
            },
        );
        let _ = fs::remove_dir_all(&staging);
        if let Err(error) = &result
            && let Some(request) = graph
                .native_releases()
                .and_then(|catalog| catalog.pending().cloned())
            && *error == format!("Untrusted native 8K release: {}", request.contract)
        {
            review.request(request);
        }
        // First installs have neither an OpenSCP INI nor an inventory entry.
        // The SDK only sets this after checking the incoming DLL independently.
        if result.is_err()
            && let Some(hash) = graph
                .native_releases()
                .and_then(|catalog| catalog.unknown_installed())
        {
            review.request_existing(hash);
        }
        let (event, ids) = result?;
        for id in ids {
            self.restore_imported_mod(&id);
        }
        self.refresh();
        Ok(event)
    }
}

// Preserve the observed data build. A missing build cannot satisfy an explicit pin.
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

    fn fixture_state() -> (DawnState, PathBuf, PathBuf, PathBuf) {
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
        let state = DawnState {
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

        (state, game, target, data_dir)
    }

    #[test]
    #[ignore = "requires DAWN_UPGRADE_SOURCE with historical receipts, OPENSCP_STOCK_EXE and OPENSCP_LIBRARY"]
    fn real_shared_runtime_upgrade() -> Result<(), String> {
        check_shared_instance(false)
    }

    #[test]
    #[ignore = "requires DAWN_UPGRADE_SOURCE with external R9 DLL, OPENSCP_STOCK_EXE, OPENSCP_LIBRARY and user R9 pin"]
    fn real_r8_map_on_external_r9() -> Result<(), String> {
        check_shared_instance(true)
    }

    fn check_shared_instance(external: bool) -> Result<(), String> {
        let (mut state, game, target, data_dir) = fixture_state();
        let source = PathBuf::from(std::env::var_os("DAWN_UPGRADE_SOURCE").unwrap())
            .canonicalize()
            .unwrap();
        let library = PathBuf::from(std::env::var_os("OPENSCP_LIBRARY").unwrap());
        let game = game.canonicalize().unwrap();
        let copy = |relative: &Path| {
            assert!(
                relative
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
            );
            let dst = game.join(relative);
            fs::create_dir_all(dst.parent().unwrap()).unwrap();
            fs::copy(source.join(relative), dst).unwrap();
        };
        for name in [
            ".scp/installed.json",
            ".scp/manifest.json",
            ".scp/playsets/default.json",
            "SimCityData/version_data.txt",
            "SimCityData/000_LauncherTweak.package",
            "SimCityData/000_00000_000_000_OpenSCP_MapUI.package",
            "SimCityData/openscp-panel-runtime-v1.package",
            "SimCityData/SimCity_Game.package",
            "SimCityData/SimCity_App.package",
        ] {
            copy(Path::new(name));
        }
        fs::create_dir_all(game.join(".openscp/scmod")).unwrap();
        if external {
            for name in [
                "SimCity/d3d9.dll",
                "SimCity/OpenSCP-map-runtime.ini",
                ".openscp/mod-lock.json",
            ] {
                copy(Path::new(name));
            }
        }
        let mut stale = 0;
        for entry in fs::read_dir(source.join(".openscp/scmod")).unwrap() {
            let entry = entry.unwrap();
            let mut row: serde_json::Value =
                serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
            // Recreate historical shared snapshots even after the source
            // installation has already migrated to capability references.
            if !external
                && matches!(
                    row["id"].as_str(),
                    Some(
                        "org.openscp.project.p2e8f9c9617e9dfb6d7add0f42c9f7225"
                            | "org.openscp.project.pfd96ceeac71294d4ba5fcbb79acfcc69"
                    )
                )
            {
                row["files"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|f| f["target"] != "none");
                for (member, relative) in [
                    ("payload/runtime/d3d9.dll", "SimCity/d3d9.dll"),
                    (
                        "payload/runtime/OpenSCP-map-runtime.ini",
                        "SimCity/OpenSCP-map-runtime.ini",
                    ),
                ] {
                    row["files"].as_array_mut().unwrap().push(serde_json::json!({
                        "archive_path":member, "destination":source.join(relative),
                        "sha256":"efbb0bd22e2fc1eec9a5d55648b078ba52fd398d40a2f9b43a84310eb763e8c0",
                        "size":0, "target":"none"
                    }));
                }
            }
            for file in row["files"].as_array_mut().unwrap() {
                let rel = Path::new(file["destination"].as_str().unwrap())
                    .strip_prefix(&source)
                    .unwrap()
                    .to_owned();
                copy(&rel);
                let dst = game.join(rel);
                if file["target"] == "none" && file["sha256"] != dawn_sdk::hash_file(&dst)? {
                    stale += 1;
                }
                file["destination"] = serde_json::json!(dst);
            }
            fs::write(
                game.join(".openscp/scmod").join(entry.file_name()),
                serde_json::to_vec(&row).unwrap(),
            )
            .unwrap();
        }
        if external {
            let dll = game.join("SimCity/d3d9.dll");
            let hash = dawn_sdk::hash_file(&dll)?;
            let modified = fs::metadata(&dll).unwrap().modified().unwrap();
            let archive = library.join(
                "89b34501dc6c381f0d28cc85729442e0bf9204d482c2daaba011662c3fe860f7/content.scmod",
            );
            let pkg = dawn_sdk::import_archive(&archive, &data_dir.join("scmod"))?;
            let pins = data_dir.join("test-pins.json");
            let mut review = RuntimeReview::isolated(pins.clone());
            let failure = state
                .install_scmod_reviewed(&pkg.archive_hash, &mut review)
                .unwrap_err();
            assert_eq!(review.existing_file(), Some(hash.as_str()), "{failure}");
            assert_eq!(dawn_sdk::hash_file(&dll)?, hash);
            // The standard catalog should recognize the actual pinned host DLL.
            state.install_scmod_event(&pkg.archive_hash)?;
            review.approve_pending();
            state.install_scmod_reviewed(&pkg.archive_hash, &mut review)?;
            assert!(!pins.exists());
            assert_eq!(dawn_sdk::hash_file(&dll)?, hash);
            assert_eq!(fs::metadata(&dll).unwrap().modified().unwrap(), modified);
            assert!(dawn_sdk::sdk_archive_installed(
                &target,
                &pkg.id,
                &pkg.archive_hash
            ));
            fs::remove_dir_all(game.parent().unwrap()).unwrap();
            return Ok(());
        }
        assert!(stale >= 3);
        let dll = game.join("SimCity/d3d9.dll");
        let r6 = dawn_sdk::hash_file(&dll)?;
        assert_eq!(
            r6,
            "d86c17de31f0c8db54900eb7721e0e34b52ba7d42ec7e8817182515db6a390af"
        );
        let panel = target.join("openscp-panel-runtime-v1.package");
        let before = dawn_sdk::hash_file(&panel)?;
        let index = dawn_sdk::load_library(&library);
        let count = dawn_scp::read(&game).unwrap().installed.len();
        for prefix in ["72f0b4c7", "2522ca8", "72f0b4c7"] {
            let item = index
                .iter()
                .find(|p| p.archive_hash.starts_with(prefix))
                .unwrap();
            let pkg = dawn_sdk::import_archive(
                &library.join(&item.archive_hash).join("content.scmod"),
                &data_dir.join("scmod"),
            )?;
            eprintln!("updating {prefix} with {stale} original stale entries");
            let event = state.install_scmod_event(&pkg.archive_hash)?;
            if prefix == "72f0b4c7" && stale > 0 {
                assert!(matches!(
                    event.change,
                    dawn_sdk::ModChange::Update { .. } | dawn_sdk::ModChange::Unchanged
                ));
            }
            stale = 0;
            assert_eq!(dawn_sdk::hash_file(&dll)?, r6);
            assert_eq!(dawn_sdk::hash_file(&panel)?, before);
            assert_eq!(dawn_scp::read(&game).unwrap().installed.len(), count);
            let receipt = dawn_sdk::installed_receipt(&target, &pkg.id);
            let row: serde_json::Value =
                serde_json::from_slice(&fs::read(receipt).unwrap()).unwrap();
            assert_eq!(row["sharedCapabilities"][0], "org.openscp.native-8k");
            assert!(
                row["files"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|f| f["target"] == "game-data")
            );
            assert!(dawn_sdk::sdk_archive_installed(
                &target,
                &pkg.id,
                &pkg.archive_hash
            ));
        }
        fs::remove_dir_all(game.parent().unwrap()).unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "requires OPENSCP_FIXTURE, OPENSCP_STOCK_EXE and OPENSCP_LIBRARY"]
    fn real_asset_map_graph() -> Result<(), String> {
        check_real_install(
            &[
                "0eb9c54", "1213b99", "241b2fa", "2f2f76a", "8d191bf", "9f14535", "2522ca8",
                "7e866fa", "2522ca8",
            ],
            false,
        )
    }

    #[test]
    #[ignore = "requires OPENSCP_FIXTURE, OPENSCP_STOCK_EXE and OPENSCP_LIBRARY"]
    fn real_asset_map_graph_reverse_without_panel() -> Result<(), String> {
        check_real_install(&["7e866fa", "2522ca8", "7e866fa"], false)
    }

    #[test]
    #[ignore = "requires the archived legacy map baseline and launcher in OPENSCP_ARCHIVE"]
    fn real_asset_map_graph_legacy() -> Result<(), String> {
        check_real_install(&["f8330a5", "241b2fa", "2522ca8"], true)
    }

    #[test]
    #[ignore = "requires an isolated test copy of the stock game and R5/R8 archives"]
    fn real_native_r8_direct_and_mixed() -> Result<(), String> {
        check_real_install(&["89b34501", "2522ca8", "89b34501"], false)?;
        check_real_install(&["2522ca8", "89b34501"], false)
    }

    #[test]
    #[ignore = "requires OPENSCP_FIXTURE, OPENSCP_STOCK_EXE and DAWN_TEST_8K with inert r20, r30 and changed archives"]
    fn future_runtime_review_and_reuse() -> Result<(), String> {
        let (mut state, game, target, data) = fixture_state();
        let source =
            PathBuf::from(std::env::var_os("OPENSCP_FIXTURE").unwrap()).join("SimCityData");
        let fixtures = PathBuf::from(std::env::var_os("DAWN_TEST_8K").unwrap());
        for name in [
            "version_data.txt",
            "SimCity_Game.package",
            "SimCity_App.package",
        ] {
            fs::copy(source.join(name), target.join(name)).unwrap();
        }
        let dll = game.join("SimCity/d3d9.dll");
        let pins = data.join("approvals.json");
        for label in ["r20", "r30", "changed"] {
            let pkg = dawn_sdk::import_archive(
                &fixtures.join(format!("{label}.scmod")),
                &data.join("scmod"),
            )?;
            let mut review = RuntimeReview::isolated(pins.clone());
            let previous = fs::read(&dll).ok();
            let error = state
                .install_scmod_reviewed(&pkg.archive_hash, &mut review)
                .unwrap_err();
            assert_eq!(previous, fs::read(&dll).ok());
            if label == "changed" {
                assert!(
                    review.pending.is_none() && error.contains("untrusted native runtime member"),
                    "{error}"
                );
                continue;
            }
            let request = review.pending.clone().ok_or(error)?;
            assert!(request.contract.ends_with(label));
            if label == "r20" {
                assert!(!pins.exists());
            }
            review.approve_pending();
            state.install_scmod_reviewed(&pkg.archive_hash, &mut review)?;
            assert_eq!(dawn_sdk::hash_file(&dll)?, request.sha256);
            let mut reopened = RuntimeReview::isolated(pins.clone());
            state.install_scmod_reviewed(&pkg.archive_hash, &mut reopened)?;
            assert!(reopened.pending.is_none());
        }
        fs::remove_dir_all(game.parent().unwrap()).unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "requires OPENSCP_FIXTURE, OPENSCP_STOCK_EXE and DAWN_CONFLICT_MAP"]
    fn first_install_with_graphics_plugin() -> Result<(), String> {
        check_first_install(true)
    }

    #[test]
    #[ignore = "requires OPENSCP_FIXTURE, OPENSCP_STOCK_EXE and DAWN_CONFLICT_MAP"]
    fn first_install_without_graphics_plugin() -> Result<(), String> {
        check_first_install(false)
    }

    fn copy_game_data(target: &Path) {
        let source =
            PathBuf::from(std::env::var_os("OPENSCP_FIXTURE").unwrap()).join("SimCityData");
        for name in [
            "version_data.txt",
            "SimCity_Game.package",
            "SimCity_App.package",
        ] {
            fs::copy(source.join(name), target.join(name)).unwrap();
        }
    }

    #[test]
    #[ignore = "requires OPENSCP_FIXTURE, OPENSCP_STOCK_EXE, DAWN_CONFLICT_MAP and DAWN_SECOND_MAP"]
    fn native_maps_both_orders() -> Result<(), String> {
        let first = PathBuf::from(std::env::var_os("DAWN_CONFLICT_MAP").unwrap());
        let second = PathBuf::from(std::env::var_os("DAWN_SECOND_MAP").unwrap());
        let mut hashes = Vec::new();
        for order in [[&first, &second], [&second, &first]] {
            let (mut state, game, target, data_dir) = fixture_state();
            copy_game_data(&target);
            let stock = game.join("SimCity/SimCity.exe");
            let original = dawn_sdk::hash_file(&stock)?;
            let mut installed_maps = Vec::new();
            for archive in order {
                let pkg = dawn_sdk::import_archive(archive, &data_dir.join("scmod"))?;
                let env = pkg.extensions["org.openscp.native-8k"]["environment"]
                    .as_u64()
                    .unwrap();
                assert!(!installed_maps.contains(&pkg.id));
                installed_maps.push(pkg.id.clone());
                state.install_scmod_event(&pkg.archive_hash)?;
                let ini = fs::read_to_string(game.join("SimCity/OpenSCP-map-runtime.ini"))
                    .unwrap()
                    .to_ascii_lowercase();
                // The SDK switches the active environment but keeps both maps installed.
                assert!(ini.contains(&format!("environment=0x{env:08x}")), "{ini}");
                let record = dawn_scp::read(&game).unwrap();
                for id in &installed_maps {
                    let entry = record.installed.iter().find(|m| &m.id == id).unwrap();
                    for file in &entry.files {
                        assert_eq!(
                            dawn_sdk::hash_file(&game.join(&file.install_path))?,
                            file.sha256
                        );
                    }
                }
                assert_eq!(dawn_sdk::hash_file(&stock)?, original);
            }
            hashes.push(dawn_sdk::hash_file(&game.join("SimCity/d3d9.dll"))?);
            fs::remove_dir_all(game.parent().unwrap()).unwrap();
        }
        assert_eq!(hashes[0], hashes[1]);
        Ok(())
    }

    #[test]
    #[ignore = "requires OPENSCP_FIXTURE, OPENSCP_STOCK_EXE, DAWN_CONFLICT_MAP (R10) and DAWN_SECOND_MAP (different R11 map)"]
    fn shared_upgrade_ten_r10_owners() -> Result<(), String> {
        let (mut state, game, target, data_dir) = fixture_state();
        copy_game_data(&target);
        let import = |key| {
            let path = PathBuf::from(std::env::var_os(key).unwrap());
            dawn_sdk::import_archive(&path, &data_dir.join("scmod"))
        };
        let old = import("DAWN_CONFLICT_MAP")?;
        let new = import("DAWN_SECOND_MAP")?;
        assert_ne!(old.id, new.id);
        let dll = game.join("SimCity/d3d9.dll");
        state.install_scmod_event(&old.archive_hash)?;
        assert_eq!(
            dawn_sdk::hash_file(&dll)?,
            "ea090f31941a04239deb98ce36c38e0233de0082a0107ad361d375e8676508d5"
        );

        // One real R10 package plus nine prior Dawn owners of the same provider.
        let mut record = dawn_scp::read(&game).unwrap();
        let original = record.installed[0].clone();
        for i in 1..10 {
            let mut owner = original.clone();
            owner.id = format!("org.dawn.oldmap{i}");
            owner.files.clear();
            owner.playsets.clear();
            owner
                .runtime_files
                .retain(|f| f.install_path == "SimCity/d3d9.dll");
            if i == 1 {
                owner.runtime_files[0].install_path = "SimCity/D3D9.dll".into();
            }
            record.installed.push(owner);
        }
        dawn_scp::write(
            &game,
            &dawn_scp::ScpSnapshot {
                generated_at_ms: record.manifest.generated_at_ms,
                game: record.manifest.game,
                active_playset: record.manifest.active_playset,
                package_set_hash: record.manifest.package_set_hash,
                installed: record.installed,
                playsets: record.playsets,
            },
        )
        .unwrap();
        let check = |count| -> Result<(), String> {
            let hash = dawn_sdk::hash_file(&dll)?;
            assert_eq!(
                hash,
                "266b7278565a0f46116baecd7647e2b163034d37b8863e86c056aa0b25d46880"
            );
            let record = dawn_scp::read(&game).unwrap();
            assert_eq!(record.installed.len(), count);
            for owner in record.installed {
                let provider = owner
                    .runtime_files
                    .iter()
                    .find(|f| f.install_path.eq_ignore_ascii_case("SimCity/d3d9.dll"))
                    .unwrap();
                assert_eq!(provider.sha256, hash);
                assert_eq!(provider.size, fs::metadata(&dll).unwrap().len());
                assert_eq!(provider.role, "shared-runtime");
            }
            for file in &original.files {
                assert_eq!(
                    dawn_sdk::hash_file(&game.join(&file.install_path))?,
                    file.sha256
                );
            }
            Ok(())
        };
        state.install_scmod_event(&new.archive_hash)?;
        check(11)?;
        state.install_scmod_event(&old.archive_hash)?;
        check(11)?;
        state.uninstall_mod(&new.id)?;
        check(10)?;
        fs::remove_dir_all(game.parent().unwrap()).unwrap();
        Ok(())
    }

    fn check_first_install(with_plugin: bool) -> Result<(), String> {
        let (mut state, game, target, data_dir) = fixture_state();
        copy_game_data(&target);
        let archive = PathBuf::from(std::env::var_os("DAWN_CONFLICT_MAP").unwrap());
        let pkg = dawn_sdk::import_archive(&archive, &data_dir.join("scmod"))?;
        let dll = game.join("SimCity/D3D9.dll");
        let original = b"inert preexisting graphics plugin";
        if with_plugin {
            fs::write(&dll, original).unwrap();
            fs::write(game.join("SimCity/ReShade.ini"), b"user settings").unwrap();
        }
        let pins = data_dir.join("isolated-pins.json");
        let mut review = RuntimeReview::isolated(pins.clone());
        let attempt = |state: &mut DawnState, review: &mut RuntimeReview| {
            state.install_scmod_reviewed(&pkg.archive_hash, review)
        };
        let mut result = attempt(&mut state, &mut review);
        if review.pending().is_some() {
            review.approve_pending();
            result = attempt(&mut state, &mut review);
        }
        if !with_plugin {
            result?;
            assert!(dll.is_file());
            assert!(review.existing_file().is_none());
            state.uninstall_mod(&pkg.id)?;
            assert!(!dll.exists());
            fs::remove_dir_all(game.parent().unwrap()).unwrap();
            return Ok(());
        }
        let error = result.unwrap_err();
        assert_eq!(fs::read(&dll).unwrap(), original);
        assert_eq!(
            review.existing_file(),
            Some(dawn_sdk::hash_file(&dll)?.as_str()),
            "{error}"
        );
        review.approve_pending();
        attempt(&mut state, &mut review)?;
        assert_eq!(fs::read(&dll).unwrap(), original);
        state.uninstall_mod(&pkg.id)?;
        assert_eq!(fs::read(&dll).unwrap(), original);
        let mut review = RuntimeReview::isolated(pins);
        let error = attempt(&mut state, &mut review).unwrap_err();
        assert!(review.existing_file().is_some(), "{error}");
        review.approve_replacement();
        attempt(&mut state, &mut review)?;
        assert_ne!(fs::read(&dll).unwrap(), original);
        fs::remove_file(&dll).unwrap();
        state.uninstall_mod(&pkg.id)?;
        assert_eq!(fs::read(&dll).unwrap(), original);
        assert_eq!(
            fs::read(game.join("SimCity/ReShade.ini")).unwrap(),
            b"user settings"
        );
        fs::remove_dir_all(game.parent().unwrap()).unwrap();
        Ok(())
    }

    fn check_real_install(prefixes: &[&str], legacy: bool) -> Result<(), String> {
        let (mut state, game, target, data_dir) = fixture_state();
        let source =
            PathBuf::from(std::env::var_os("OPENSCP_FIXTURE").unwrap()).join("SimCityData");
        let library = PathBuf::from(std::env::var_os("OPENSCP_LIBRARY").unwrap());
        let index = dawn_sdk::load_library(&library);
        for name in [
            "version_data.txt",
            "SimCity_Game.package",
            "SimCity_App.package",
        ] {
            fs::copy(source.join(name), target.join(name)).unwrap();
        }
        if legacy {
            let archive = PathBuf::from(std::env::var_os("OPENSCP_ARCHIVE").unwrap());
            let base = "SimCity-HalfCoast-8192-Frontage-ec73512e.exe";
            fs::create_dir(game.join("archive")).unwrap();
            fs::copy(archive.join(base), game.join("archive").join(base)).unwrap();
            fs::copy(
                archive.join("000_LauncherTweak-c5069eb6.package"),
                target.join("000_LauncherTweak.package"),
            )
            .unwrap();
        }
        let panel = target.join("openscp-panel-runtime-v1.package");
        let initial = if prefixes.contains(&"241b2fa") {
            fs::copy(source.join("openscp-panel-runtime-v1.package"), &panel).unwrap();
            Some(dawn_sdk::hash_file(&panel)?)
        } else {
            None
        };
        let stock = game.join("SimCity/SimCity.exe");
        let stock_hash = dawn_sdk::hash_file(&stock)?;
        let mut shared_dll = None;
        let mut r8 = false;
        let targets = dawn_sdk::InstallTargets {
            game_data: target.clone(),
            saves: game.parent().unwrap().join("saves"),
            updates: Default::default(),
        };
        let mut expected = std::collections::BTreeMap::new();
        for &prefix in prefixes {
            let item = index
                .iter()
                .find(|p| p.archive_hash.starts_with(prefix))
                .unwrap();
            eprintln!("install {prefix} {}", item.id);
            let pkg = dawn_sdk::import_archive(
                &library.join(&item.archive_hash).join("content.scmod"),
                &data_dir.join("scmod"),
            )?;
            let event = state.install_scmod_event(&pkg.archive_hash)?;
            if expected
                .insert(pkg.id.clone(), pkg.archive_hash.clone())
                .is_some()
            {
                assert!(matches!(event.change, dawn_sdk::ModChange::Unchanged));
            }
            if let Some(hash) = &initial {
                assert_eq!(&dawn_sdk::hash_file(&panel)?, hash);
            } else {
                assert!(!panel.exists());
            }
            if !legacy {
                assert_eq!(dawn_sdk::hash_file(&stock)?, stock_hash);
                assert!(
                    !game
                        .join("SimCity/SimCity-HalfCoast-8192-Frontage.exe")
                        .exists()
                );
                if matches!(prefix, "2522ca8" | "7e866fa" | "89b34501") {
                    let env = pkg.extensions["org.openscp.native-8k"]["environment"]
                        .as_u64()
                        .unwrap();
                    let ini =
                        fs::read_to_string(game.join("SimCity/OpenSCP-map-runtime.ini")).unwrap();
                    assert!(
                        ini.to_ascii_lowercase()
                            .contains(&format!("environment=0x{env:08x}")),
                        "{ini}"
                    );
                    let dll = game.join("SimCity/d3d9.dll");
                    assert!(dll.is_file());
                    if prefix == "89b34501" && !r8 {
                        shared_dll = None;
                        r8 = true;
                    }
                    let expected_hash = if r8 {
                        "2702b0ff88bbb8ea88f93a1404cf71a459ecbb6d1d4692686291c31c818fc0a8"
                    } else {
                        "efbb0bd22e2fc1eec9a5d55648b078ba52fd398d40a2f9b43a84310eb763e8c0"
                    };
                    assert_eq!(dawn_sdk::hash_file(&dll)?, expected_hash);
                    let modified = fs::metadata(&dll).unwrap().modified().unwrap();
                    assert_eq!(*shared_dll.get_or_insert(modified), modified);
                }
            }
            let lock = dawn_sdk::manager::read_lock(&targets)?.unwrap();
            assert_eq!(lock.packages.len(), expected.len());
            let inventory = dawn_scp::read(&game).unwrap();
            assert_eq!(inventory.installed.len(), expected.len());
            for (id, hash) in &expected {
                assert_eq!(&lock.packages[id].archive_sha256, hash);
                assert!(dawn_sdk::sdk_archive_installed(&target, id, hash), "{id}");
                assert!(
                    inventory
                        .installed
                        .iter()
                        .any(|m| &m.id == id && !m.files.is_empty())
                );
            }
        }
        fs::remove_dir_all(game.parent().unwrap()).unwrap();
        Ok(())
    }

    #[test]
    fn registry_sdk_future_and_legacy_filter_install_names_match_host_inventory() {
        let Some(archives) = std::env::var_os("OPENSCP_COMPAT_SCMODS") else {
            return;
        };
        let archives: Vec<PathBuf> =
            serde_json::from_slice(archives.to_string_lossy().as_bytes()).unwrap();
        for archive in archives {
            let (mut state, game, target, data_dir) = fixture_state();
            let package = dawn_sdk::import_archive(&archive, &data_dir.join("scmod")).unwrap();
            state.install_scmod_event(&package.archive_hash).unwrap();
            assert!(state.remove_uninstalled_content(&package.id).is_err());
            let before = dawn_scp::read(&game).unwrap();
            let event = state.install_scmod_event(&package.archive_hash).unwrap();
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
                let event = state.install_scmod_event(&update.archive_hash).unwrap();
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

            state.install_scmod_event(&package.archive_hash).unwrap();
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
            restore_sha256: None,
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
    let mut providers = std::collections::BTreeMap::new();
    for file in &current.runtime_files {
        let path = root.join(&file.install_path);
        if path.is_file() {
            let size = fs::metadata(&path).map_err(|e| e.to_string())?.len();
            providers.insert(
                file.install_path.to_ascii_lowercase(),
                (dawn_sdk::hash_file(&path)?, size),
            );
        }
    }
    for module in installed {
        if module.id == id {
            module
                .runtime_files
                .retain(|f| providers.contains_key(&f.install_path.to_ascii_lowercase()));
        }
        for file in &mut module.runtime_files {
            if let Some((hash, size)) = providers.get(&file.install_path.to_ascii_lowercase()) {
                file.size = *size;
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
                .find(|file| file.install_path.eq_ignore_ascii_case(path));
            // Pre-existing files owned outside Dawn remain external across reinstalls.
            let external = root.join(path).exists()
                && existing.is_none_or(|file| file.role == "external-runtime");
            let name = path.rsplit('/').next()?;
            Some(dawn_scp::ScpFile {
                restore_sha256: existing.and_then(|file| file.restore_sha256.clone()),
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
        fs::write(
            &receipt,
            serde_json::to_vec(&serde_json::json!({
                "format":"openscp.map-runtime/1", "executable":exe, "sha256":refs[0].sha256
            }))
            .unwrap(),
        )
        .unwrap();
        let mut executable = refs[0].clone();
        executable.install_name = "SimCity-HalfCoast-8192-Frontage.exe".into();
        executable.install_path = "SimCity/SimCity-HalfCoast-8192-Frontage.exe".into();
        refs.push(executable);
        let graphics = game.join(if cfg!(windows) {
            "SimCity/D3D9.dll"
        } else {
            "SimCity/d3d9.dll"
        });
        let game_root = game.canonicalize().unwrap();
        let app_data = root.join("data");
        fs::write(&graphics, b"original graphics").unwrap();
        let original_hash = dawn_sdk::hash_file(&graphics).unwrap();
        fs::write(&graphics, b"changed while deciding").unwrap();
        assert_eq!(
            runtime_review::backup_graphics(&app_data, &game_root, &original_hash).unwrap_err(),
            "graphics_file_changed"
        );
        fs::write(&graphics, b"original graphics").unwrap();
        runtime_review::backup_graphics(&app_data, &game_root, &original_hash).unwrap();
        let original =
            runtime_review::verified_graphics_backup(&app_data, &game_root, &original_hash)
                .unwrap();
        fs::write(&graphics, b"synthetic runtime").unwrap();
        let mut hook = refs[0].clone();
        hook.install_name = "d3d9.dll".into();
        hook.install_path = "SimCity/d3d9.dll".into();
        hook.restore_sha256 = Some(original_hash);
        refs.push(hook);
        let mut modules: Vec<dawn_scp::InstalledMod> = (0..20)
            .map(|index| {
                serde_json::from_value(serde_json::json!({
                    "id":format!("org.dawn.provider-user{index}"),
                    "version":"1.0.0","origin":"scmod","runtime_files":refs
                }))
                .unwrap()
            })
            .collect();
        // A legacy owner may spell the same Windows DLL name differently.
        let legacy = modules[1].runtime_files.last_mut().unwrap();
        legacy.install_path = "SimCity/D3D9.dll".into();
        legacy.sha256 = "0".repeat(64);
        sync_runtime_refs(&game, &mut modules, "org.dawn.provider-user0").unwrap();
        for owner in &modules {
            let dll = owner.runtime_files.last().unwrap();
            assert_eq!(dll.sha256, dawn_sdk::hash_file(&graphics).unwrap());
            assert_eq!(dll.size, fs::metadata(&graphics).unwrap().len());
            assert_eq!(dll.restore_sha256, refs.last().unwrap().restore_sha256);
        }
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
        let changed = game.join("SimCityData/plain0.package");
        fs::write(&changed, b"edited").unwrap();
        let error = state.uninstall_mod("org.dawn.plain0").unwrap_err();
        assert!(
            error.contains("org.dawn.plain0") && error.contains("plain0.package"),
            "{error}"
        );
        assert_eq!(fs::read(&changed).unwrap(), b"edited");
        fs::write(&changed, b"synthetic runtime").unwrap();
        for index in 0..19 {
            state
                .uninstall_mod(&format!("org.dawn.provider-user{index}"))
                .unwrap();
            assert!(runtime.is_file() && exe.is_file() && receipt.is_file());
            assert_eq!(fs::read(&graphics).unwrap(), b"synthetic runtime");
        }
        fs::write(&original, b"bad").unwrap();
        assert_eq!(
            state.uninstall_mod("org.dawn.provider-user19").unwrap_err(),
            "graphics_backup_invalid"
        );
        assert_eq!(fs::read(&graphics).unwrap(), b"synthetic runtime");
        assert!(runtime.is_file() && exe.is_file() && receipt.is_file());
        fs::write(&original, b"original graphics").unwrap();
        state.uninstall_mod("org.dawn.provider-user19").unwrap();
        assert_eq!(fs::read(&graphics).unwrap(), b"original graphics");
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
