use super::*;
pub(super) fn load(
    data: &Path,
    scan: &ScanSnapshot,
    installed: &[dawn_scp::InstalledMod],
) -> (
    Vec<dawn_sdk::ImportedMod>,
    Vec<dawn_sdk::InstalledPresentation>,
) {
    let root = data.join("scmod");
    let mut library = dawn_sdk::load_library(&root);
    if let Some(legacy) = platform::legacy_app_data_dir().map(|p| p.join("scmod")) {
        if legacy != root {
            for package in dawn_sdk::load_library(&legacy) {
                if installed
                    .iter()
                    .any(|m| catalog::package_matches(m, &package))
                    && !library
                        .iter()
                        .any(|p| p.archive_hash == package.archive_hash)
                {
                    if let Ok(verified) = dawn_sdk::import_archive(
                        &legacy.join(&package.archive_hash).join("content.scmod"),
                        &root,
                    ) {
                        library.push(verified);
                    }
                }
            }
        }
    }
    let presentations = if let Some(game) = &scan.game {
        for package in &library {
            if installed
                .iter()
                .any(|m| catalog::package_matches(m, package))
            {
                // Optional presentation snapshots do not change installation outcome.
                // The verified launcher archive remains available if the game directory is read-only.
                let _ = dawn_sdk::persist_presentation(package, &root, Path::new(&game.root));
            }
        }
        library = dawn_sdk::load_library(&root);
        dawn_sdk::load_presentations(Path::new(&game.root))
    } else {
        vec![]
    };
    (library, presentations)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_real_configuration_resolves_home_and_recovers_legacy_presentation_in_sandbox() {
        let Some(game) = std::env::var_os("DAWN_REAL_GAME_ROOT").map(PathBuf::from) else {
            return;
        };
        let original = dawn_scp::read(&game).unwrap();
        let stock = game.join("SimCity/SimCity.exe");
        assert_eq!(
            dawn_sdk::select_launch_executable(&game.join("SimCityData"), &stock, None, &[])
                .unwrap(),
            stock.canonicalize().unwrap()
        );
        let sandbox = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/presentation-recovery")
            .join(format!(
                "{}-{}",
                std::process::id(),
                platform::format::now_ms()
            ));
        let temporary_game = sandbox.join("game");
        fs::create_dir_all(temporary_game.join("SimCityData")).unwrap();
        let scan = ScanSnapshot {
            game: Some(GameInstallation {
                root: temporary_game.to_string_lossy().into(),
                data_dir: temporary_game.join("SimCityData").to_string_lossy().into(),
                exe: None,
                source: "fixture".into(),
                products: vec![],
                package_count: 0,
            }),
            ..Default::default()
        };
        let (library, stored) = load(&sandbox.join("data"), &scan, &original.installed);
        let road_id = "org.openscp.project.p8d64b3d4f526726d4745f99ae60c1094";
        let items =
            catalog::with_presentations(&scan, &original.installed, &library, &stored, "zh-CN");
        let road = items.iter().find(|i| i.id == road_id).unwrap();
        assert_eq!(road.presentation.authors, ["Fluffy_CX"]);
        assert!(road.presentation.avatar.is_some());
        assert!(!road.presentation.gallery.is_empty());
        let without_cache =
            catalog::with_presentations(&scan, &original.installed, &[], &stored, "en-US");
        let road = without_cache.iter().find(|i| i.id == road_id).unwrap();
        assert_eq!(road.presentation.authors, ["Fluffy_CX"]);
        assert!(
            dawn_sdk::media_path(
                road.media_root.as_deref().unwrap(),
                road.presentation.avatar.as_ref().unwrap()
            )
            .is_some()
        );
        // Same ID/version cannot attach metadata from a different payload or role.
        let mut changed = original
            .installed
            .iter()
            .find(|m| m.id == road_id)
            .unwrap()
            .clone();
        changed.files[0].sha256 = "0".repeat(64);
        assert!(
            !library
                .iter()
                .any(|p| catalog::package_matches(&changed, p))
        );
    }
}
