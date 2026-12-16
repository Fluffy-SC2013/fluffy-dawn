use super::*;
use openscp_sdk::distribution::{self as codec, *};
use std::{
    collections::BTreeMap,
    fs,
    io::{Cursor, Read},
    path::PathBuf,
};

fn root(label: &str) -> PathBuf {
    let path = PathBuf::from(std::env::var_os("TMP").unwrap_or_else(|| {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp")
            .into_os_string()
    }))
    .join("dawn-sdk-compat-tests")
    .join(format!(
        "{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&path).unwrap();
    path.canonicalize().unwrap()
}
struct Sources(BTreeMap<String, Vec<u8>>);
impl ArtifactSource for Sources {
    fn open(&mut self, path: &str) -> codec::Result<Box<dyn Read + '_>> {
        Ok(Box::new(Cursor::new(self.0.get(path).unwrap().as_slice())))
    }
}
fn fixture(root: &std::path::Path, media: bool) -> PathBuf {
    fixture_kind(root, media, "building", "content-addressed")
}
fn fixture_kind(root: &std::path::Path, media: bool, kind: &str, policy: &str) -> PathBuf {
    fixture_build(root, media, kind, policy, "fixture-build")
}

fn fixture_build(
    root: &std::path::Path,
    media: bool,
    kind: &str,
    policy: &str,
    build: &str,
) -> PathBuf {
    let bytes = openscp_sdk::package::write_uncompressed_overlay(&[
        openscp_sdk::package::OverlayEntry::new(
            openscp_sdk::package::ResourceId {
                type_id: 1,
                group: 2,
                instance: 3,
            },
            b"synthetic native payload",
        ),
    ])
    .unwrap();
    let hash = Sha256Digest::of(&bytes);
    let path = format!("payload/packages/{}", hash.package_name());
    let mut sources = Sources(BTreeMap::from([(path.clone(), bytes.clone())]));
    let mut files = vec![
        serde_json::json!({"path":path,"sha256":hash,"size":bytes.len(),"kind":"dbpf-package","role":"building-main","target":"game-data","install_policy":"resource-deploy","naming_policy":policy}),
    ];
    let mut manifest = serde_json::json!({"format":"openscp.distribution","format_version":1,"id":"org.dawn.fixture","version":"1.2.3",
        "name":{"zh-CN":"测试模组","en-US":"Fixture mod"},"description":{"zh-CN":"用于测试媒体展示。","en-US":"Presentation fixture."},
        "authors":[{"name":"Dawn tests"}],"license":"MIT","content_kinds":[kind],
        "runtime":{"game":{"id":"simcity-2013","platforms":["windows-x86"],"build_ids":[build],"required_products":["base"]}}});
    if media {
        for (index, name) in [
            "avatar", "day", "night", "scene3", "scene4", "scene5", "scene6", "scene7", "scene8",
            "scene9", "scene10",
        ]
        .into_iter()
        .enumerate()
        {
            let mut png = Cursor::new(Vec::new());
            image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(96, 64, |x, y| {
                image::Rgba([x as u8, (y * 3) as u8, (100 + index * 50) as u8, 255])
            }))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
            let bytes = png.into_inner();
            let path = format!("assets/{name}.png");
            files.push(serde_json::json!({"path":path,"sha256":Sha256Digest::of(&bytes),"size":bytes.len(),"kind":"image","role":"presentation","target":"none"}));
            sources.0.insert(path, bytes);
        }
        manifest["avatar"] = serde_json::json!("assets/avatar.png");
        manifest["gallery"] = serde_json::json!([{"path":"assets/day.png","caption":{"en-US":"Day","zh-CN":"白天"}},{"path":"assets/night.png","caption":{"en-US":"Night","zh-CN":"夜晚"}}]);
        for index in 3..=10 {
            manifest["gallery"].as_array_mut().unwrap().push(serde_json::json!({"path":format!("assets/scene{index}.png"),"caption":{"en-US":format!("Scene {index}"),"zh-CN":format!("场景 {index}")}}));
        }
    }
    manifest["files"] = serde_json::json!(files);
    let manifest: Manifest = serde_json::from_value(manifest).unwrap();
    let (archive, _) = codec::write(
        Cursor::new(Vec::new()),
        &manifest,
        &mut sources,
        &Limits::default(),
        &OperationContext::default(),
    )
    .unwrap();
    let path = root.join("fixture.scmod");
    fs::write(&path, archive.into_inner()).unwrap();
    path
}
#[test]
fn imports_media_in_order_and_stages_only_verified_game_payloads() {
    let root = root("media");
    let library = root.join("library");
    let package = import_archive(&fixture(&root, true), &library).unwrap();
    assert!(media_path(&library, package.presentation.avatar.as_ref().unwrap()).is_some());
    assert_eq!(
        localized(&package.presentation.gallery[0].caption, "en-US"),
        "Day"
    );
    assert_eq!(
        localized(&package.presentation.gallery[1].caption, "zh-CN"),
        "夜晚"
    );
    assert_eq!(package.presentation.gallery.len(), 10);
    assert_eq!(load_library(&library).len(), 1);
    let stage = root.join("stage");
    stage_payloads(&package, &library, &stage).unwrap();
    assert_eq!(fs::read_dir(&stage).unwrap().count(), 1);
    assert_eq!(
        hash_file(&stage.join(format!("{}.package", package.files[0].digest))).unwrap(),
        package.files[0].digest
    );
    assert!(stage_payloads(&package, &library, &stage).is_err());
    let mut changed = package.clone();
    changed.files[0].path = "assets/avatar.png".into();
    assert!(stage_payloads(&changed, &library, &root.join("tampered")).is_err());
    assert!(!root.join("tampered").exists());
    let outside = Media {
        path: "../fixture.scmod".into(),
        caption: BTreeMap::new(),
    };
    assert!(media_path(&library, &outside).is_none());
}
#[test]
fn old_scmod_without_optional_media_imports_and_corrupt_archive_is_rejected() {
    let root = root("legacy");
    let path = fixture(&root, false);
    let library = root.join("library");
    let package = import_archive(&path, &library).unwrap();
    assert!(package.presentation.avatar.is_none());
    assert!(package.presentation.gallery.is_empty());
    fs::write(&path, b"not a zip archive").unwrap();
    let error = import_archive(&path, &library).unwrap_err();
    assert!(error.contains(path.to_string_lossy().as_ref()), "{error}");
    assert_eq!(fs::read_dir(&library).unwrap().count(), 1);
}
#[test]
fn metadata_preserves_names_basic_information_and_distinct_launch_identity() {
    let root = root("saves");
    let path = root.join("MetaData");
    let metadata = serde_json::json!({"id":"3","boxId":"39","name":"区域甲","template":{"name":"Template"},"boxes":[
        {"type":"CITY","id":"415","uid":"1026","name":"City A","isClaimed":true,"ticks":123,"updated":1700000000000u64,"resources":{"total_Residential":{"amount":456},"simoleons":{"amount":789},"mayor_Rating":{"amount":82}}},
        {"type":"GREAT_WORK","id":"416","uid":"0","name":"Not a city"}]});
    fs::write(&path, serde_json::to_vec(&metadata).unwrap()).unwrap();
    let info = read_save_metadata(&path).unwrap();
    assert_eq!(info.name.as_deref(), Some("区域甲"));
    assert_eq!(info.cities.len(), 1);
    let city = &info.cities[0];
    assert_eq!(city.name.as_deref(), Some("City A"));
    assert_eq!(city.residential_agents, Some(456));
    assert!(city.population.is_some_and(|p| p > 0));
    assert_eq!(city.simoleons, Some(789));
    assert_ne!(city.box_id, city.slot_uid);
    let executable = root.join("folder with spaces").join("SimCity.exe");
    assert_eq!(
        launch_arguments(&executable, Some(city.box_id)).unwrap(),
        ["-loadBox", "415"]
    );
    assert!(launch_arguments(&executable, None).unwrap().is_empty());
    assert!(launch_arguments(&executable, Some(0)).is_err());
    assert!(launch_arguments(&root.join("other.exe"), None).is_ok());
    assert!(launch_arguments(&root.join("other.cmd"), None).is_err());
    // Planning did not execute a process or touch the save document.
    assert!(!executable.exists());
    assert_eq!(read_save_metadata(&path).unwrap().cities[0].slot_uid, 1026);
    fs::write(path, vec![b' '; (2 << 20) + 1]).unwrap();
    assert!(read_save_metadata(&root.join("MetaData")).is_err());
}

#[test]
fn reimport_repairs_metadata_and_images_and_installed_presentation_survives_cache_loss() {
    let root = root("portable-presentation");
    let source = fixture(&root, true);
    let library = root.join("library");
    let game = root.join("game");
    fs::create_dir(&game).unwrap();
    let package = import_archive(&source, &library).unwrap();
    let avatar = package.presentation.avatar.as_ref().unwrap();
    let avatar_path = library.join(&avatar.path);
    fs::rename(&avatar_path, avatar_path.with_extension("missing")).unwrap();
    let mut bad = package.clone();
    bad.presentation = Default::default();
    fs::write(
        library.join(&package.archive_hash).join("record.json"),
        serde_json::to_vec(&bad).unwrap(),
    )
    .unwrap();
    import_archive(&source, &library).unwrap();
    let restored = load_library(&library).pop().unwrap();
    assert_eq!(restored.presentation.authors, ["Dawn tests"]);
    assert!(media_path(&library, avatar).is_some());
    persist_presentation(&restored, &library, &game).unwrap();
    let archive = library.join(&package.archive_hash).join("content.scmod");
    fs::rename(&archive, archive.with_extension("unavailable")).unwrap();
    fs::rename(&avatar_path, avatar_path.with_extension("gone")).unwrap();
    let stored = load_presentations(&game).pop().unwrap();
    assert_eq!(stored.package.presentation.authors, ["Dawn tests"]);
    assert_eq!(
        stored.package.presentation.gallery.len(),
        package.presentation.gallery.len()
    );
    assert!(
        media_path(
            &stored.media_root,
            stored.package.presentation.avatar.as_ref().unwrap()
        )
        .is_some()
    );
}
#[test]
fn home_and_stock_saves_ignore_map_receipts_but_matching_map_saves_verify_frontage() {
    let root = root("launch-routing");
    let data = root.join("SimCityData");
    fs::create_dir(&data).unwrap();
    let bin = root.join("SimCity");
    fs::create_dir(&bin).unwrap();
    let stock = bin.join("SimCity.exe");
    fs::write(&stock, b"stock").unwrap();
    let runtime = bin.join("SimCity-HalfCoast-8192-Frontage.exe");
    let receipt = root.join(".openscp-map-runtime.json");
    let document = |hash: String| serde_json::json!({"format":"openscp.map-runtime/1","executable":runtime,"sha256":hash,"environments":[123]});
    fs::write(
        &receipt,
        serde_json::to_vec(&document("0".repeat(64))).unwrap(),
    )
    .unwrap();
    assert_eq!(
        select_launch_executable(&data, &stock, None, &[123]).unwrap(),
        stock.canonicalize().unwrap()
    );
    assert_eq!(
        select_launch_executable(&data, &stock, Some(999), &[123]).unwrap(),
        stock.canonicalize().unwrap()
    );
    assert!(select_launch_executable(&data, &stock, Some(123), &[123]).is_err());
    fs::write(&runtime, b"verified map runtime").unwrap();
    fs::write(
        &receipt,
        serde_json::to_vec(&document(hash_file(&runtime).unwrap())).unwrap(),
    )
    .unwrap();
    assert_eq!(
        select_launch_executable(&data, &stock, Some(123), &[123]).unwrap(),
        runtime.canonicalize().unwrap()
    );
    assert!(select_launch_executable(&data, &stock, Some(999), &[999]).is_err());
    let renamed = bin.join("Community Edition.exe");
    fs::write(&renamed, b"stock").unwrap();
    assert_eq!(
        select_launch_executable(&data, &renamed, Some(123), &[]).unwrap(),
        renamed.canonicalize().unwrap()
    );
    assert!(select_launch_executable(&data, &std::env::current_exe().unwrap(), None, &[]).is_err());
    fs::write(&runtime, b"changed").unwrap();
    assert!(select_launch_executable(&data, &stock, Some(123), &[123]).is_err());
    fs::write(&receipt, b"broken receipt").unwrap();
    assert_eq!(
        select_launch_executable(&data, &stock, Some(999), &[]).unwrap(),
        stock.canonicalize().unwrap()
    );
    assert!(select_launch_executable(&data, &stock, Some(123), &[123]).is_err());
    assert_eq!(fs::read(&stock).unwrap(), b"stock");
}

#[test]
fn future_mod_types_and_priorities_import_without_consumer_dispatch_changes() {
    for kind in ["camera", "picture-filter", "org.future.weather-controller"] {
        let root = root("future-kind");
        let library = root.join("library");
        let package =
            import_archive(&fixture_kind(&root, false, kind, "priority:17"), &library).unwrap();
        assert_eq!(package.kinds, vec![kind]);
        assert_eq!(package.files[0].naming, "priority:17");
        assert!(
            native_install_names(&package, &library)
                .unwrap()
                .values()
                .all(|name| name.starts_with("000_00017_"))
        );
        assert_eq!(localized(&package.name, "en-US"), "Fixture mod");
        assert_eq!(load_library(&library)[0].kinds, vec![kind]);
    }
}

#[test]
fn legacy_filter_inventory_names_match_actual_sdk_deployment() {
    let root = root("legacy-filter-names");
    let path = fixture(&root, false);
    let mut source = codec::verify(
        fs::File::open(&path).unwrap(),
        &Default::default(),
        &Default::default(),
    )
    .unwrap();
    let mut manifest = source.manifest().clone();
    manifest.extensions.insert(
        "org.openscp.picture-filters".into(),
        serde_json::json!({"version":1}),
    );
    let mut bytes = Vec::new();
    let payload = manifest.files[0].path.clone();
    source
        .copy_file(&payload, &mut bytes, &Default::default())
        .unwrap();
    let mut sources = Sources(BTreeMap::from([(payload.clone(), bytes)]));
    let (archive, _) = codec::write(
        Cursor::new(Vec::new()),
        &manifest,
        &mut sources,
        &Default::default(),
        &Default::default(),
    )
    .unwrap();
    fs::write(&path, archive.into_inner()).unwrap();
    let library = root.join("library");
    let package = import_archive(&path, &library).unwrap();
    let names = native_install_names(&package, &library).unwrap();
    let game = root.join("game/SimCityData");
    let saves = root.join("saves");
    fs::create_dir_all(&game).unwrap();
    fs::create_dir_all(&saves).unwrap();
    let plan = prepare_archive(
        &library.join(&package.archive_hash).join("content.scmod"),
        &InstallTargets {
            game_data: game,
            saves,
            updates: Default::default(),
        },
        &root.join("stage"),
        &Default::default(),
        &Default::default(),
    )
    .unwrap();
    assert_eq!(
        names[&payload],
        plan.files[0]
            .destination
            .file_name()
            .unwrap()
            .to_string_lossy()
    );
    assert!(names[&payload].starts_with("000_0_PictureFilters_"));
}

#[test]
fn updates_use_sdk_events_and_rollback_host_failure() {
    let root = root("update");
    let game = root.join("game/SimCityData");
    let saves = root.join("saves");
    fs::create_dir_all(&game).unwrap();
    fs::create_dir_all(&saves).unwrap();
    let targets = InstallTargets {
        game_data: game.clone(),
        saves,
        updates: Default::default(),
    };
    let prepare = |archive: &std::path::Path, stage: &std::path::Path| {
        fs::create_dir_all(stage).unwrap();
        prepare_archive(
            archive,
            &targets,
            stage,
            &Default::default(),
            &Default::default(),
        )
        .unwrap()
    };
    let old = fixture_kind(&root, false, "building", "priority:1");
    fs::copy(&old, root.join("old.scmod")).unwrap();
    let stage = root.join("stage1");
    let plan = prepare(&old, &stage);
    assert!(matches!(plan.event().change, ModChange::Install));
    install_archive_with_event(&plan, &stage, |_, _| Ok(())).unwrap();
    let old_path = plan.files[0].destination.clone();
    let receipt = installed_receipt(&game, "org.dawn.fixture");
    let old_receipt = fs::read(&receipt).unwrap();

    let new = fixture_kind(&root, false, "camera", "priority:17");
    let stage = root.join("stage2");
    let plan = prepare(&new, &stage);
    assert!(matches!(
        plan.event().change,
        ModChange::Update {
            content_changed: Some(true),
            ..
        }
    ));
    assert!(
        install_archive_with_event(&plan, &stage, |_, _| Err::<(), _>("host failed".into()))
            .is_err()
    );
    assert_eq!(fs::read(&receipt).unwrap(), old_receipt);
    assert!(old_path.is_file());
    let stage = root.join("stage3");
    let plan = prepare(&new, &stage);
    install_archive_with_event(&plan, &stage, |event, _| {
        assert_eq!(event.current.id, "org.dawn.fixture");
        Ok(())
    })
    .unwrap();
    assert!(!old_path.exists());
    assert!(plan.files[0].destination.is_file());
    let stage = root.join("stage4");
    let plan = prepare(&new, &stage);
    assert!(matches!(plan.event().change, ModChange::Unchanged));
}

#[test]
fn sdk_installation_guard_separates_roots_and_includes_renamed_runtimes() {
    use openscp_sdk::launch::process::{ProcessCandidate, ProcessScanner, ProcessState};
    let root = root("process-scope");
    let a = root.join("a");
    let b = root.join("a-other");
    let scanner = ProcessScanner::for_installation(&a).unwrap();
    let candidate = |path| ProcessCandidate {
        pid: 42,
        executable: path,
        started_unix_ms: Some(1),
    };
    assert_eq!(
        scanner
            .classify(&[candidate(Some(b.join("SimCity/SimCity.exe")))])
            .state,
        ProcessState::NotRunning
    );
    let running = scanner.classify(&[candidate(Some(a.join("SimCity/SimCity-Map.exe")))]);
    assert_eq!(running.state, ProcessState::Running);
    assert!(running.ensure_stopped().is_err());
    assert!(
        scanner
            .classify(&[candidate(None)])
            .ensure_stopped()
            .is_err()
    );
}

#[test]
fn bundled_ui_clean_install_reuse_conflict_and_rollback() {
    let root = root("bundled-ui");
    let original = fixture(&root, false);
    let mut source = codec::verify(
        fs::File::open(original).unwrap(),
        &Default::default(),
        &Default::default(),
    )
    .unwrap();
    let mut manifest = source.manifest().clone();
    let mut native = Vec::new();
    source
        .copy_file(&manifest.files[0].path, &mut native, &Default::default())
        .unwrap();
    let ui = openscp_sdk::package::write_uncompressed_overlay(&[]).unwrap();
    let ui_path = "payload/runtime/panel.package";
    let hash = Sha256Digest::of(&ui);
    manifest.files.push(
        serde_json::from_value(serde_json::json!({
            "path":ui_path,"sha256":hash,"size":ui.len(),"kind":"opaque",
            "role":"bundled-runtime","target":"none"
        }))
        .unwrap(),
    );
    manifest.extensions.insert(
        "org.openscp.bundled-runtime".into(),
        serde_json::json!({
            "version":1,"runtime":null,"ui":[{"name":"openscp-panel-runtime-v1.package",
            "candidate":ui_path,"sha256":hash}]
        }),
    );
    let mut sources = Sources(BTreeMap::from([
        (manifest.files[0].path.clone(), native),
        (ui_path.into(), ui.clone()),
    ]));
    let game = root.join("game/SimCityData");
    let saves = root.join("saves");
    fs::create_dir_all(&game).unwrap();
    fs::create_dir_all(&saves).unwrap();
    let targets = InstallTargets {
        game_data: game.clone(),
        saves,
        updates: Default::default(),
    };
    // A candidate in the container (even with an optional requirement) must
    // not make an ordinary asset take ownership of an existing panel.
    let panel = game.join("openscp-panel-runtime-v1.package");
    let optional = codec::manifest::Dependency {
        id: "org.openscp.panel-runtime".into(),
        version: ">=1.0.0 <2.0.0".into(),
    };
    manifest.runtime.optional.push(optional.clone());
    let (bytes, _) = codec::write(
        Cursor::new(Vec::new()),
        &manifest,
        &mut sources,
        &Default::default(),
        &Default::default(),
    )
    .unwrap();
    let plain = root.join("ordinary.scmod");
    fs::write(&plain, bytes.into_inner()).unwrap();
    let isolated = root.join("ordinary/SimCityData");
    fs::create_dir_all(&isolated).unwrap();
    let existing = isolated.join(panel.file_name().unwrap());
    fs::write(&existing, b"another mod's panel").unwrap();
    let staging = root.join("ordinary-stage");
    let plan = prepare_archive(
        &plain,
        &InstallTargets {
            game_data: isolated,
            saves: root.join("saves"),
            updates: Default::default(),
        },
        &staging,
        &Default::default(),
        &Default::default(),
    )
    .unwrap();
    assert!(plan.shared_ui().as_array().unwrap().is_empty());
    assert!(plan.runtime().is_null());
    install_archive_with_event(&plan, &staging, |_, _| Ok(())).unwrap();
    assert_eq!(fs::read(existing).unwrap(), b"another mod's panel");
    manifest.runtime.optional.clear();
    manifest.runtime.requires.push(optional);
    for (index, id) in [
        "org.dawn.first",
        "org.dawn.first",
        "org.dawn.second",
        "org.dawn.second",
    ]
    .iter()
    .enumerate()
    {
        manifest.id = (*id).into();
        if index == 3 {
            manifest.version = "1.2.4".into();
        }
        let (bytes, _) = codec::write(
            Cursor::new(Vec::new()),
            &manifest,
            &mut sources,
            &Default::default(),
            &Default::default(),
        )
        .unwrap();
        let archive = root.join(format!("{index}.scmod"));
        fs::write(&archive, bytes.into_inner()).unwrap();
        let stage = root.join(format!("stage{index}"));
        fs::create_dir_all(&stage).unwrap();
        let plan = prepare_archive(
            &archive,
            &targets,
            &stage,
            &Default::default(),
            &Default::default(),
        )
        .unwrap();
        let modified = fs::metadata(&panel).and_then(|m| m.modified()).ok();
        install_archive_with_event(&plan, &stage, |_, _| Ok(())).unwrap();
        if let Some(before) = modified {
            assert_eq!(fs::metadata(&panel).unwrap().modified().unwrap(), before);
        }
        assert_eq!(
            fs::read(game.join("openscp-panel-runtime-v1.package")).unwrap(),
            ui
        );
    }
    // A host commit failure must preserve both shared bytes and the old receipt.
    let receipt = installed_receipt(&game, "org.dawn.second");
    let old = fs::read(&receipt).unwrap();
    let stage = root.join("rollback");
    fs::create_dir_all(&stage).unwrap();
    let plan = prepare_archive(
        &root.join("3.scmod"),
        &targets,
        &stage,
        &Default::default(),
        &Default::default(),
    )
    .unwrap();
    assert!(
        install_archive_with_event(&plan, &stage, |_, _| Err::<(), _>("host failure".into()))
            .is_err()
    );
    assert_eq!(fs::read(receipt).unwrap(), old);
    fs::write(
        game.join("openscp-panel-runtime-v1.package"),
        b"foreign runtime",
    )
    .unwrap();
    let stage = root.join("conflict");
    fs::create_dir_all(&stage).unwrap();
    assert!(
        prepare_archive(
            &root.join("3.scmod"),
            &targets,
            &stage,
            &Default::default(),
            &Default::default()
        )
        .is_err()
    );
    assert_eq!(
        fs::read(game.join("openscp-panel-runtime-v1.package")).unwrap(),
        b"foreign runtime"
    );
}

#[test]
#[ignore = "requires DAWN_TEST_MAP pointing to an OpenSCP 8K SCMOD"]
fn resolve_local_development_map_on_observed_build() {
    let root = root("observed-build");
    let library = root.join("library");
    let source = PathBuf::from(std::env::var_os("DAWN_TEST_MAP").unwrap());
    let package = import_archive(&source, &library).unwrap();
    assert_eq!(package.build_ids, ["openscp-local-development"]);
    let targets = InstallTargets {
        game_data: root.join("game/SimCityData"),
        saves: root.join("saves"),
        updates: Default::default(),
    };
    fs::create_dir_all(&targets.game_data).unwrap();
    fs::create_dir_all(&targets.saves).unwrap();
    let mut env = manager::Environment {
        platform: "windows-x86".into(),
        build_id: "unlisted-build".into(),
        products: ["base".into()].into(),
    };
    let mut graph = resolve_install(&library, &package, &env, &targets).unwrap();
    assert!(graph.native_releases().is_some());
    manager::install(
        &graph,
        &targets,
        &root.join("stage"),
        &Default::default(),
        &Default::default(),
        |_, _, _| Ok(()),
    )
    .unwrap();
    let bin = root.join("game/SimCity");
    assert!(bin.join("d3d9.dll").is_file());
    assert!(bin.join("OpenSCP-map-runtime.ini").is_file());
    assert!(!bin.join("SimCity.exe").exists());
    env.products.clear();
    assert!(
        matches!(resolve_install(&library, &package, &env, &targets),
        Err(e) if e.starts_with("game_incompatible:"))
    );
    env.products.insert("base".into());
    env.platform = "other".into();
    assert!(
        matches!(resolve_install(&library, &package, &env, &targets),
        Err(e) if e.starts_with("game_incompatible:"))
    );
}

#[test]
fn explicit_game_build_remains_required() {
    let root = root("build-pin");
    let source = fixture(&root, false);
    let mut env = manager::Environment {
        platform: "windows-x86".into(),
        build_id: "fixture-build".into(),
        products: ["base".into()].into(),
    };
    let check = |env: &manager::Environment| {
        manager::Catalog::default().add(&source, env, &Default::default(), &Default::default())
    };
    check(&env).unwrap();
    for (build, reason) in [("different", "build"), ("", "unknown_build")] {
        env.build_id = build.into();
        assert!(
            check(&env)
                .unwrap_err()
                .starts_with(&format!("game_incompatible: {reason}:"))
        );
    }
}

#[test]
fn portable_mod_allows_unlisted_or_missing_build_but_checks_products_and_platform() {
    let root = root("portable-compatibility");
    let source = fixture_build(
        &root,
        false,
        "building",
        "content-addressed",
        "openscp-local-development",
    );
    let mut env = manager::Environment {
        platform: "windows-x86".into(),
        build_id: String::new(),
        products: ["base".into()].into(),
    };
    let check = |env: &manager::Environment| {
        manager::Catalog::default().add(&source, env, &Default::default(), &Default::default())
    };
    for build in ["", "7.1.3", "custom-edition"] {
        env.build_id = build.into();
        check(&env).unwrap();
    }
    env.products.clear();
    assert!(
        check(&env)
            .unwrap_err()
            .starts_with("game_incompatible: product:")
    );
    env.products.insert("base".into());
    env.platform = "other".into();
    assert!(
        check(&env)
            .unwrap_err()
            .starts_with("game_incompatible: platform:")
    );
}
