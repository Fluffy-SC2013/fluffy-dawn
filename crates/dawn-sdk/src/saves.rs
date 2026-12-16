//! Read-only, bounded city preview. Generated images stay in memory.
use openscp_sdk::save::{
    Limits, Save,
    metadata::{RegionSummary, SnapshotName},
    resource_output::{ImageScale, OutputMode},
};
use std::{fs, io::Read, path::Path};

#[derive(Clone, Debug)]
pub struct ResourceStatistics {
    pub map_id: u32,
    pub side: usize,
    pub minimum: i32,
    pub maximum: i32,
    pub signed_total: i64,
    pub positive_cells: usize,
    pub negative_cells: usize,
}
pub struct ResourcePreview {
    pub kind: String,
    pub png: Vec<u8>,
    pub statistics: ResourceStatistics,
}
pub struct CityPreview {
    pub metadata: super::CityMetadata,
    pub snapshot_ticks: Option<u32>,
    pub saved_ms: Option<u64>,
    pub environment: Option<u32>,
    pub scripts_version: Option<u32>,
    pub map_count: usize,
    pub matches_metadata: Option<bool>,
    pub note: Option<String>,
    pub city_map: Option<Vec<u8>>,
    pub resources: Vec<ResourcePreview>,
}
fn bounded_read(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err("Save input limit exceeded".into());
    }
    Ok(bytes)
}
pub fn read_city_preview(region: &Path, slot_uid: u64) -> Result<CityPreview, String> {
    read_city(region, slot_uid, true)
}
pub fn read_city_environment(region: &Path, slot_uid: u64) -> Result<Option<u32>, String> {
    Ok(read_city(region, slot_uid, false)?.environment)
}
pub fn read_city_launch_environment(
    region: &Path,
    slot_uid: u64,
    expected_box: u64,
) -> Result<Option<u32>, String> {
    let city = read_city(region, slot_uid, false)?;
    if city.metadata.box_id != expected_box {
        return Err("城市存档已变化，请刷新存档列表。".into());
    }
    Ok(city.environment)
}
pub fn scoped_city(
    context: &crate::save_context::Context,
    region: &Path,
    slot: u64,
) -> Result<crate::save_context::City, String> {
    let region = region.canonicalize().map_err(|e| e.to_string())?;
    context
        .scan(Default::default())
        .map_err(|e| format!("{}: {e}", e.code()))?
        .regions
        .into_iter()
        .find(|r| r.directory() == region)
        .and_then(|r| r.cities.into_iter().find(|c| c.summary.slot_uid == slot))
        .ok_or_else(|| "该城市不属于当前游戏的存档分组，请重新扫描。".into())
}
pub fn read_scoped_city_environment(
    context: &crate::save_context::Context,
    region: &Path,
    slot: u64,
    expected_box: u64,
) -> Result<Option<u32>, String> {
    let city = scoped_city(context, region, slot)?;
    if city.summary.box_id != expected_box {
        return Err("城市存档已变化，请重新扫描。".into());
    }
    let save = context
        .preview_city(&city, Default::default(), Limits::default())
        .map_err(|e| format!("{}: {e}", e.code()))?;
    Ok(Some(
        save.inspect()
            .map_err(|e| e.to_string())?
            .header
            .environment,
    ))
}
pub fn read_scoped_city_preview(
    game_data: &Path,
    context: &crate::save_context::Context,
    region: &Path,
    slot: u64,
) -> Result<CityPreview, String> {
    let city = scoped_city(context, region, slot)?;
    let save = context
        .preview_city(&city, Default::default(), Limits::default())
        .map_err(|e| format!("{}: {e}", e.code()))?;
    read_city_impl(region, slot, true, Some((save, game_data)))
}
fn read_city(region: &Path, slot_uid: u64, images: bool) -> Result<CityPreview, String> {
    read_city_impl(region, slot_uid, images, None)
}
fn read_city_impl(
    region: &Path,
    slot_uid: u64,
    images: bool,
    scoped: Option<(Save, &Path)>,
) -> Result<CityPreview, String> {
    let root = region.canonicalize().map_err(|e| e.to_string())?;
    let summary = RegionSummary::parse(
        &bounded_read(&root.join("misc/MetaData"), 2 << 20)?,
        2 << 20,
        1024,
    )
    .map_err(|e| e.to_string())?;
    let city = summary
        .cities
        .iter()
        .find(|c| c.slot_uid == slot_uid)
        .ok_or("City slot not found")?;
    if city.claimed != Some(true) && images {
        return Err("Unclaimed city slots cannot be expanded".into());
    }
    let metadata = serde_json::from_value(serde_json::to_value(city).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let mut preview = CityPreview {
        metadata,
        snapshot_ticks: None,
        saved_ms: None,
        environment: None,
        scripts_version: None,
        map_count: 0,
        matches_metadata: None,
        note: None,
        city_map: None,
        resources: vec![],
    };
    if city.claimed != Some(true) {
        return Ok(preview);
    }
    let dir = root.join(slot_uid.to_string());
    if !dir.is_dir() {
        preview.note = Some("No city snapshot is available".into());
        return Ok(preview);
    }
    let dir = dir.canonicalize().map_err(|e| e.to_string())?;
    if !dir.starts_with(&root) {
        return Err("City snapshot is outside the region directory".into());
    }
    let mut names = Vec::new();
    for (i, entry) in fs::read_dir(&dir).map_err(|e| e.to_string())?.enumerate() {
        if i >= 4096 {
            return Err("Too many city snapshot files".into());
        }
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().map_err(|e| e.to_string())?.is_file()
            && SnapshotName::parse(&name).is_ok()
        {
            names.push(name);
        }
    }
    let Some(name) =
        SnapshotName::latest(names.iter().map(String::as_str), 4096).map_err(|e| e.to_string())?
    else {
        preview.note = Some("No city snapshot is available".into());
        return Ok(preview);
    };
    let path = dir.join(name).canonicalize().map_err(|e| e.to_string())?;
    if !path.starts_with(&dir) {
        return Err("Snapshot resolves outside the city directory".into());
    }
    let game_data = scoped.as_ref().map(|(_, data)| *data);
    let save = match scoped {
        Some((save, _)) => save,
        None => Save::parse(&bounded_read(&path, 128 << 20)?, Limits::default())
            .map_err(|e| format!("{}: {e}", e.code()))?,
    };
    let binding = summary
        .bind_snapshot(slot_uid, name, &save)
        .map_err(|e| e.to_string())?;
    let snapshot = save.inspect().map_err(|e| e.to_string())?;
    preview.snapshot_ticks = Some(snapshot.header.ticks);
    preview.saved_ms = Some(binding.saved_unix_ms);
    preview.environment = Some(snapshot.header.environment);
    preview.scripts_version = Some(snapshot.header.scripts_version);
    preview.matches_metadata = binding.metadata_matches_snapshot;
    preview.map_count = snapshot.maps.len();
    if !images {
        return Ok(preview);
    }
    if let Some(data) = game_data {
        preview.city_map = render_city_map(&save, snapshot.header.environment, data);
    }
    for grid in snapshot.resource_grids() {
        if let Some(output) = snapshot
            .resource_output(grid.map_id, OutputMode::Png, ImageScale::default())
            .map_err(|e| e.to_string())?
        {
            preview.resources.push(ResourcePreview {
                kind: grid.kind.to_owned(),
                png: output.png.ok_or("PNG output missing")?,
                statistics: ResourceStatistics {
                    map_id: grid.map_id,
                    side: grid.side,
                    minimum: grid.minimum,
                    maximum: grid.maximum,
                    signed_total: grid.signed_total,
                    positive_cells: grid.positive_cells,
                    negative_cells: grid.negative_cells,
                },
            });
        }
    }
    Ok(preview)
}

// Optional and read-only. Match the actual save environment, never the package name.
fn render_city_map(save: &Save, environment: u32, data: &Path) -> Option<Vec<u8>> {
    use openscp_sdk::{ResourceId, package::Package, restoration, save_visualization::Scene};

    let terrain = ResourceId {
        type_id: 0x03e421f0,
        group: environment,
        instance: 0x8238c400,
    };
    let sources: Vec<_> = restoration::package_paths(data)
        .ok()?
        .into_iter()
        .filter_map(|path| Package::open(path).ok())
        .collect();
    // Preserve SDK search order. A malformed override should not hide a valid terrain.
    let mut scene = sources
        .iter()
        .filter(|p| p.entries().iter().any(|e| e.id == terrain))
        .find_map(|map| Scene::read(save, map, &sources, 2_000_000, [0; 3]).ok())?;
    // This camera looks straight down. Only depth changes, never the saved XY
    // curve. Put centerlines at the SDK heightfield ceiling so the original
    // terrain cannot hide tunnels or road cuts. Keep shaded buildings on top.
    const TERRAIN_CEILING_M: f32 = 1024.0;
    for point in &mut scene.geometry.lines {
        point[2] = TERRAIN_CEILING_M;
    }
    scene.png(scene.overview(1536)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overview_requires_matching_terrain_and_ignores_bad_packages() {
        use openscp_sdk::package::{OverlayEntry, ResourceId, write_uncompressed_overlay_to_path};
        let dir = std::env::temp_dir().join(format!(
            "dawn-overview-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let env = 0x12345678;
        let mut words: Vec<u32> = vec![20, 12, 34, 0, env, 0, 56, 78, 1, 3, 0xD779C976, 128 * 128];
        words.resize(words.len() + 128 * 128, 0);
        words.extend([0, 0, 0, 13, 6]);
        // A single curved road below a flat heightfield. Its cubic midpoint is
        // (0, 96), while a straight link between the endpoints crosses (0, 0).
        words.extend([2, 0]);
        words.extend([-256f32, 0., -100., 256., 0., -100.].map(f32::to_bits));
        words.extend([2, 0]);
        words.extend([512f32, 384., 0., 512., -384., 0.].map(f32::to_bits));
        words.extend([1, 0, 0, 1, 0, 1, 0, 0, 0]);
        words.extend([2, 0, 0, 0, 0, 0, 0, 0, 0]);
        words.extend([1, 0, 0x017A430A, 0, 0, 1, u32::MAX, u32::MAX]);
        words.extend([0, 0]);
        let bytes: Vec<_> = words.into_iter().flat_map(u32::to_be_bytes).collect();
        let save = Save::parse(&bytes, Limits::default()).unwrap();
        let mut height: Vec<_> = [0u32, 256, 256, 7, 131072]
            .into_iter()
            .flat_map(u32::to_be_bytes)
            .collect();
        height.resize(131092, 0);
        for sample in height[20..].chunks_exact_mut(2) {
            sample.copy_from_slice(&32768u16.to_le_bytes());
        }
        let add_map = |name: &str, group| {
            let id = ResourceId {
                type_id: 0x03e421f0,
                group,
                instance: 0x8238c400,
            };
            write_uncompressed_overlay_to_path(
                dir.join(name),
                &[OverlayEntry::new(id, height.clone())],
            )
            .unwrap();
        };
        fs::write(dir.join("bad.package"), b"bad").unwrap();
        add_map("other.package", env + 1);
        assert!(render_city_map(&save, env, &dir).is_none());
        add_map("selected.package", env);
        let png = render_city_map(&save, env, &dir).unwrap();
        let image = image::load_from_memory(&png).unwrap();
        assert_eq!((image.width(), image.height()), (1536, 1536));
        let rgb = image.to_rgb8();
        let is_road = |x, y| {
            let [red, _, blue] = rgb.get_pixel(x, y).0;
            red > blue
        };
        assert!(is_road(768, 696));
        assert!(!is_road(768, 768));
        fs::remove_dir_all(dir).unwrap();
    }
    fn fixture() -> Vec<u8> {
        let words: Vec<u32> = vec![
            20, 12, 34, 0, 0xc04182e4, 0, 56, 78, 1, 3, 0xD779C976, 4, 0, 0, 0, 0, 0,
        ];
        words.into_iter().flat_map(u32::to_be_bytes).collect()
    }
    #[test]
    fn city_binding_latest_snapshot_zero_layer_and_read_only_output() {
        let root = std::path::PathBuf::from(std::env::var_os("TMP").unwrap_or_else(|| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tmp")
                .into_os_string()
        }))
        .join("dawn-save-preview-tests")
        .join(format!(
            "{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("misc")).unwrap();
        fs::create_dir_all(root.join("1026")).unwrap();
        let metadata = br#"{"boxes":[{"type":"CITY","id":"415","uid":"1026","isClaimed":true,"ticks":57,"resources":{}},{"type":"CITY","id":"416","uid":"1027","isClaimed":false}]}"#;
        fs::write(root.join("misc/MetaData"), metadata).unwrap();
        fs::write(root.join("1026/state_file_55_100.egb"), b"old broken state").unwrap();
        let bytes = fixture();
        let path = root.join("1026/state_file_56_200.egb");
        fs::write(&path, &bytes).unwrap();
        let preview = read_city_preview(&root, 1026).unwrap();
        assert_eq!(preview.metadata.box_id, 415);
        assert_eq!(
            read_city_launch_environment(&root, 1026, 415).unwrap(),
            Some(0xc04182e4)
        );
        assert!(read_city_launch_environment(&root, 1026, 416).is_err());
        assert_eq!(
            read_city_launch_environment(&root, 1027, 416).unwrap(),
            None
        );
        assert_eq!(preview.snapshot_ticks, Some(56));
        assert_eq!(preview.saved_ms, Some(200));
        assert_eq!(preview.matches_metadata, Some(false));
        assert_eq!(preview.resources.len(), 1);
        assert_eq!(preview.resources[0].kind, "coal");
        let image = image::load_from_memory(&preview.resources[0].png).unwrap();
        assert_eq!((image.width(), image.height()), (512, 512));
        assert!(read_city_preview(&root, 1027).is_err());
        assert!(read_city_preview(&root, 999).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(fs::read(root.join("misc/MetaData")).unwrap(), metadata);
        fs::write(root.join("1026/state_file_57_300.egb"), &bytes).unwrap();
        assert!(
            read_city_preview(&root, 1026)
                .err()
                .unwrap()
                .contains("tick")
        );
    }
}
