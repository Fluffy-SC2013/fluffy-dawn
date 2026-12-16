#![cfg(windows)]

use dawn_sdk::{ProcessState, ensure_installation_stopped, scan_installation_process};
use openscp_sdk::distribution as codec;
use std::{fs, path::PathBuf};

fn root(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "dawn-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    path.canonicalize().unwrap()
}

#[test]
fn game_presence_follows_live_images_not_launcher_prefix_or_original_pid() {
    use std::process::{Child, Command};
    // Copies of this test binary play the roles of launcher and game, without game files.
    const CHILD: &str = "DAWN_PROCESS_PROBE_CHILD";
    if std::env::var_os(CHILD).is_some() {
        std::thread::sleep(std::time::Duration::from_secs(20));
        return;
    }
    struct Probe(Child);
    impl Drop for Probe {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let game = root("离线版：Cities of Tomorrow");
    let other = root("other-game");
    let bin = game.join("SimCity");
    fs::create_dir_all(&bin).unwrap();
    let start = |path: &std::path::Path| {
        if !path.exists() {
            fs::copy(std::env::current_exe().unwrap(), path).unwrap();
        }
        Probe(
            Command::new(path)
                .env(CHILD, "1")
                .args([
                    "--exact",
                    "game_presence_follows_live_images_not_launcher_prefix_or_original_pid",
                ])
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap(),
        )
    };
    let exe = bin.join("SimCity.exe");
    fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
    let check = |running: bool| {
        let state = scan_installation_process(&game).unwrap().state;
        assert_eq!(
            state,
            if running {
                ProcessState::Running
            } else {
                ProcessState::NotRunning
            }
        );
        assert_eq!(ensure_installation_stopped(&game).is_err(), running);
        assert_eq!(
            codec::install::ensure_installation_closed(&game).is_err(),
            running
        );
    };
    let helper = start(&bin.join("SimCityLauncher.exe"));
    let unrelated = start(&other.join("SimCity.exe"));
    check(false);
    let first = start(&exe);
    check(true);
    let second = start(&exe);
    assert_ne!(first.0.id(), second.0.id());
    drop(first);
    check(true);
    drop(second);
    check(false);
    let map = start(&bin.join("SimCity-HalfCoast-8192-Frontage.exe"));
    check(true);
    drop(map);
    check(false);
    for relative in [
        "SimCity.exe",
        "SimCityUserData/Patches/UpdatedApp/SimCity.exe",
    ] {
        let path = game.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let variant = start(&path);
        check(true);
        drop(variant);
        check(false);
    }
    let custom = bin.join("Community Map Edition.exe");
    let custom_game = start(&custom);
    let selected = std::slice::from_ref(&custom);
    assert!(dawn_sdk::ensure_selected_stopped(&game, selected).is_err());
    assert!(dawn_sdk::ensure_selected_stopped(&game, &[other.join("SimCity.exe")]).is_err());
    let receipt = game.join(".openscp-map-runtime.json");
    let record = |path: &std::path::Path| {
        fs::write(
            &receipt,
            serde_json::to_vec(&serde_json::json!({
                "format":"openscp.map-runtime/1", "executable":path
            }))
            .unwrap(),
        )
        .unwrap();
    };
    record(&other.join("SimCity.exe"));
    check(false);
    record(&custom);
    check(true);
    drop(custom_game);
    dawn_sdk::ensure_selected_stopped(&game, selected).unwrap();
    check(false);
    drop((helper, unrelated));
    fs::remove_dir_all(game).unwrap();
    fs::remove_dir_all(other).unwrap();
}
