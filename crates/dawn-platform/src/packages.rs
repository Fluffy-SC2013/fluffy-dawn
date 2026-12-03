use dawn_domain::UnmanagedPackage;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

pub fn scan(data_dir: &Path) -> (Vec<UnmanagedPackage>, usize) {
    let mut packages = Vec::new();
    if let Ok(entries) = fs::read_dir(data_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file()
                || !path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("package"))
            {
                continue;
            }
            let metadata = entry.metadata().ok();
            let size = metadata.as_ref().map(|meta| meta.len()).unwrap_or(0);
            let modified_ms = metadata
                .and_then(|meta| meta.modified().ok())
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis() as i64);
            packages.push(UnmanagedPackage {
                name: entry.file_name().to_string_lossy().into_owned(),
                path: path.to_string_lossy().into_owned(),
                size,
                modified_ms,
            });
        }
    }
    packages.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });

    let openscp_records = fs::read(data_dir.join(".openscp-installations.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|value| value.as_object().map(|object| object.len()))
        .unwrap_or(0);

    (packages, openscp_records)
}
