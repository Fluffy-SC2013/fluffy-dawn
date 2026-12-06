use dawn_domain::{Health, SaveCity, SaveRegion};

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

pub fn scan_context(context: &dawn_sdk::save_context::Context) -> (Vec<SaveRegion>, Vec<String>) {
    let catalog = match context.scan(Default::default()) {
        Ok(catalog) => catalog,
        Err(e) => return (vec![], vec![format!("{}: {e}", e.code())]),
    };
    let mut errors: Vec<_> = catalog
        .issues
        .into_iter()
        .map(|i| format!("{}: {}", i.code, i.detail))
        .collect();
    let mut regions = Vec::new();
    for region in catalog.regions {
        let path = region.directory();
        match scan_region(
            path,
            context.group().as_str(),
            &path.file_name().unwrap_or_default().to_string_lossy(),
        ) {
            Ok(region) => regions.push(region),
            Err(e) => errors.push(e),
        }
    }
    regions.sort_by_key(|r| std::cmp::Reverse(r.updated_ms));
    (regions, errors)
}

fn scan_region(path: &Path, region_guid: &str, box_id: &str) -> Result<SaveRegion, String> {
    let metadata_path = path.join("misc").join("MetaData");
    let metadata = dawn_sdk::read_save_metadata(&metadata_path);
    let summary = metadata.as_ref().ok();
    let template = summary.and_then(|s| s.template_name.clone());
    let cities = summary
        .map(|s| {
            s.cities
                .iter()
                .map(|city| SaveCity {
                    name: city.name.clone(),
                    box_id: Some(city.box_id),
                    slot: city.slot_uid.to_string(),
                    uid: u32::try_from(city.slot_uid).ok(),
                    claimed: city.claimed,
                    template: city.template_name.clone(),
                    population: city.population,
                    simoleons: city.displayed_simoleons.or(city.simoleons),
                    mayor_rating: city.mayor_rating,
                    abandoned: city.abandoned,
                    ticks: city.ticks,
                    last_played_ms: city.last_played_unix_ms.and_then(|v| i64::try_from(v).ok()),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let mut latest_state_ms: Option<i64> = None;
    let mut bytes = 0u64;
    let mut file_count = 0usize;
    for entry in WalkDir::new(path).follow_links(false) {
        let Ok(entry) = entry else {
            continue;
        };
        if !entry.file_type().is_file() {
            continue;
        }
        file_count += 1;
        if file_count <= 20_000 {
            bytes += entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        }
        let name = entry.file_name().to_string_lossy();
        if name.starts_with("state_file_") && name.ends_with(".egb") {
            let stem = &name[..name.len() - 4];
            if let Some(timestamp) = stem
                .rsplit('_')
                .next()
                .and_then(|part| part.parse::<i64>().ok())
            {
                latest_state_ms =
                    Some(latest_state_ms.map_or(timestamp, |value| value.max(timestamp)));
            }
        }
    }

    let metadata_modified_ms = fs::metadata(&metadata_path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as i64);

    let (health, detail) = if !metadata_path.is_file() {
        (Health::Incomplete, Some("缺少 misc/MetaData".to_string()))
    } else if metadata.is_err() {
        (
            Health::Unreadable,
            Some("misc/MetaData 解析失败".to_string()),
        )
    } else if cities.is_empty() {
        (Health::Incomplete, Some("未发现城市槽位".to_string()))
    } else if latest_state_ms.is_none() {
        (
            Health::Incomplete,
            Some("未发现 state_file_*.egb".to_string()),
        )
    } else {
        (Health::Healthy, None)
    };

    Ok(SaveRegion {
        name: summary.and_then(|s| s.name.clone()),
        region_guid: region_guid.to_string(),
        box_id: summary
            .and_then(|s| s.region_box_id)
            .map(|v| v.to_string())
            .unwrap_or_else(|| box_id.to_string()),
        path: path.to_string_lossy().into_owned(),
        template,
        cities,
        updated_ms: summary
            .and_then(|s| s.last_played_unix_ms)
            .and_then(|v| i64::try_from(v).ok())
            .or(latest_state_ms)
            .or(metadata_modified_ms),
        bytes,
        file_count,
        health,
        detail,
    })
}
