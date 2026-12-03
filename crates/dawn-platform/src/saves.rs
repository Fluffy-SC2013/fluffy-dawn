use dawn_domain::{Health, SaveCity, SaveRegion};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

pub fn scan(root: &Path) -> (Vec<SaveRegion>, Vec<String>) {
    let mut regions = Vec::new();
    let mut errors = Vec::new();

    if !root.is_dir() {
        errors.push(format!("存档目录不存在：{}", root.display()));
        return (regions, errors);
    }

    let Ok(entries) = fs::read_dir(root) else {
        errors.push(format!("无法读取存档目录：{}", root.display()));
        return (regions, errors);
    };

    for guid_entry in entries.flatten() {
        if !guid_entry
            .file_type()
            .map(|kind| kind.is_dir())
            .unwrap_or(false)
        {
            continue;
        }
        let guid_path = guid_entry.path();
        let guid = guid_entry.file_name().to_string_lossy().into_owned();

        if guid_path.join("misc").join("MetaData").is_file() {
            match scan_region(&guid_path, &guid, "default") {
                Ok(region) => regions.push(region),
                Err(error) => errors.push(error),
            }
            continue;
        }

        let Ok(box_entries) = fs::read_dir(&guid_path) else {
            continue;
        };
        for box_entry in box_entries.flatten() {
            if !box_entry
                .file_type()
                .map(|kind| kind.is_dir())
                .unwrap_or(false)
            {
                continue;
            }
            let box_path = box_entry.path();
            if !looks_like_box(&box_path) {
                continue;
            }
            let box_id = box_entry.file_name().to_string_lossy().into_owned();
            match scan_region(&box_path, &guid, &box_id) {
                Ok(region) => regions.push(region),
                Err(error) => errors.push(error),
            }
        }
    }

    regions.sort_by(|a, b| {
        b.updated_ms
            .unwrap_or(0)
            .cmp(&a.updated_ms.unwrap_or(0))
            .then_with(|| a.region_guid.cmp(&b.region_guid))
    });
    (regions, errors)
}

fn looks_like_box(path: &Path) -> bool {
    path.join("misc").join("MetaData").is_file() || path.join("misc").is_dir()
}

fn scan_region(path: &Path, region_guid: &str, box_id: &str) -> Result<SaveRegion, String> {
    let metadata_path = path.join("misc").join("MetaData");
    let metadata_text = fs::read_to_string(&metadata_path);
    let metadata = metadata_text
        .as_ref()
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(text).ok());

    let boxes = metadata
        .as_ref()
        .and_then(|value| value.get("boxes"))
        .and_then(Value::as_array);

    let mut slots = Vec::new();
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.chars().all(|ch| ch.is_ascii_digit()) {
                slots.push(name);
            }
        }
    }
    slots.sort();

    let template = boxes
        .and_then(|items| items.first())
        .and_then(|item| item.get("regionTemplateName"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            metadata
                .as_ref()
                .and_then(|value| value.get("regionTemplateName"))
                .and_then(Value::as_str)
                .map(str::to_string)
        });

    let mut cities = Vec::new();
    if let Some(boxes) = boxes {
        for item in boxes {
            let uid = item
                .get("uid")
                .and_then(Value::as_u64)
                .map(|value| value as u32);
            let claimed = item.get("isClaimed").and_then(Value::as_bool);
            let city_template = item
                .get("regionTemplateName")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| template.clone());
            cities.push(SaveCity {
                slot: uid
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "?".into()),
                uid,
                claimed,
                template: city_template,
            });
        }
    }
    for slot in slots {
        if cities.iter().any(|city| city.slot == slot) {
            continue;
        }
        cities.push(SaveCity {
            slot: slot.clone(),
            uid: slot.parse::<u32>().ok(),
            claimed: None,
            template: template.clone(),
        });
    }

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

    let (health, detail) = if metadata_text.is_err() {
        (Health::Incomplete, Some("缺少 misc/MetaData".to_string()))
    } else if metadata.is_none() {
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
        region_guid: region_guid.to_string(),
        box_id: box_id.to_string(),
        path: path.to_string_lossy().into_owned(),
        template,
        cities,
        updated_ms: latest_state_ms.or(metadata_modified_ms),
        bytes,
        file_count,
        health,
        detail,
    })
}
