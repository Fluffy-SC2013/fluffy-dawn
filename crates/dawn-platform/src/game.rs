use dawn_domain::GameInstallation;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY};

pub fn detect(override_root: Option<&str>) -> Option<GameInstallation> {
    let mut candidates: Vec<(PathBuf, String)> = Vec::new();
    if let Some(root) = override_root.filter(|value| !value.trim().is_empty()) {
        // An explicitly selected instance must never fall through to another installation.
        return normalize(Path::new(root))
            .map(|(root, data)| build_installation(root, data, "设置中的手动路径".into()));
    }
    push_registry_candidates(&mut candidates);
    for path in default_paths() {
        candidates.push((path, "常见安装路径".to_string()));
    }
    for path in scan_known_parents() {
        candidates.push((path, "目录扫描".to_string()));
    }

    let mut seen = HashSet::new();
    for (path, source) in candidates {
        if let Some((root, data_dir)) = normalize(&path) {
            if !seen.insert(root.clone()) {
                continue;
            }
            return Some(build_installation(root, data_dir, source));
        }
    }
    None
}

fn normalize(path: &Path) -> Option<(PathBuf, PathBuf)> {
    if path.join("SimCityData").is_dir() {
        return Some((path.to_path_buf(), path.join("SimCityData")));
    }
    if path
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("SimCityData"))
        && path.is_dir()
        && let Some(parent) = path.parent()
    {
        return Some((parent.to_path_buf(), path.to_path_buf()));
    }
    if path.join("SimCity").join("SimCityData").is_dir() {
        let root = path.join("SimCity");
        return Some((root.clone(), root.join("SimCityData")));
    }
    if let Some(parent) = path.parent()
        && parent.join("SimCityData").is_dir()
    {
        return Some((parent.to_path_buf(), parent.join("SimCityData")));
    }
    None
}

fn build_installation(root: PathBuf, data_dir: PathBuf, source: String) -> GameInstallation {
    let exe = installation_executable(&root).map(|path| path.to_string_lossy().into_owned());
    let products = installation_products(&data_dir);
    let package_count = fs::read_dir(&data_dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| {
                    entry
                        .path()
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("package"))
                })
                .count()
        })
        .unwrap_or(0);

    GameInstallation {
        root: root.to_string_lossy().into_owned(),
        data_dir: data_dir.to_string_lossy().into_owned(),
        exe,
        source,
        products,
        package_count,
    }
}

pub fn installation_products(data_dir: &Path) -> Vec<String> {
    let mut products = vec!["base".to_string()];
    if data_dir.join("SimCityDataEP1.package").is_file() {
        products.push("ep1".to_string());
    }
    if data_dir.join("SimCityDataDeluxe.package").is_file() {
        products.push("deluxe".to_string());
    }
    products
}

/// Never infer a build from a previous inventory, a folder name or a user label.
pub fn installation_build(data: &Path) -> Option<String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    fs::File::open(data.join("version_data.txt"))
        .ok()?
        .take(64 * 1024 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > 64 * 1024 {
        return None;
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut builds = text
        .trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|line| {
            let (key, value) = line.split_once(':')?;
            if !key.trim().eq_ignore_ascii_case("Build Version") {
                return None;
            }
            value.split_whitespace().next()
        });
    let build = builds.next()?;
    (build.len() <= 128 && !build.contains(char::is_control) && builds.all(|b| b == build))
        .then(|| build.to_owned())
}

fn default_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for key in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(base) = std::env::var_os(key) {
            let base = PathBuf::from(base);
            paths.push(base.join("Origin Games").join("SimCity"));
            paths.push(base.join("EA Games").join("SimCity"));
        }
    }
    paths
}

fn fixed_drives() -> Vec<PathBuf> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLogicalDrives() -> u32;
        fn GetDriveTypeW(root: *const u16) -> u32;
    }
    const DRIVE_FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    (b'A'..=b'Z')
        .filter_map(|letter| {
            if mask & (1 << (letter - b'A')) == 0 {
                return None;
            }
            let root = format!("{}:/", char::from(letter));
            let wide: Vec<_> = root.encode_utf16().chain([0]).collect();
            (unsafe { GetDriveTypeW(wide.as_ptr()) } == DRIVE_FIXED).then(|| PathBuf::from(root))
        })
        .collect()
}

fn scan_known_parents() -> Vec<PathBuf> {
    // Search conventional library folders on local fixed volumes only.
    let mut parents = Vec::new();
    for root in fixed_drives() {
        for name in ["Games", "EA Games", "ea-games", "Origin Games"] {
            parents.push(root.join(name));
        }
    }
    if let Some(base) = std::env::var_os("ProgramFiles(x86)") {
        let base = PathBuf::from(base);
        parents.push(base.join("Origin Games"));
        parents.push(base.join("EA Games"));
    }
    if let Some(base) = std::env::var_os("ProgramFiles") {
        let base = PathBuf::from(base);
        parents.push(base.join("Origin Games"));
        parents.push(base.join("EA Games"));
    }

    let mut found = Vec::new();
    for parent in parents {
        if !parent.is_dir() {
            continue;
        }
        for entry in WalkDir::new(&parent)
            .max_depth(3)
            .follow_links(false)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !entry.file_type().is_dir() {
                continue;
            }
            let path = entry.path();
            if path.join("SimCityData").is_dir()
                || path.join("SimCity").join("SimCityData").is_dir()
            {
                found.push(path.to_path_buf());
                if found.len() >= 16 {
                    return found;
                }
            }
        }
    }
    found
}

fn push_registry_candidates(out: &mut Vec<(PathBuf, String)>) {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let views = [
        ("32 位注册表", KEY_WOW64_32KEY),
        ("64 位注册表", KEY_WOW64_64KEY),
    ];

    for (view, flag) in views {
        for base in [r"SOFTWARE\Maxis", r"SOFTWARE\WOW6432Node\Maxis"] {
            let Ok(root) = hklm.open_subkey_with_flags(base, KEY_READ | flag) else {
                continue;
            };
            for name in root.enum_keys().flatten() {
                if !name.to_ascii_lowercase().contains("simcity") {
                    continue;
                }
                let Ok(key) = root.open_subkey(&name) else {
                    continue;
                };
                if let Ok(dir) = key.get_value::<String, _>("Install Dir") {
                    out.push((PathBuf::from(dir), format!("{view} Maxis")));
                }
            }
        }

        for base in [
            r"SOFTWARE\Origin Games",
            r"SOFTWARE\WOW6432Node\Origin Games",
            r"SOFTWARE\EA Games",
            r"SOFTWARE\WOW6432Node\EA Games",
        ] {
            let Ok(root) = hklm.open_subkey_with_flags(base, KEY_READ | flag) else {
                continue;
            };
            for name in root.enum_keys().flatten() {
                let Ok(key) = root.open_subkey(&name) else {
                    continue;
                };
                let display: String = key.get_value("DisplayName").unwrap_or_default();
                if !display.to_ascii_lowercase().contains("simcity")
                    && !name.to_ascii_lowercase().contains("simcity")
                {
                    continue;
                }
                if let Ok(dir) = key.get_value::<String, _>("Install Dir") {
                    out.push((PathBuf::from(dir), format!("{view} EA/Origin")));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edition_and_build_follow_each_installation_and_updates() {
        let root = std::env::temp_dir().join(format!(
            "dawn-builds-{}-{}",
            std::process::id(),
            crate::format::now_ms()
        ));
        let a = root.join("A/SimCityData");
        let b = root.join("B/SimCityData");
        for data in [&a, &b] {
            fs::create_dir_all(data).unwrap();
        }
        let file = a.join("version_data.txt");
        fs::write(&file, "\u{feff}Build Version: 7.0.241 additional details").unwrap();
        fs::write(b.join("version_data.txt"), "build version: custom-b").unwrap();
        fs::write(a.join("SimCityDataEP1.package"), []).unwrap();
        assert_eq!(installation_build(&a).as_deref(), Some("7.0.241"));
        assert_eq!(installation_build(&b).as_deref(), Some("custom-b"));
        assert_eq!(installation_products(&a), ["base", "ep1"]);
        assert_eq!(installation_products(&b), ["base"]);
        fs::write(&file, "Build Version: 10.42").unwrap();
        fs::remove_file(a.join("SimCityDataEP1.package")).unwrap();
        assert_eq!(installation_build(&a).as_deref(), Some("10.42"));
        assert_eq!(installation_products(&a), ["base"]);
        fs::write(&file, "Build Version: one\nBuild Version: two").unwrap();
        assert_eq!(installation_build(&a), None);
        fs::remove_file(file).unwrap();
        assert_eq!(installation_build(&a), None);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn selected_installation_can_move_and_use_unicode() {
        let root = PathBuf::from(std::env::var_os("TMP").unwrap())
            .join(format!("社区 Game Library {}", std::process::id()));
        let data = root.join("SimCityData");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(root.join("SimCity")).unwrap();
        std::fs::write(root.join("SimCity/SimCity.exe"), b"fixture").unwrap();
        for choice in [&root, &data, &root.join("SimCity")] {
            let result = detect(Some(choice.to_str().unwrap())).unwrap();
            assert_eq!(Path::new(&result.root), root);
            assert_eq!(Path::new(&result.data_dir), data);
            assert!(result.exe.is_some());
        }
    }

    #[test]
    fn unavailable_explicit_instance_never_falls_back_to_a_discovered_game() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/absent-instance-20261203")
            .join(format!("missing-{}", std::process::id()));
        assert!(!path.exists());
        assert!(detect(Some(path.to_str().unwrap())).is_none());
    }
}

pub fn installation_executable(root: &Path) -> Option<PathBuf> {
    dawn_sdk::STOCK_EXECUTABLES
        .iter()
        .map(|relative| root.join(relative))
        .find(|candidate| candidate.is_file())
}
