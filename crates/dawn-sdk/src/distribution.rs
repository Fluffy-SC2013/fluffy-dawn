use openscp_sdk::distribution::{
    self as scmod,
    manifest::{FileKind, Target},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Media {
    pub path: String,
    pub caption: BTreeMap<String, String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Presentation {
    pub description: BTreeMap<String, String>,
    pub authors: Vec<String>,
    pub license: Option<String>,
    pub avatar: Option<Media>,
    pub gallery: Vec<Media>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Requirement {
    pub id: String,
    pub version: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Payload {
    pub path: String,
    pub digest: String,
    pub size: u64,
    pub role: String,
    pub naming: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportedMod {
    pub id: String,
    pub version: String,
    pub name: BTreeMap<String, String>,
    pub kinds: Vec<String>,
    pub archive_hash: String,
    pub files: Vec<Payload>,
    pub presentation: Presentation,
    #[serde(default)]
    pub extensions: BTreeMap<String, serde_json::Value>,
    pub requires: Vec<Requirement>,
    pub optional: Vec<Requirement>,
    pub conflicts: Vec<Requirement>,
    pub platforms: Vec<String>,
    pub build_ids: Vec<String>,
    pub products: Vec<String>,
    pub has_save_payloads: bool,
}
pub fn localized<'a>(values: &'a BTreeMap<String, String>, locale: &str) -> &'a str {
    values
        .get(locale)
        .or_else(|| values.get("en-US"))
        .or_else(|| values.values().next())
        .map(String::as_str)
        .unwrap_or("")
}
pub fn limits() -> scmod::Limits {
    scmod::Limits {
        max_archive_bytes: 2 << 30,
        max_total_bytes: 4 << 30,
        max_file_bytes: 1 << 30,
        max_files: 4096,
        ..scmod::Limits::default()
    }
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn safe_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}
pub fn media_path(root: &Path, media: &Media) -> Option<PathBuf> {
    let root = root.canonicalize().ok()?;
    let path = root.join(&media.path).canonicalize().ok()?;
    (path.starts_with(&root) && valid_image(&path)).then_some(path)
}
fn valid_image(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if meta.len() > 16 << 20 {
        return false;
    }
    let Ok(reader) = image::ImageReader::open(path).and_then(|r| r.with_guessed_format()) else {
        return false;
    };
    if !matches!(
        reader.format(),
        Some(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP)
    ) {
        return false;
    }
    reader.into_dimensions().is_ok_and(|(w, h)| {
        w > 0 && h > 0 && w <= 8192 && h <= 8192 && u64::from(w) * u64::from(h) <= 32_000_000
    })
}
pub fn load_library(root: &Path) -> Vec<ImportedMod> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut records: Vec<_> = entries
        .take(1024)
        .filter_map(|entry| {
            let path = entry.ok()?.path().join("record.json");
            if fs::metadata(&path).ok()?.len() > 2 << 20 {
                return None;
            }
            let package: ImportedMod = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
            if !safe_hash(&package.archive_hash)
                || !root
                    .join(&package.archive_hash)
                    .join("content.scmod")
                    .is_file()
            {
                return None;
            }
            Some(package)
        })
        .collect();
    // Import time breaks ties for same-version content revisions.
    records.sort_by_key(|p| {
        fs::metadata(root.join(&p.archive_hash).join("record.json"))
            .and_then(|m| m.modified())
            .ok()
    });
    records
}
pub fn compare_mod_versions(a: &str, b: &str) -> std::cmp::Ordering {
    match (semver::Version::parse(a), semver::Version::parse(b)) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        _ => a.cmp(b),
    }
}
pub fn import_archive(source: &Path, root: &Path) -> Result<ImportedMod> {
    import_archive_inner(source, root).map_err(|error| format!("{error}\n{}", source.display()))
}

fn import_archive_inner(source: &Path, root: &Path) -> Result<ImportedMod> {
    fs::create_dir_all(root).map_err(error)?;
    let staging = root.join(format!(
        ".import-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(error)?
            .as_nanos()
    ));
    fs::create_dir(&staging).map_err(error)?;
    let result = (|| {
        let archive_path = staging.join("content.scmod");
        let input = fs::File::open(source).map_err(error)?;
        let mut limited = input.take(limits().max_archive_bytes + 1);
        let mut output = fs::File::create(&archive_path).map_err(error)?;
        if std::io::copy(&mut limited, &mut output).map_err(error)? > limits().max_archive_bytes {
            return Err("SCMOD archive exceeds Dawn's size budget".into());
        }
        drop(limited);
        output.flush().map_err(error)?;
        drop(output);
        let mut archive = scmod::verify(
            fs::File::open(&archive_path).map_err(error)?,
            &limits(),
            &scmod::OperationContext::default(),
        )
        .map_err(error)?;
        let m = archive.manifest().clone();
        let hash = archive.report().archive_sha256.as_str().to_owned();
        scmod::install::security::inspect(&m, &hash).map_err(|e| format!("{e}\nMod · {}", m.id))?;
        let kinds = m
            .content_kinds
            .iter()
            .map(|k| {
                serde_json::to_value(k)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect();
        let mut package = ImportedMod {
            id: m.id.clone(),
            version: m.version.clone(),
            name: m.name.clone(),
            kinds,
            archive_hash: hash.clone(),
            files: Vec::new(),
            presentation: Presentation {
                description: m.description.clone(),
                authors: m.authors.iter().map(|a| a.name.clone()).collect(),
                license: m.license.clone(),
                ..Presentation::default()
            },
            extensions: m.extensions.clone(),
            requires: m
                .runtime
                .requires
                .iter()
                .map(|d| Requirement {
                    id: d.id.clone(),
                    version: d.version.clone(),
                })
                .collect(),
            optional: m
                .runtime
                .optional
                .iter()
                .map(|d| Requirement {
                    id: d.id.clone(),
                    version: d.version.clone(),
                })
                .collect(),
            conflicts: m
                .runtime
                .conflicts
                .iter()
                .map(|d| Requirement {
                    id: d.id.clone(),
                    version: d.version.clone(),
                })
                .collect(),
            platforms: m.runtime.game.platforms.clone(),
            build_ids: m.runtime.game.build_ids.clone(),
            products: m.runtime.game.required_products.clone(),
            has_save_payloads: m.files.iter().any(|f| f.target == Target::SaveFamily),
        };
        for file in &m.files {
            if file.target == Target::GameData {
                if file.kind != FileKind::DbpfPackage {
                    return Err(format!(
                        "Unsupported game-data payload: {} · {}",
                        m.id, file.path
                    ));
                }
                package.files.push(Payload {
                    path: file.path.clone(),
                    digest: file.sha256.as_str().into(),
                    size: file.size,
                    role: file.role.clone(),
                    naming: file.naming_policy.clone().unwrap_or_default(),
                });
            }
        }
        fs::create_dir(staging.join("media")).map_err(error)?;
        let mut extract_image =
            |path: &str, caption: BTreeMap<String, String>| -> Result<Option<Media>> {
                let file = m
                    .files
                    .iter()
                    .find(|f| f.path == path)
                    .ok_or_else(|| format!("Missing presentation image: {} · {path}", m.id))?;
                if file.size > 16 << 20 {
                    return Ok(None);
                }
                let extension = Path::new(path)
                    .extension()
                    .and_then(|x| x.to_str())
                    .unwrap_or("png");
                if !["png", "jpg", "jpeg", "webp"].contains(&extension.to_lowercase().as_str()) {
                    return Ok(None);
                }
                let name = format!("{}.{}", file.sha256.as_str(), extension);
                let dest = staging.join("media").join(&name);
                let mut output = fs::File::create(&dest).map_err(error)?;
                archive
                    .copy_file(path, &mut output, &scmod::OperationContext::default())
                    .map_err(error)?;
                drop(output);
                Ok(valid_image(&dest).then(|| Media {
                    path: format!("{hash}/media/{name}"),
                    caption,
                }))
            };
        if let Some(path) = &m.avatar {
            package.presentation.avatar = extract_image(path, BTreeMap::new())?;
        }
        for image in &m.gallery {
            if let Some(image) = extract_image(&image.path, image.caption.clone())? {
                package.presentation.gallery.push(image);
            }
        }
        fs::write(
            staging.join("record.json"),
            serde_json::to_vec_pretty(&package).map_err(error)?,
        )
        .map_err(error)?;
        // Windows cannot rename a cache directory while the ZIP reader holds
        // its content.scmod file open.
        drop(archive);
        let destination = root.join(&hash);
        if destination.exists() {
            let library_root = root.canonicalize().map_err(error)?;
            let actual = destination.canonicalize().map_err(error)?;
            if !actual.starts_with(&library_root) || !actual.is_dir() {
                return Err("Invalid cache directory".into());
            }
            let media = actual.join("media");
            fs::create_dir_all(&media).map_err(error)?;
            if !media.canonicalize().map_err(error)?.starts_with(&actual) {
                return Err("Invalid cache media directory".into());
            }
            // The freshly verified record and images repair old/incomplete imports.
            // Publish the record last so readers never see references to missing media.
            for entry in fs::read_dir(staging.join("media")).map_err(error)? {
                let entry = entry.map_err(error)?;
                fs::rename(entry.path(), media.join(entry.file_name())).map_err(error)?;
            }
            fs::rename(staging.join("content.scmod"), actual.join("content.scmod"))
                .map_err(error)?;
            fs::rename(staging.join("record.json"), actual.join("record.json")).map_err(error)?;
            return Ok(package);
        }
        fs::rename(&staging, &destination).map_err(error)?;
        Ok(package)
    })();
    // This directory was created above, is a direct child of the supplied library root,
    // and is never used for a game installation or caller-selected source file.
    if staging.is_dir() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}
/// Inventory names come from the same verified manifest contract as SDK deployment.
/// Hosts must not reconstruct native names from a policy while ignoring extensions.
pub fn native_install_names(
    package: &ImportedMod,
    root: &Path,
) -> Result<BTreeMap<String, String>> {
    if !safe_hash(&package.archive_hash) {
        return Err("Invalid archive identity".into());
    }
    let archive = scmod::verify(
        fs::File::open(root.join(&package.archive_hash).join("content.scmod")).map_err(error)?,
        &limits(),
        &Default::default(),
    )
    .map_err(error)?;
    if archive.report().archive_sha256.as_str() != package.archive_hash {
        return Err("Cached archive changed".into());
    }
    archive
        .manifest()
        .files
        .iter()
        .filter(|file| file.target == Target::GameData)
        .map(|file| {
            Ok((
                file.path.clone(),
                scmod::install::native_install_name(file, &archive.manifest().extensions)?,
            ))
        })
        .collect()
}
pub fn stage_payloads(package: &ImportedMod, root: &Path, destination: &Path) -> Result<()> {
    if !safe_hash(&package.archive_hash) {
        return Err("Invalid archive identity".into());
    }
    let mut archive = scmod::verify(
        fs::File::open(root.join(&package.archive_hash).join("content.scmod")).map_err(error)?,
        &limits(),
        &scmod::OperationContext::default(),
    )
    .map_err(error)?;
    if archive.report().archive_sha256.as_str() != package.archive_hash {
        return Err("Cached archive changed".into());
    }
    let expected: Vec<_> = archive
        .manifest()
        .files
        .iter()
        .filter(|f| f.target == Target::GameData)
        .collect();
    if expected.len() != package.files.len()
        || package.files.iter().zip(&expected).any(|(a, b)| {
            a.path != b.path
                || a.digest != b.sha256.as_str()
                || a.size != b.size
                || a.naming != b.naming_policy.as_deref().unwrap_or_default()
        })
    {
        return Err("Cached payload plan changed".into());
    }
    fs::create_dir_all(destination).map_err(error)?;
    for file in &package.files {
        if !safe_hash(&file.digest) {
            return Err("Invalid payload identity".into());
        }
        let mut output = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(destination.join(format!("{}.package", file.digest)))
            .map_err(error)?;
        archive
            .copy_file(&file.path, &mut output, &scmod::OperationContext::default())
            .map_err(error)?;
        output.sync_all().map_err(error)?;
        drop(output);
        if hash_file(&destination.join(format!("{}.package", file.digest)))? != file.digest {
            return Err("Payload readback failed".into());
        }
    }
    Ok(())
}
pub fn matches_version(range: &str, version: &str) -> bool {
    match (
        scmod::VersionRange::parse(range),
        semver::Version::parse(version),
    ) {
        (Ok(r), Ok(v)) => r.matches(&v),
        _ => false,
    }
}
pub fn hash_file(path: &Path) -> Result<String> {
    let mut input = fs::File::open(path).map_err(error)?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        let n = input.read(&mut buffer).map_err(error)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

/// The cache is a discovery index only. The SDK verifies candidates and owns
/// version selection, conflict checks, installed receipts and deployment order.
pub fn resolve_install(
    root: &Path,
    package: &ImportedMod,
    environment: &crate::manager::Environment,
    targets: &crate::InstallTargets,
) -> Result<crate::manager::Resolution> {
    use crate::manager;
    let mut catalog = manager::Catalog::default();
    let path = |hash: &str| root.join(hash).join("content.scmod");
    catalog.add(
        &path(&package.archive_hash),
        environment,
        &limits(),
        &Default::default(),
    )?;
    catalog.pin(&package.id, &package.archive_hash)?;
    let request = crate::Dependency {
        id: package.id.clone(),
        version: format!("={}", package.version),
    };
    let index = load_library(root).into_iter().map(|item| {
        let panel = item
            .extensions
            .get(scmod::install::bundled::EXTENSION)
            .and_then(scmod::install::bundled::panel_candidate)
            .is_some();
        let archive = path(&item.archive_hash);
        (item.id, item.archive_hash, archive, panel)
    });
    let mut graph = catalog.resolve_cached(
        request,
        targets,
        environment,
        &limits(),
        &Default::default(),
        index,
    )?;
    // An explicit host-controlled trust file can authorize later compatible
    // releases without taking executable trust from a mod or game receipt.
    if let (Some(releases), Some(path)) = (
        graph.native_releases(),
        std::env::var_os("DAWN_NATIVE_8K_TRUST"),
    ) {
        let path = PathBuf::from(path);
        if !path.is_absolute() || fs::metadata(&path).map_err(error)?.len() > 65536 {
            return Err("Invalid DAWN_NATIVE_8K_TRUST file".into());
        }
        let pins: BTreeMap<String, String> =
            serde_json::from_slice(&fs::read(path).map_err(error)?).map_err(error)?;
        for (contract, sha256) in pins {
            apply_saved_release(releases, &contract, &sha256)?;
        }
    }
    Ok(graph)
}

// Early Dawn approvals used the previous date for the same R9 binary.
// Normalize saved approvals only. Archive contracts still go through the SDK unchanged.
pub fn apply_saved_release(
    catalog: &mut crate::RuntimeCatalog,
    contract: &str,
    hash: &str,
) -> Result<()> {
    let contract = match contract {
        "openscp.native-8k/2026-12-12-r9" => "openscp.native-8k/2026-12-13-r9",
        other => other,
    };
    catalog.trust_release(contract, hash)
}

#[test]
fn legacy_approval_requires_the_builtin_r9_digest() {
    let mut catalog = crate::RuntimeCatalog::default();
    let old = "openscp.native-8k/2026-12-12-r9";
    let hash = openscp_sdk::distribution::install::native_8k::R9_DLL_SHA256;
    apply_saved_release(&mut catalog, old, hash).unwrap();
    assert!(apply_saved_release(&mut catalog, old, &"a".repeat(64)).is_err());
    assert!(catalog.trust_release(old, hash).is_err());
}
