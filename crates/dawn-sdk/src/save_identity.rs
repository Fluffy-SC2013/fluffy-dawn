use crate::save_context::*;
use std::path::Path;
const CITY_OPTIONS: openscp_sdk::launch::Options = openscp_sdk::launch::Options {
    no_updates: true,
    user_id: None,
};

pub fn selected_city_plan(
    context: &Context,
    city: &City,
    executable: &Path,
) -> std::result::Result<openscp_sdk::launch::LaunchPlan, String> {
    // Preserve the SDK's save identity and city checks before selecting a map runtime.
    let verified = context
        .launch_city(city, Default::default())
        .map_err(|e| format!("{}: {e}", e.code()))?;
    openscp_sdk::launch::LaunchPlan::selected(executable, verified.target(), CITY_OPTIONS)
        .map_err(|e| format!("{}: {e}", e.code()))
}

pub fn resolve_save_context(
    exe: &Path,
    data: &Path,
    games: &Path,
    binding: Option<&str>,
) -> std::result::Result<Context, String> {
    let instance = Instance::new(exe, data, games, CITY_OPTIONS)
        .map_err(|e| format!("存档分组解析失败（{}）：{e}", e.code()))?;
    let result = match binding {
        Some("1911") => instance
            .resolve_local_edition(LocalEdition::Razor1911, ScanLimits::default())
            .map(|r| r.resolution),
        Some("other") => instance
            .resolve_local_edition(LocalEdition::Other, ScanLimits::default())
            .map(|r| r.resolution),
        Some(group) => GroupId::parse(group).and_then(|group| {
            instance.resolve(&[instance.evidence(group, EvidenceSource::ExplicitInstanceBinding)])
        }),
        None => instance.resolve(&[]),
    }
    .map_err(|e| format!("存档分组解析失败（{}）：{e}", e.code()))?;
    match result {
        Resolution::Resolved(context) => Ok(context),
        Resolution::Unknown { .. } => {
            Err("存档分组未选定，请在「游戏设置」里选择要显示的存档。".into())
        }
        Resolution::Ambiguous { .. } => {
            Err("存档分组有多个，请在「游戏设置」里选一组查看。".into())
        }
        Resolution::Conflict { reason, .. } => Err(format!(
            "存档分组不匹配：{reason}，请在「游戏设置」里重新选择存档分组。"
        )),
    }
}

/// Display populated identities even when the edition is unknown; labels come from SDK-parsed
/// regional creator metadata, never from the hexadecimal folder spelling.
pub fn known_save_identities(
    exe: &Path,
    data: &Path,
    games: &Path,
) -> Vec<(String, String, String)> {
    let Ok(instance) = Instance::new(exe, data, games, openscp_sdk::launch::Options::default())
    else {
        return vec![];
    };
    let Ok(report) = instance.resolve_local_edition(LocalEdition::Other, ScanLimits::default())
    else {
        return vec![];
    };
    report
        .groups
        .into_iter()
        .filter_map(|group| {
            let policy = match group.edition {
                Some(LocalEdition::Razor1911) => "1911",
                Some(LocalEdition::Other) => "other",
                None => "",
            };
            let group_id = group.candidate.group.as_str().to_owned();
            let Resolution::Resolved(context) = instance
                .resolve(&[instance.evidence(
                    group.candidate.group,
                    EvidenceSource::ExplicitInstanceBinding,
                )])
                .ok()?
            else {
                return None;
            };
            let catalog = context.scan(ScanLimits::default()).ok()?;
            let mut names: std::collections::BTreeSet<_> = catalog
                .regions
                .iter()
                .flat_map(|r| {
                    [
                        r.summary
                            .original
                            .pointer("/creator/screenName")
                            .and_then(|v| v.as_str()),
                        r.summary
                            .original
                            .get("creatorName")
                            .and_then(|v| v.as_str()),
                    ]
                })
                .flatten()
                .filter(|n| !n.trim().is_empty())
                .map(str::to_owned)
                .collect();
            if names.is_empty() {
                names.extend(
                    catalog
                        .regions
                        .iter()
                        .filter_map(|region| region.summary.original.get("name")?.as_str())
                        .filter(|name| !name.trim().is_empty())
                        .map(str::to_owned),
                );
            }
            if names.is_empty() {
                return None;
            }
            Some((
                group_id,
                names.into_iter().collect::<Vec<_>>().join(" / "),
                policy.to_string(),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_games_roots_are_scoped_and_unverified_city_launch_is_rejected() {
        let root = std::env::temp_dir().join(format!(
            "dawn-save-identity-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("game/SimCityData")).unwrap();
        let exe = root.join("game/SimCity.exe");
        std::fs::write(&exe, b"fixture").unwrap();
        let games = root.join("Games");
        for (group, creator) in [
            ("0000000000000001", "Razor1911"),
            ("1111111111111111", "RetailUser"),
        ] {
            let region = games.join(group).join("1");
            std::fs::create_dir_all(region.join("misc")).unwrap();
            std::fs::write(
                region.join("misc/MetaData"),
                serde_json::to_vec(&serde_json::json!({
                    "id":1,"boxId":100,"name":creator,"creator":{"screenName":creator},
                    "boxes":[{"type":"CITY","id":17,"uid":1036,"ticks":56}]
                }))
                .unwrap(),
            )
            .unwrap();
        }
        std::fs::create_dir_all(games.join("2222222222222222")).unwrap();
        let data = root.join("game/SimCityData");
        let identities = known_save_identities(&exe, &data, &games);
        assert_eq!(identities.len(), 2);
        assert!(identities.iter().any(|(_, name, _)| name == "Razor1911"));
        assert!(identities.iter().any(|(_, name, _)| name == "RetailUser"));
        assert!(resolve_save_context(&exe, &data, &games, None).is_err());
        let a = resolve_save_context(&exe, &data, &games, Some("1911")).unwrap();
        let b = resolve_save_context(&exe, &data, &games, Some("other")).unwrap();
        assert_ne!(a.group(), b.group());
        let ac = a.scan(Default::default()).unwrap();
        let bc = b.scan(Default::default()).unwrap();
        assert_eq!(ac.regions.len(), 1);
        assert_eq!(bc.regions.len(), 1);
        let city = &ac.regions[0].cities[0];
        assert!(
            b.preview_city(city, Default::default(), Default::default())
                .is_err()
        );
        assert!(a.launch_city(city, Default::default()).is_err());
        assert!(resolve_save_context(&exe, &data, &games, Some("3333333333333333")).is_err());
        // A populated save without a recognized creator still needs a visible choice.
        let misc = games.join("2222222222222222/1/misc");
        std::fs::create_dir_all(&misc).unwrap();
        std::fs::write(
            misc.join("MetaData"),
            serde_json::to_vec(&serde_json::json!({
                "id": 1, "boxId": 200, "name": "Community Region",
                "boxes":[{"type":"CITY","id":4,"uid":456,"ticks":23}]
            }))
            .unwrap(),
        )
        .unwrap();
        let identities = known_save_identities(&exe, &data, &games);
        assert!(
            identities
                .iter()
                .any(|(group, name, _)| group == "2222222222222222" && name == "Community Region")
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
mod local_diagnostic {
    use super::*;
    #[test]
    fn inspect_local_classification_read_only() {
        let Some(exe) = std::env::var_os("DAWN_INSPECT_SAVE_EXE") else {
            return;
        };
        let data = std::env::var_os("DAWN_INSPECT_SAVE_DATA").unwrap();
        let games = std::env::var_os("DAWN_INSPECT_SAVE_GAMES").unwrap();
        let instance = Instance::new(
            Path::new(&exe),
            Path::new(&data),
            Path::new(&games),
            openscp_sdk::launch::Options::default(),
        )
        .unwrap();
        let report = instance
            .resolve_local_edition(LocalEdition::Other, ScanLimits::default())
            .unwrap();
        for group in report.groups {
            println!(
                "{} {:?} issues={}",
                group.candidate.group.as_str(),
                group.edition,
                group.issues.len()
            );
        }
    }
}
