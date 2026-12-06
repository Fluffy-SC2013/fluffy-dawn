//! Portable installed presentation data; independent from the launcher's archive cache.
use crate::{ImportedMod, import_archive, media_path};
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Clone)]
pub struct InstalledPresentation {
    pub package: ImportedMod,
    pub media_root: PathBuf,
}
fn safe_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit())
}
fn child(root: &Path, parent: &Path, name: &str) -> Result<PathBuf, String> {
    let path = parent.join(name);
    if path.exists() {
        if !path.is_dir() {
            return Err("Invalid presentation directory".into());
        }
    } else {
        fs::create_dir(&path).map_err(|e| e.to_string())?;
    }
    let path = path.canonicalize().map_err(|e| e.to_string())?;
    if !path.starts_with(root) {
        return Err("Presentation directory escapes game root".into());
    }
    Ok(path)
}
pub fn persist_presentation(
    package: &ImportedMod,
    library: &Path,
    game: &Path,
) -> Result<(), String> {
    if !safe_hash(&package.archive_hash) {
        return Err("Invalid archive identity".into());
    }
    let root = game.canonicalize().map_err(|e| e.to_string())?;
    let dawn = child(&root, &root, ".dawn")?;
    let media_root = child(&root, &dawn, "presentation")?;
    let destination = child(&root, &media_root, &package.archive_hash)?;
    let record = destination.join("record.json");
    if record.is_file()
        && record
            .canonicalize()
            .is_ok_and(|p| p.starts_with(&destination))
        && fs::metadata(&record).is_ok_and(|m| m.len() <= 2 << 20)
    {
        if let Ok(bytes) = fs::read(&record) {
            if let Ok(old) = serde_json::from_slice::<ImportedMod>(&bytes) {
                let same = serde_json::to_value(&old).ok() == serde_json::to_value(package).ok();
                if same
                    && old
                        .presentation
                        .avatar
                        .iter()
                        .chain(&old.presentation.gallery)
                        .all(|m| media_path(&media_root, m).is_some())
                {
                    return Ok(());
                }
            }
        }
    }
    // Reconstruct authors, description and media from a verified archive, not cached JSON.
    let verified = import_archive(
        &library.join(&package.archive_hash).join("content.scmod"),
        library,
    )?;
    if verified.archive_hash != package.archive_hash {
        return Err("Cached archive changed".into());
    }
    let images = child(&root, &destination, "media")?;
    for media in verified
        .presentation
        .avatar
        .iter()
        .chain(&verified.presentation.gallery)
    {
        let prefix = format!("{}/media/", verified.archive_hash);
        let name = media
            .path
            .strip_prefix(&prefix)
            .ok_or("Invalid media path")?;
        if name.contains(['/', '\\']) || name.is_empty() {
            return Err("Invalid media path".into());
        }
        let source = media_path(library, media).ok_or("Missing presentation image")?;
        let target = images.join(name);
        let staging = images.join(format!("{name}.tmp"));
        fs::copy(source, &staging).map_err(|e| e.to_string())?;
        fs::rename(staging, target).map_err(|e| e.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(&verified).map_err(|e| e.to_string())?;
    let staging = destination.join("record.json.tmp");
    fs::write(&staging, bytes).map_err(|e| e.to_string())?;
    fs::rename(staging, record).map_err(|e| e.to_string())
}
pub fn load_presentations(game: &Path) -> Vec<InstalledPresentation> {
    let Ok(root) = game.canonicalize() else {
        return vec![];
    };
    let Ok(media_root) = root.join(".dawn/presentation").canonicalize() else {
        return vec![];
    };
    if !media_root.starts_with(&root) {
        return vec![];
    }
    let Ok(entries) = fs::read_dir(&media_root) else {
        return vec![];
    };
    entries
        .take(4096)
        .filter_map(|entry| {
            let directory = entry.ok()?.path();
            let name = directory.file_name()?.to_str()?;
            if !safe_hash(name) {
                return None;
            }
            let record = directory.join("record.json").canonicalize().ok()?;
            if !record.starts_with(&media_root) || fs::metadata(&record).ok()?.len() > 2 << 20 {
                return None;
            }
            let package: ImportedMod = serde_json::from_slice(&fs::read(record).ok()?).ok()?;
            if package.archive_hash != name {
                return None;
            }
            Some(InstalledPresentation {
                package,
                media_root: media_root.clone(),
            })
        })
        .collect()
}
