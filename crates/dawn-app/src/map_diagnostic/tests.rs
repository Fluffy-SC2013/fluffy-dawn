use super::*;
use serde_json::json;
use std::io::Write;

fn fixture(name: &str) -> PathBuf {
    let root = PathBuf::from(std::env::var_os("TMP").unwrap()).join(format!(
        "map-{name}-{}-{}",
        std::process::id(),
        platform::format::now_ms()
    ));
    fs::create_dir_all(root.join("SimCityData")).unwrap();
    for name in ["SimCity_App.package", "SimCity_Game.package"] {
        fs::write(root.join("SimCityData").join(name), b"fixture").unwrap();
    }
    fs::create_dir_all(root.join("SimCity")).unwrap();
    let mut head = [0u8; 512];
    head[..2].copy_from_slice(b"MZ");
    head[60] = 128;
    head[128..130].copy_from_slice(b"PE");
    head[132..134].copy_from_slice(&0x14cu16.to_le_bytes());
    head[148] = 224;
    head[150] = 2;
    head[152..154].copy_from_slice(&0x10bu16.to_le_bytes());
    fs::write(root.join("SimCity/SimCity.exe"), head).unwrap();
    root
}
fn package(root: &Path) {
    let mut file =
        File::create(root.join(format!("SimCityData/OpenSCP_{}.package", "a".repeat(64)))).unwrap();
    let start = 96 + 0x200014;
    let mut h = [0u32; 24];
    h[0] = 0x46504244;
    h[9] = 2;
    h[11] = 64;
    h[16] = start;
    for word in h.into_iter().chain([0, 0x40000, 0x40000, 0, 0x2000]) {
        file.write_all(&word.to_le_bytes()).unwrap();
    }
    file.seek(SeekFrom::Start(start.into())).unwrap();
    for word in [
        4u32, 0, 0x08068aed, 0, 0, 0, 0, 0, 0, 0x03e421f0, 1, 0x8238c400, 96, 0x200014, 0x200014, 0,
    ] {
        file.write_all(&word.to_le_bytes()).unwrap();
    }
}
fn record(root: &Path) -> dawn_scp::ScpFile {
    fs::write(root.join(DLL), b"managed").unwrap();
    dawn_scp::ScpFile {
        release_path: String::new(),
        install_name: "d3d9.dll".into(),
        install_path: DLL.into(),
        sha256: dawn_sdk::hash_file(&root.join(DLL)).unwrap(),
        role: "shared-runtime".into(),
        restore_sha256: None,
        size: 7,
        kind: String::new(),
    }
}
#[test]
fn clean_plugin_and_missing_runtime_are_distinct_and_read_only() {
    let root = fixture("clean");
    let read = || inspect(&root, std::iter::empty()).unwrap();
    assert_eq!(read(), MapCheck::Ready);
    fs::remove_file(root.join("SimCityData/SimCity_App.package")).unwrap();
    assert_eq!(read(), MapCheck::Unknown);
    fs::write(root.join(DLL), b"third-party").unwrap();
    assert_eq!(read(), MapCheck::Plugin);
    assert_eq!(fs::read(root.join(DLL)).unwrap(), b"third-party");
    fs::remove_file(root.join(DLL)).unwrap();
    package(&root);
    assert_eq!(read(), MapCheck::Missing);
    assert!(!root.join(DLL).exists());
    fs::write(root.join("SimCity/SimCity.exe"), b"unknown").unwrap();
    assert_eq!(read(), MapCheck::Unknown);
}

#[test]
fn guard_only_stops_broken_managed_entries() {
    let root = fixture("guard");
    let mut f = record(&root);
    fs::write(root.join(INI), b"[map]\nenvironment=0x00000001\nwidth=8192").unwrap();
    fs::write(root.join(REPORT), b"stale").unwrap();
    assert!(check_managed_entry(&root, std::iter::once(&f)).is_ok());
    fs::write(root.join(DLL), b"late plugin").unwrap();
    assert!(check_managed_entry(&root, std::iter::once(&f)).is_err());
    assert!(check_managed_entry(&root, std::iter::empty()).is_ok());
    fs::remove_file(root.join(DLL)).unwrap();
    assert!(check_managed_entry(&root, std::iter::once(&f)).is_err());
    f.role = "external-runtime".into();
    assert!(check_managed_entry(&root, std::iter::once(&f)).is_ok());
}
#[test]
fn overwritten_after_install_and_legacy_records() {
    let root = fixture("late");
    let mut f = record(&root);
    assert_eq!(inspect(&root, [&f].into_iter()).unwrap(), MapCheck::Config);
    fs::write(root.join(INI), b"[map]\nwidth=2048").unwrap();
    assert_eq!(inspect(&root, [&f].into_iter()).unwrap(), MapCheck::Config);
    fs::write(root.join(DLL), b"late plugin").unwrap();
    assert_eq!(inspect(&root, [&f].into_iter()).unwrap(), MapCheck::Changed);
    f.role = "external-runtime".into();
    f.sha256 = dawn_sdk::hash_file(&root.join(DLL)).unwrap();
    assert_eq!(inspect(&root, [&f].into_iter()).unwrap(), MapCheck::Changed);
    assert_eq!(fs::read(root.join(DLL)).unwrap(), b"late plugin");
}
#[test]
fn report_requires_matching_files_and_actual_hooks() {
    let root = fixture("reports");
    let f = record(&root);
    let read = || inspect(&root, std::iter::once(&f)).unwrap();
    fs::write(
        root.join(INI),
        b"[map]\r\nenvironment=0x00000001\r\nwidth=8192\r\n",
    )
    .unwrap();
    assert_eq!(read(), MapCheck::NoMaps);
    package(&root);
    assert_eq!(read(), MapCheck::Unverified);
    let mut report = json!({"state":"active","configuredEnvironment":"0x00000001","hooksInstalled":true,"discoveredMaps":1,"contract":"openscp.native-8k/2026-12-14-r12"});
    for (key, v, expected) in [
        ("hooksInstalled", json!(false), MapCheck::Inactive),
        ("hooksInstalled", json!(true), MapCheck::Active),
        ("discoveredMaps", json!(2), MapCheck::Stale),
        ("discoveredMaps", json!(0), MapCheck::Inactive),
        ("discoveredMaps", json!(1), MapCheck::Active),
        (
            "d3d9Backend",
            json!("system (backend load failed)"),
            MapCheck::Fallback,
        ),
        ("state", json!("disabled"), MapCheck::Inactive),
    ] {
        report[key] = v;
        fs::write(root.join(REPORT), report.to_string()).unwrap();
        assert_eq!(read(), expected);
    }
    File::options()
        .write(true)
        .open(root.join(REPORT))
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();
    assert_eq!(read(), MapCheck::Stale);
}
