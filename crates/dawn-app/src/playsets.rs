use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub struct PlaysetDraft {
    pub instance_id: String,
    pub id: Option<String>,
    pub source_id: Option<String>,
    pub name: String,
    pub members: Vec<String>,
    pub enabled_members: Option<Vec<String>>,
}
fn default_playset() -> ManagedPlayset {
    ManagedPlayset {
        id: "default".into(),
        name: "原版体验".into(),
        active: true,
        updated_at_ms: 0,
        package_set_hash: dawn_scp::empty_package_set_hash(),
        members: vec![],
    }
}
pub(super) fn load_selected(scan: &ScanSnapshot) -> (Vec<ManagedPlayset>, PlaysetSummary) {
    let mut summary = PlaysetSummary::default();
    let Some(game) = &scan.game else {
        summary.active = false;
        return (vec![], summary);
    };
    let root = Path::new(&game.root);
    match dawn_scp::read(root) {
        Ok(read) => {
            let active = read
                .manifest
                .active_playset
                .as_deref()
                .and_then(|id| read.playsets.iter().find(|p| p.id == id));
            if let Some(active) = active {
                summary = PlaysetSummary {
                    is_builtin: active.id == "default" && active.name == "原版体验",
                    name: active.name.clone(),
                    active: true,
                    member_count: active.members.len(),
                    issue_count: active
                        .members
                        .iter()
                        .filter(|m| m.dependencies_ok == Some(false))
                        .count(),
                };
            } else {
                summary.active = false;
            }
            (read.playsets, summary)
        }
        Err(dawn_scp::ScpError::NotInitialized) if !root.join(dawn_scp::SCP_DIR).exists() => {
            (vec![default_playset()], summary)
        }
        Err(_) => {
            summary.active = false;
            (vec![], summary)
        }
    }
}
impl DawnState {
    pub(super) fn reload_playsets(&mut self) {
        (self.playsets, self.playset) = load_selected(&self.scan);
    }
    pub fn save_playset(&mut self, draft: &PlaysetDraft) -> Result<String, String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        if self.settings.active_instance.as_deref() != Some(&draft.instance_id) {
            return Err("当前实例已改变，请重新打开播放集编辑器".into());
        }
        if platform::game_running() {
            return Err("请先关闭游戏，再保存播放集".into());
        }
        let game = self.game().cloned().ok_or("请选择可用的游戏实例")?;
        let root = Path::new(&game.root)
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let mut snapshot = read_snapshot(&root, &game)?;
        let id = apply_draft(&mut snapshot, draft)?;
        dawn_scp::write(&root, &snapshot).map_err(|e| e.to_string())?;
        self.refresh();
        Ok(id)
    }
    pub fn delete_playset(&mut self, instance_id: &str, id: &str) -> Result<(), String> {
        let _guard = CONTENT_WRITE_LOCK
            .try_lock()
            .map_err(|_| "Another content operation is in progress".to_string())?;
        if self.settings.active_instance.as_deref() != Some(instance_id) {
            return Err("当前实例已改变，请重新打开播放集编辑器".into());
        }
        if platform::game_running() {
            return Err("请先关闭游戏，再保存播放集".into());
        }
        let game = self.game().cloned().ok_or("请选择可用的游戏实例")?;
        let root = Path::new(&game.root)
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let mut snapshot = read_snapshot(&root, &game)?;
        remove_playset(&mut snapshot, id)?;
        dawn_scp::write(&root, &snapshot).map_err(|e| e.to_string())?;
        self.refresh();
        Ok(())
    }
}
fn read_snapshot(root: &Path, game: &GameInstallation) -> Result<dawn_scp::ScpSnapshot, String> {
    for directory in [
        root.join(dawn_scp::SCP_DIR),
        root.join(dawn_scp::SCP_DIR).join("playsets"),
    ] {
        if directory.exists()
            && !directory
                .canonicalize()
                .map_err(|e| e.to_string())?
                .starts_with(root)
        {
            return Err("播放集元数据目录必须位于当前实例中".into());
        }
    }
    match dawn_scp::read(root) {
        Ok(read) => Ok(dawn_scp::ScpSnapshot {
            generated_at_ms: platform::format::now_ms(),
            game: read.manifest.game,
            active_playset: read.manifest.active_playset,
            package_set_hash: read.manifest.package_set_hash,
            installed: read.installed,
            playsets: read.playsets,
        }),
        Err(dawn_scp::ScpError::NotInitialized) if !root.join(dawn_scp::SCP_DIR).exists() => {
            Ok(dawn_scp::ScpSnapshot {
                generated_at_ms: platform::format::now_ms(),
                game: dawn_scp::ScpGame {
                    id: "simcity-2013".into(),
                    data_dir: relative_data_dir(root, game),
                    build_id: None,
                    products: game.products.clone(),
                },
                active_playset: Some("default".into()),
                package_set_hash: dawn_scp::empty_package_set_hash(),
                installed: vec![],
                playsets: vec![default_playset()],
            })
        }
        Err(error) => Err(format!(".scp: {error}")),
    }
}
fn remove_playset(snapshot: &mut dawn_scp::ScpSnapshot, id: &str) -> Result<(), String> {
    let playset = snapshot
        .playsets
        .iter()
        .find(|p| p.id == id)
        .ok_or("播放集不存在，请重新扫描")?;
    if playset.active || snapshot.active_playset.as_deref() == Some(id) {
        preserve_loaded_configuration(snapshot, id)?;
    }
    snapshot.playsets.retain(|p| p.id != id);
    for module in &mut snapshot.installed {
        module.playsets.retain(|p| p != id);
    }
    snapshot.generated_at_ms = platform::format::now_ms();
    Ok(())
}

// Keep the on-disk loaded package set represented independently when a user
// edits or deletes its recipe. This operation never deploys or removes files.
fn preserve_loaded_configuration(
    snapshot: &mut dawn_scp::ScpSnapshot,
    id: &str,
) -> Result<(), String> {
    let mut current = snapshot
        .playsets
        .iter()
        .find(|p| p.id == id)
        .ok_or("播放集不存在，请重新扫描")?
        .clone();
    let base = "当前游戏配置";
    let mut name = base.to_string();
    let mut suffix = 2;
    while snapshot.playsets.iter().any(|p| p.name == name) {
        name = format!("{base} {suffix}");
        suffix += 1;
    }
    current.name = name;
    current.id = format!(
        "current-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    );
    current.active = true;
    current.updated_at_ms = platform::format::now_ms();
    for playset in &mut snapshot.playsets {
        playset.active = false;
    }
    for module in &mut snapshot.installed {
        if current.members.iter().any(|m| m.mod_id == module.id) {
            module.playsets.push(current.id.clone());
        }
    }
    snapshot.active_playset = Some(current.id.clone());
    snapshot.playsets.push(current);
    Ok(())
}
fn apply_draft(
    snapshot: &mut dawn_scp::ScpSnapshot,
    draft: &PlaysetDraft,
) -> Result<String, String> {
    let name = draft.name.trim();
    if name.is_empty() || name.chars().count() > 80 || name.chars().any(char::is_control) {
        return Err("播放集名称需要 1–80 个字符，且不能包含换行".into());
    }
    if snapshot.playsets.iter().any(|p| {
        Some(&p.id) != draft.id.as_ref() && p.name.trim().to_lowercase() == name.to_lowercase()
    }) {
        return Err("播放集名称已存在，请换一个名称".into());
    }
    let source = if let Some(id) = draft.id.as_ref().or(draft.source_id.as_ref()) {
        Some(
            snapshot
                .playsets
                .iter()
                .find(|p| &p.id == id)
                .ok_or("播放集不存在，请重新扫描")?
                .clone(),
        )
    } else {
        None
    };
    let was_active = draft.id.is_some()
        && source
            .as_ref()
            .is_some_and(|p| p.active || snapshot.active_playset.as_deref() == Some(&p.id));
    if draft.id.is_none() && snapshot.playsets.len() >= 128 {
        return Err("播放集数量已达上限（128 个）".into());
    }
    let requested: BTreeSet<_> = draft.members.iter().collect();
    if requested.len() != draft.members.len() {
        return Err("播放集成员重复".into());
    }
    if draft
        .enabled_members
        .as_ref()
        .is_some_and(|ids| ids.iter().any(|id| !draft.members.contains(id)))
    {
        return Err("启用标记必须属于播放集成员".into());
    }
    let mut members = Vec::new();
    for id in requested {
        let module = snapshot
            .installed
            .iter()
            .find(|m| &m.id == id)
            .ok_or("部分模组已移除，请重新打开编辑器")?;
        let old = source
            .as_ref()
            .and_then(|p| p.members.iter().find(|m| &m.mod_id == id));
        if old.is_some_and(|m| m.version != module.version) {
            return Err("模组版本已改变，请重新打开编辑器".into());
        }
        members.push(dawn_scp::PlaysetMember {
            mod_id: module.id.clone(),
            version: module.version.clone(),
            enabled: draft
                .enabled_members
                .as_ref()
                .map_or_else(|| old.is_none_or(|m| m.enabled), |ids| ids.contains(id)),
            install_paths: module
                .files
                .iter()
                .map(|f| f.install_path.clone())
                .collect(),
            dependencies_ok: old.and_then(|m| m.dependencies_ok),
        });
    }
    let id = match &draft.id {
        Some(id) => id.clone(),
        None => format!(
            "playset-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_nanos()
        ),
    };
    let changed = source.as_ref().is_some_and(|old| {
        old.members.len() != members.len()
            || old.members.iter().any(|a| {
                !members.iter().any(|b| {
                    a.mod_id == b.mod_id && a.version == b.version && a.enabled == b.enabled
                })
            })
    });
    if was_active && changed {
        preserve_loaded_configuration(snapshot, &id)?;
    }
    let now = platform::format::now_ms();
    let mut playset = ManagedPlayset {
        id: id.clone(),
        name: name.into(),
        active: was_active && !changed,
        updated_at_ms: now,
        package_set_hash: dawn_scp::empty_package_set_hash(),
        members,
    };
    playset.package_set_hash = package_hash_for(&playset, &snapshot.installed);
    if let Some(old) = snapshot.playsets.iter_mut().find(|p| p.id == id) {
        *old = playset;
    } else {
        snapshot.playsets.push(playset);
    }
    for module in &mut snapshot.installed {
        module.playsets.retain(|p| p != &id);
        if draft.members.contains(&module.id) {
            module.playsets.push(id.clone());
        }
    }
    snapshot.generated_at_ms = now;
    Ok(id)
}
