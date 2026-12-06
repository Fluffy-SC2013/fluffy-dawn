use dawn_domain::UnmanagedPackage;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

// Fixed shipped filenames, not a prefix rule: community mods may also start
// with SimCity_. Match case-insensitively for Windows installations.
const STOCK_PACKAGES: &[&str] = &[
    "SimCity_App.package",
    "SimCity_Audio_Banks.package",
    "SimCity_Audio_MusicStreams.package",
    "SimCity_Audio_SpeechBanks.package",
    "SimCity_Audio_Streams.package",
    "SimCity_DLC0.package",
    "SimCity_Game.package",
    "SimCity_Graphics.package",
    "SimCity_RegionTerrain0.package",
    "SimCity_RegionTerrain1.package",
    "SimCity_Updater.package",
    "SimCityDataEP1.package",
    "SimCityDataDeluxe.package",
];

fn is_stock_package(name: &std::ffi::OsStr) -> bool {
    STOCK_PACKAGES
        .iter()
        .any(|stock| name.eq_ignore_ascii_case(stock))
}

pub fn scan(data_dir: &Path) -> (Vec<UnmanagedPackage>, usize) {
    let mut packages = Vec::new();
    if let Ok(entries) = fs::read_dir(data_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file()
                || is_stock_package(&entry.file_name())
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan_excludes_exact_stock_names_but_keeps_third_party_packages() {
        let root = std::env::temp_dir().join(format!(
            "dawn-stock-scan-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        for name in STOCK_PACKAGES {
            fs::write(root.join(name.to_ascii_uppercase()), b"stock").unwrap();
        }
        for name in [
            "SimCity_SkipIntroMovie_v2.package",
            "SimCity_App_Custom.package",
            "000_OpenSCP_fixture.package",
            "my-filter.package",
        ] {
            fs::write(root.join(name), b"mod").unwrap();
        }
        fs::write(root.join("readme.txt"), b"text").unwrap();
        let (packages, _) = scan(&root);
        let names: Vec<_> = packages.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "000_OpenSCP_fixture.package",
                "my-filter.package",
                "SimCity_App_Custom.package",
                "SimCity_SkipIntroMovie_v2.package"
            ]
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn real_installations_exclude_stock_files_without_modifying_them() {
        let Some(paths) = std::env::var_os("DAWN_STOCK_SCAN_DIRS") else {
            return;
        };
        for root in std::env::split_paths(&paths) {
            let (packages, _) = scan(&root);
            assert!(
                packages
                    .iter()
                    .all(|p| !is_stock_package(std::ffi::OsStr::new(&p.name)))
            );
            let expected = fs::read_dir(&root)
                .unwrap()
                .flatten()
                .filter(|entry| {
                    entry.path().is_file()
                        && entry
                            .path()
                            .extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("package"))
                        && !is_stock_package(&entry.file_name())
                })
                .count();
            assert_eq!(packages.len(), expected);
        }
    }
}
