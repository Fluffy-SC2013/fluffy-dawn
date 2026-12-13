//! Game-side `.scp` metadata: installed content, dependencies, and playsets.
//!
//! The `.scp` directory lives next to `SimCityData` in the game root. It holds
//! JSON indexes only; the game still loads packages from `SimCityData`.
//! Writes are generation-based: data files are replaced first, then
//! `manifest.json` commits the new generation. Readers verify every hash.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const SCP_DIR: &str = ".scp";
pub const FORMAT_MANIFEST: &str = "fluffy-dawn.scp";
pub const FORMAT_INSTALLED: &str = "fluffy-dawn.scp.installed";
pub const FORMAT_PLAYSET: &str = "fluffy-dawn.scp.playset";
pub const FORMAT_VERSION: u32 = 1;
pub const GENERATED_BY: &str = "fluffy-dawn/0.1.0";

const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
const MAX_INSTALLED_BYTES: u64 = 8 * 1024 * 1024;
const MAX_PLAYSET_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ScpError {
    #[error("not initialized")]
    NotInitialized,
    #[error("invalid .scp layout: {0}")]
    InvalidLayout(String),
    #[error("unsupported .scp format: {0}")]
    UnsupportedFormat(String),
    #[error("invalid JSON: {0}")]
    InvalidJson(String),
    #[error("hash mismatch: {0}")]
    HashMismatch(String),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

impl ScpError {
    pub fn code(&self) -> &'static str {
        match self {
            ScpError::NotInitialized => "scp_not_initialized",
            ScpError::InvalidLayout(_) => "scp_invalid_layout",
            ScpError::UnsupportedFormat(_) => "scp_unsupported_format",
            ScpError::InvalidJson(_) => "scp_invalid_json",
            ScpError::HashMismatch(_) => "scp_hash_mismatch",
            ScpError::Io(_) => "scp_io",
        }
    }
}

pub type Result<T> = std::result::Result<T, ScpError>;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScpGame {
    pub id: String,
    /// Path relative to the game root, normally `SimCityData`.
    pub data_dir: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_id: Option<String>,
    #[serde(default)]
    pub products: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScpDependencies {
    #[serde(default)]
    pub requires: Vec<ScpDependency>,
    #[serde(default)]
    pub optional: Vec<ScpDependency>,
    #[serde(default)]
    pub conflicts: Vec<ScpDependency>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScpDependency {
    pub id: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScpFile {
    /// Original path inside the `.scmod` container.
    pub release_path: String,
    /// Original graphics plug-in retained by the launcher for last-owner uninstall.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restore_sha256: Option<String>,
    pub install_name: String,
    /// Path relative to the game root, e.g. `SimCityData/OpenSCP_<sha>.package`.
    pub install_path: String,
    pub sha256: String,
    pub size: u64,
    pub kind: String,
    pub role: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModOrigin {
    #[default]
    Scmod,
    NativePackage,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledMod {
    pub id: String,
    pub version: String,
    #[serde(default)]
    pub origin: ModOrigin,
    #[serde(default)]
    pub name: BTreeMap<String, String>,
    #[serde(default)]
    pub content_kinds: Vec<String>,
    #[serde(default)]
    pub dependencies: ScpDependencies,
    #[serde(default)]
    pub files: Vec<ScpFile>,
    /// Shared prebuilt dependencies, excluded from playset toggling.
    #[serde(default)]
    pub runtime_files: Vec<ScpFile>,
    /// Playsets that currently reference this mod (denormalized hint).
    #[serde(default)]
    pub playsets: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct InstalledIndex {
    format: String,
    format_version: u32,
    #[serde(default)]
    mods: Vec<InstalledMod>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaysetMember {
    pub mod_id: String,
    pub version: String,
    pub enabled: bool,
    #[serde(default)]
    pub install_paths: Vec<String>,
    #[serde(default)]
    pub dependencies_ok: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Playset {
    pub id: String,
    pub name: String,
    pub active: bool,
    pub updated_at_ms: i64,
    pub package_set_hash: String,
    #[serde(default)]
    pub members: Vec<PlaysetMember>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaysetFile {
    format: String,
    format_version: u32,
    playset: Playset,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: String,
    pub format_version: u32,
    pub generation: u64,
    pub generated_at_ms: i64,
    pub generated_by: String,
    pub game: ScpGame,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_playset: Option<String>,
    pub package_set_hash: String,
    pub installed_sha256: String,
    #[serde(default)]
    pub playset_sha256: BTreeMap<String, String>,
}

#[derive(Clone, Debug)]
pub struct ScpSnapshot {
    pub generated_at_ms: i64,
    pub game: ScpGame,
    pub active_playset: Option<String>,
    pub package_set_hash: String,
    pub installed: Vec<InstalledMod>,
    pub playsets: Vec<Playset>,
}

#[derive(Clone, Debug)]
pub struct ScpRead {
    pub manifest: Manifest,
    pub installed: Vec<InstalledMod>,
    pub playsets: Vec<Playset>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ScpWriteReport {
    pub generation: u64,
    pub installed_sha256: String,
    pub playset_sha256: BTreeMap<String, String>,
}

pub fn scp_dir(root: &Path) -> PathBuf {
    root.join(SCP_DIR)
}

pub fn empty_package_set_hash() -> String {
    package_set_hash(&[])
}

/// Stable hash of the deployed package set: sorted `(install_name, sha256)`
/// pairs, NUL-separated and newline-terminated before SHA-256.
pub fn package_set_hash(entries: &[(String, String)]) -> String {
    let mut sorted = entries.to_vec();
    sorted.sort();
    let mut bytes = Vec::new();
    for (install_name, sha256) in sorted {
        bytes.extend_from_slice(install_name.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(sha256.as_bytes());
        bytes.push(b'\n');
    }
    sha256_hex(&bytes)
}

pub fn read(root: &Path) -> Result<ScpRead> {
    let scp = scp_dir(root);
    if !scp.is_dir() {
        return Err(ScpError::NotInitialized);
    }
    let manifest_path = scp.join("manifest.json");
    if !manifest_path.is_file() {
        return Err(ScpError::InvalidLayout("manifest.json is missing".into()));
    }

    let manifest_bytes = read_bounded(&manifest_path, MAX_MANIFEST_BYTES)?;
    let manifest: Manifest = parse_json(&manifest_bytes, "manifest.json")?;
    validate_manifest(&manifest)?;

    let installed_path = scp.join("installed.json");
    let installed_bytes = read_bounded(&installed_path, MAX_INSTALLED_BYTES)?;
    if sha256_hex(&installed_bytes) != manifest.installed_sha256 {
        return Err(ScpError::HashMismatch("installed.json".into()));
    }
    let installed_index: InstalledIndex = parse_json(&installed_bytes, "installed.json")?;
    validate_installed_index(&installed_index)?;

    let mut playsets = Vec::new();
    let mut warnings = Vec::new();
    for (id, expected_hash) in &manifest.playset_sha256 {
        let path = scp.join("playsets").join(format!("{id}.json"));
        let bytes = read_bounded(&path, MAX_PLAYSET_BYTES)?;
        if sha256_hex(&bytes) != *expected_hash {
            return Err(ScpError::HashMismatch(format!("playsets/{id}.json")));
        }
        let file: PlaysetFile = parse_json(&bytes, &format!("playsets/{id}.json"))?;
        validate_playset_file(&file)?;
        if file.playset.id != *id {
            return Err(ScpError::InvalidLayout(format!(
                "playset id mismatch: {id}"
            )));
        }
        playsets.push(file.playset);
    }

    if let Some(active) = &manifest.active_playset
        && !playsets.iter().any(|playset| &playset.id == active)
    {
        warnings.push(format!("active playset '{active}' is missing"));
    }

    if let Ok(entries) = fs::read_dir(scp.join("playsets")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(id) = name.strip_suffix(".json")
                && !manifest.playset_sha256.contains_key(id)
            {
                warnings.push(format!("unlisted playset file: {name}"));
            }
        }
    }

    Ok(ScpRead {
        installed: installed_index.mods,
        manifest,
        playsets,
        warnings,
    })
}

pub fn write(root: &Path, snapshot: &ScpSnapshot) -> Result<ScpWriteReport> {
    validate_snapshot(snapshot)?;
    let scp = scp_dir(root);
    let manifest_path = scp.join("manifest.json");

    let generation = if manifest_path.is_file() {
        let bytes = read_bounded(&manifest_path, MAX_MANIFEST_BYTES)?;
        let manifest: Manifest = parse_json(&bytes, "manifest.json")?;
        validate_manifest(&manifest)?;
        manifest.generation.saturating_add(1)
    } else if scp.exists() {
        let mut has_entries = false;
        if let Ok(mut entries) = fs::read_dir(&scp) {
            has_entries = entries.next().is_some();
        }
        if has_entries {
            return Err(ScpError::InvalidLayout(
                "existing .scp has no valid manifest".into(),
            ));
        }
        1
    } else {
        1
    };

    fs::create_dir_all(scp.join("playsets"))?;

    let installed_index = InstalledIndex {
        format: FORMAT_INSTALLED.into(),
        format_version: FORMAT_VERSION,
        mods: snapshot.installed.clone(),
    };
    let installed_bytes = pretty_json(&installed_index)?;
    if installed_bytes.len() as u64 > MAX_INSTALLED_BYTES {
        return Err(ScpError::InvalidLayout(
            "installed.json is too large".into(),
        ));
    }
    let installed_sha256 = sha256_hex(&installed_bytes);

    let mut data_files: Vec<(PathBuf, Vec<u8>)> =
        vec![(scp.join("installed.json"), installed_bytes)];
    let mut playset_sha256 = BTreeMap::new();

    for playset in &snapshot.playsets {
        let file = PlaysetFile {
            format: FORMAT_PLAYSET.into(),
            format_version: FORMAT_VERSION,
            playset: playset.clone(),
        };
        let bytes = pretty_json(&file)?;
        if bytes.len() as u64 > MAX_PLAYSET_BYTES {
            return Err(ScpError::InvalidLayout(format!(
                "playset {} is too large",
                playset.id
            )));
        }
        playset_sha256.insert(playset.id.clone(), sha256_hex(&bytes));
        data_files.push((
            scp.join("playsets").join(format!("{}.json", playset.id)),
            bytes,
        ));
    }

    let mut staged = Vec::new();
    for (index, (destination, bytes)) in data_files.iter().enumerate() {
        let temp = temp_path(destination, generation, index);
        write_synced(&temp, bytes)?;
        staged.push((temp, destination.clone()));
    }
    for (temp, destination) in staged {
        replace_file(&temp, &destination)?;
    }

    let manifest = Manifest {
        format: FORMAT_MANIFEST.into(),
        format_version: FORMAT_VERSION,
        generation,
        generated_at_ms: snapshot.generated_at_ms,
        generated_by: GENERATED_BY.into(),
        game: snapshot.game.clone(),
        active_playset: snapshot.active_playset.clone(),
        package_set_hash: snapshot.package_set_hash.clone(),
        installed_sha256: installed_sha256.clone(),
        playset_sha256: playset_sha256.clone(),
    };
    let manifest_bytes = pretty_json(&manifest)?;
    if manifest_bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(ScpError::InvalidLayout("manifest.json is too large".into()));
    }
    let manifest_temp = temp_path(&manifest_path, generation, usize::MAX);
    write_synced(&manifest_temp, &manifest_bytes)?;
    replace_file(&manifest_temp, &manifest_path)?;

    cleanup_playsets(&scp, &playset_sha256);

    Ok(ScpWriteReport {
        generation,
        installed_sha256,
        playset_sha256,
    })
}

fn validate_manifest(manifest: &Manifest) -> Result<()> {
    if manifest.format != FORMAT_MANIFEST || manifest.format_version != FORMAT_VERSION {
        return Err(ScpError::UnsupportedFormat(format!(
            "{} v{}",
            manifest.format, manifest.format_version
        )));
    }
    if manifest.generation == 0 {
        return Err(ScpError::InvalidLayout("generation is zero".into()));
    }
    validate_game(&manifest.game)?;
    if !is_sha256(&manifest.package_set_hash) || !is_sha256(&manifest.installed_sha256) {
        return Err(ScpError::InvalidLayout("invalid manifest hash".into()));
    }
    for (id, hash) in &manifest.playset_sha256 {
        if !valid_id(id) || !is_sha256(hash) {
            return Err(ScpError::InvalidLayout(format!(
                "invalid playset entry: {id}"
            )));
        }
    }
    if let Some(active) = &manifest.active_playset
        && !valid_id(active)
    {
        return Err(ScpError::InvalidLayout("invalid active playset".into()));
    }
    Ok(())
}

fn validate_installed_index(index: &InstalledIndex) -> Result<()> {
    if index.format != FORMAT_INSTALLED || index.format_version != FORMAT_VERSION {
        return Err(ScpError::UnsupportedFormat(format!(
            "{} v{}",
            index.format, index.format_version
        )));
    }
    validate_mods(&index.mods)
}

fn validate_playset_file(file: &PlaysetFile) -> Result<()> {
    if file.format != FORMAT_PLAYSET || file.format_version != FORMAT_VERSION {
        return Err(ScpError::UnsupportedFormat(format!(
            "{} v{}",
            file.format, file.format_version
        )));
    }
    validate_playset(&file.playset)
}

fn validate_snapshot(snapshot: &ScpSnapshot) -> Result<()> {
    validate_game(&snapshot.game)?;
    if !is_sha256(&snapshot.package_set_hash) {
        return Err(ScpError::InvalidLayout("invalid package set hash".into()));
    }
    validate_mods(&snapshot.installed)?;
    let mut ids = BTreeSet::new();
    let mut active_count = 0;
    for playset in &snapshot.playsets {
        validate_playset(playset)?;
        if !ids.insert(playset.id.clone()) {
            return Err(ScpError::InvalidLayout(format!(
                "duplicate playset: {}",
                playset.id
            )));
        }
        if playset.active {
            active_count += 1;
        }
    }
    if active_count > 1 {
        return Err(ScpError::InvalidLayout(
            "more than one active playset".into(),
        ));
    }
    if let Some(active) = &snapshot.active_playset
        && !ids.contains(active)
    {
        return Err(ScpError::InvalidLayout(
            "active playset is not defined".into(),
        ));
    }
    let installed: BTreeSet<&str> = snapshot
        .installed
        .iter()
        .map(|module| module.id.as_str())
        .collect();
    for module in &snapshot.installed {
        for playset in &module.playsets {
            if !ids.contains(playset) {
                return Err(ScpError::InvalidLayout(format!(
                    "mod {} references missing playset {playset}",
                    module.id
                )));
            }
        }
    }
    for playset in &snapshot.playsets {
        for member in &playset.members {
            if !installed.contains(member.mod_id.as_str()) {
                return Err(ScpError::InvalidLayout(format!(
                    "playset {} references missing mod {}",
                    playset.id, member.mod_id
                )));
            }
        }
    }
    Ok(())
}

fn validate_game(game: &ScpGame) -> Result<()> {
    if game.id.trim().is_empty() {
        return Err(ScpError::InvalidLayout("empty game id".into()));
    }
    if !valid_rel_path(&game.data_dir) {
        return Err(ScpError::InvalidLayout("invalid game data dir".into()));
    }
    if let Some(build) = &game.build_id
        && build.trim().is_empty()
    {
        return Err(ScpError::InvalidLayout("empty build id".into()));
    }
    let mut products = BTreeSet::new();
    for product in &game.products {
        if product.trim().is_empty() || !products.insert(product) {
            return Err(ScpError::InvalidLayout("invalid product list".into()));
        }
    }
    Ok(())
}

fn validate_mods(mods: &[InstalledMod]) -> Result<()> {
    let mut ids = BTreeSet::new();
    for module in mods {
        if !valid_id(&module.id) || module.version.trim().is_empty() {
            return Err(ScpError::InvalidLayout("invalid mod identity".into()));
        }
        if !ids.insert(module.id.clone()) {
            return Err(ScpError::InvalidLayout(format!(
                "duplicate mod: {}",
                module.id
            )));
        }
        if module.files.is_empty() && module.runtime_files.is_empty() {
            return Err(ScpError::InvalidLayout(format!(
                "mod {} has no files",
                module.id
            )));
        }
        for file in module.files.iter().chain(&module.runtime_files) {
            if !valid_rel_path(&file.release_path)
                || !valid_rel_path(&file.install_path)
                || file.install_name.contains('/')
                || file.install_name.contains('\\')
                || !is_sha256(&file.sha256)
                || file.restore_sha256.as_ref().is_some_and(|hash| {
                    !is_sha256(hash)
                        || file.kind != "bundled-runtime"
                        || !file.install_path.eq_ignore_ascii_case("SimCity/d3d9.dll")
                })
                || file.kind.trim().is_empty()
                || file.role.trim().is_empty()
            {
                return Err(ScpError::InvalidLayout(format!(
                    "invalid file in mod {} (installed.json): {} -> {} [{}]",
                    module.id, file.release_path, file.install_path, file.install_name
                )));
            }
        }
        for dep in module
            .dependencies
            .requires
            .iter()
            .chain(&module.dependencies.optional)
            .chain(&module.dependencies.conflicts)
        {
            if !valid_id(&dep.id) || dep.version.trim().is_empty() {
                return Err(ScpError::InvalidLayout(format!(
                    "invalid dependency in mod {}",
                    module.id
                )));
            }
        }
        for playset in &module.playsets {
            if !valid_id(playset) {
                return Err(ScpError::InvalidLayout("invalid playset reference".into()));
            }
        }
    }
    Ok(())
}

fn validate_playset(playset: &Playset) -> Result<()> {
    if !valid_id(&playset.id) || playset.name.trim().is_empty() {
        return Err(ScpError::InvalidLayout("invalid playset identity".into()));
    }
    if !is_sha256(&playset.package_set_hash) {
        return Err(ScpError::InvalidLayout(
            "invalid playset package hash".into(),
        ));
    }
    let mut mods = BTreeSet::new();
    for member in &playset.members {
        if !valid_id(&member.mod_id)
            || member.version.trim().is_empty()
            || !mods.insert(member.mod_id.clone())
        {
            return Err(ScpError::InvalidLayout(format!(
                "invalid member in playset {}",
                playset.id
            )));
        }
        for path in &member.install_paths {
            if !valid_rel_path(path) {
                return Err(ScpError::InvalidLayout(format!(
                    "invalid member path in playset {}",
                    playset.id
                )));
            }
        }
    }
    Ok(())
}

fn valid_id(value: &str) -> bool {
    (1..=128).contains(&value.len())
        && !value.starts_with(['-', '.'])
        && !value.ends_with(['-', '.'])
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'.'
        })
}

fn valid_rel_path(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 240
        && !value.starts_with('/')
        && !value.starts_with('\\')
        && !value.contains('\\')
        && !value.contains(':')
        && value
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn parse_json<T: for<'de> Deserialize<'de>>(bytes: &[u8], label: &str) -> Result<T> {
    serde_json::from_slice(bytes)
        .map_err(|error| ScpError::InvalidJson(format!("{label}: {error}")))
}

fn pretty_json<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    serde_json::to_vec_pretty(value)
        .map_err(|error| ScpError::InvalidJson(format!("serialize: {error}")))
}

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err(ScpError::InvalidLayout(format!(
            "{} is missing or too large",
            path.display()
        )));
    }
    Ok(fs::read(path)?)
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn temp_path(destination: &Path, generation: u64, index: usize) -> PathBuf {
    let name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("scp");
    destination.with_file_name(format!(
        ".{name}.tmp-{}-{generation}-{index}",
        std::process::id()
    ))
}

fn write_synced(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

fn replace_file(temp: &Path, destination: &Path) -> Result<()> {
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(temp, destination)?;
    Ok(())
}

fn cleanup_playsets(scp: &Path, keep: &BTreeMap<String, String>) {
    let Ok(entries) = fs::read_dir(scp.join("playsets")) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_suffix(".json") else {
            continue;
        };
        if !keep.contains_key(id) {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/scp-test")
            .join(std::process::id().to_string())
    }

    fn sample_snapshot() -> ScpSnapshot {
        let file = ScpFile {
            restore_sha256: None,
            release_path: "payload/packages/OpenSCP_test.package".into(),
            install_name: "OpenSCP_test.package".into(),
            install_path: "SimCityData/OpenSCP_test.package".into(),
            sha256: sha256_hex(b"package-bytes"),
            size: 13,
            kind: "dbpf-package".into(),
            role: "building-main".into(),
        };
        ScpSnapshot {
            generated_at_ms: 1_700_000_000_000,
            game: ScpGame {
                id: "simcity-2013".into(),
                data_dir: "SimCityData".into(),
                build_id: None,
                products: vec!["base".into()],
            },
            active_playset: Some("default".into()),
            package_set_hash: empty_package_set_hash(),
            installed: vec![InstalledMod {
                id: "org.example.hope-building".into(),
                version: "1.0.0".into(),
                origin: ModOrigin::Scmod,
                name: BTreeMap::from([("zh-CN".into(), "希望大厦".into())]),
                content_kinds: vec!["building".into()],
                dependencies: ScpDependencies::default(),
                files: vec![file],
                runtime_files: vec![],
                playsets: vec!["default".into()],
            }],
            playsets: vec![Playset {
                id: "default".into(),
                name: "原版体验".into(),
                active: true,
                updated_at_ms: 1_700_000_000_000,
                package_set_hash: empty_package_set_hash(),
                members: vec![PlaysetMember {
                    mod_id: "org.example.hope-building".into(),
                    version: "1.0.0".into(),
                    enabled: true,
                    install_paths: vec!["SimCityData/OpenSCP_test.package".into()],
                    dependencies_ok: Some(true),
                }],
            }],
        }
    }

    #[test]
    fn invalid_file_identifies_owner_and_paths() {
        let mut snapshot = sample_snapshot();
        snapshot.installed[0].files[0].sha256.clear();
        let error = validate_mods(&snapshot.installed).unwrap_err().to_string();
        for value in [
            "org.example.hope-building",
            "payload/packages/OpenSCP_test.package",
            "SimCityData/OpenSCP_test.package",
            "installed.json",
        ] {
            assert!(error.contains(value), "{error}");
        }
    }

    #[test]
    fn native_package_roundtrip() {
        let root = test_root().join("native");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let mut snapshot = sample_snapshot();
        let local_id = format!("local.{}", "a".repeat(64));
        let module = &mut snapshot.installed[0];
        module.id = local_id.clone();
        module.version = "0.0.0-local".into();
        module.origin = ModOrigin::NativePackage;
        module.content_kinds = vec!["mixed".into()];
        module.dependencies = ScpDependencies::default();
        module.files[0].release_path = "TestLegacyMod.package".into();
        module.files[0].install_name = "TestLegacyMod.package".into();
        module.files[0].install_path = "DawnNativeTest/TestLegacyMod.package".into();
        module.files[0].kind = "native-package".into();
        module.files[0].role = "legacy-package".into();
        module.playsets = vec!["default".into()];
        snapshot.playsets[0].members[0].mod_id = local_id;
        snapshot.playsets[0].members[0].version = "0.0.0-local".into();
        snapshot.playsets[0].members[0].install_paths =
            vec!["DawnNativeTest/TestLegacyMod.package".into()];
        snapshot.playsets[0].members[0].dependencies_ok = None;

        let report = write(&root, &snapshot).unwrap();
        assert_eq!(report.generation, 1);
        let read_back = read(&root).unwrap();
        assert_eq!(read_back.installed[0].origin, ModOrigin::NativePackage);
        assert_eq!(read_back.playsets[0].members[0].dependencies_ok, None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn roundtrip_and_hash_check() {
        let root = test_root().join("roundtrip");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let snapshot = sample_snapshot();
        let report = write(&root, &snapshot).unwrap();
        assert_eq!(report.generation, 1);

        let read_back = read(&root).unwrap();
        assert_eq!(read_back.manifest.generation, 1);
        assert_eq!(read_back.installed.len(), 1);
        assert_eq!(read_back.playsets.len(), 1);
        assert_eq!(read_back.playsets[0].members.len(), 1);

        let installed_path = scp_dir(&root).join("installed.json");
        let mut bytes = fs::read(&installed_path).unwrap();
        bytes.push(b' ');
        fs::write(&installed_path, bytes).unwrap();
        match read(&root) {
            Err(ScpError::HashMismatch(name)) => assert_eq!(name, "installed.json"),
            other => panic!("expected hash mismatch, got {other:?}"),
        }

        let _ = fs::remove_dir_all(&root);
    }
}
