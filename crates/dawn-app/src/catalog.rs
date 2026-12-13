//! Metadata-backed content catalog. Filenames never determine categories.
use dawn_domain::ScanSnapshot;
use dawn_scp::{InstalledMod, ModOrigin};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    All,
    Maps,
    Assets,
    Mods,
    Original,
    Other,
}
impl Category {
    pub const ALL: [Self; 6] = [
        Self::All,
        Self::Maps,
        Self::Assets,
        Self::Mods,
        Self::Original,
        Self::Other,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "全部",
            Self::Maps => "地图",
            Self::Assets => "资产",
            Self::Mods => "模组",
            Self::Original => "原版",
            Self::Other => "其他",
        }
    }
}
#[derive(Clone, Debug)]
pub struct ContentItem {
    pub presentation: dawn_sdk::Presentation,
    pub media_root: Option<std::path::PathBuf>,
    pub archive_hash: Option<String>,
    pub id: String,
    pub name: String,
    pub paths: Vec<String>,
    pub size: u64,
    pub modified_ms: Option<i64>,
    pub categories: Vec<Category>,
    pub kinds: Vec<String>,
    pub managed: bool,
    pub native: bool,
    pub version: Option<String>,
}
impl ContentItem {
    pub fn matches(&self, category: Category) -> bool {
        category == Category::All || self.categories.contains(&category)
    }
}
fn key(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}
pub fn categories(kinds: &[String], native: bool) -> Vec<Category> {
    let mut result = Vec::new();
    for kind in kinds {
        let category = match kind.to_lowercase().as_str() {
            "map" | "maps" | "terrain" | "region" => Category::Maps,
            "asset" | "assets" | "building" | "prop" | "texture" | "road" | "lot" | "vehicle"
            | "tree" => Category::Assets,
            "runtime" | "mod" | "code" | "script" | "gameplay" | "ui" | "tweak" => Category::Mods,
            _ => continue,
        };
        if !result.contains(&category) {
            result.push(category);
        }
    }
    if result.is_empty() {
        result.push(if native {
            Category::Original
        } else {
            Category::Other
        });
    }
    result
}
pub fn build(scan: &ScanSnapshot, installed: &[InstalledMod], locale: &str) -> Vec<ContentItem> {
    let mut items = Vec::new();
    let mut recorded = BTreeSet::new();
    let root = scan.game.as_ref().map(|g| std::path::Path::new(&g.root));
    for module in installed {
        let paths: Vec<String> = module
            .files
            .iter()
            .map(|file| {
                root.map(|r| r.join(&file.install_path).to_string_lossy().into_owned())
                    .unwrap_or_else(|| file.install_path.clone())
            })
            .collect();
        for path in &paths {
            recorded.insert(key(path));
        }
        let modified_ms = scan
            .packages
            .iter()
            .filter(|p| paths.iter().any(|path| key(path) == key(&p.path)))
            .filter_map(|p| p.modified_ms)
            .max();
        let native = module.origin == ModOrigin::NativePackage;
        items.push(ContentItem {
            presentation: Default::default(),
            media_root: None,
            archive_hash: None,
            id: module.id.clone(),
            name: module
                .name
                .get(locale)
                .or_else(|| module.name.get("en-US"))
                .or_else(|| module.name.values().next())
                .cloned()
                .unwrap_or_else(|| module.id.clone()),
            paths,
            size: module.files.iter().map(|f| f.size).sum(),
            modified_ms,
            categories: categories(&module.content_kinds, native),
            kinds: module.content_kinds.clone(),
            managed: true,
            native,
            version: Some(module.version.clone()),
        });
    }
    for package in &scan.packages {
        if recorded.contains(&key(&package.path)) {
            continue;
        }
        items.push(ContentItem {
            presentation: Default::default(),
            media_root: None,
            archive_hash: None,
            id: package.path.clone(),
            name: package.name.clone(),
            paths: vec![package.path.clone()],
            size: package.size,
            modified_ms: package.modified_ms,
            categories: vec![Category::Original],
            kinds: Vec::new(),
            managed: false,
            native: true,
            version: None,
        });
    }
    items.sort_by_key(|i| i.name.to_lowercase());
    items
}
pub fn with_library(
    scan: &ScanSnapshot,
    installed: &[InstalledMod],
    library: &[dawn_sdk::ImportedMod],
    locale: &str,
) -> Vec<ContentItem> {
    let mut items = build(scan, installed, locale);
    let mut latest = std::collections::BTreeMap::<&str, &dawn_sdk::ImportedMod>::new();
    for package in library {
        let current = latest.entry(&package.id).or_insert(package);
        if dawn_sdk::compare_mod_versions(&package.version, &current.version).is_ge() {
            *current = package;
        }
    }
    for package in latest.values() {
        if let Some(item) = items.iter_mut().find(|i| i.id == package.id && !i.native) {
            // An older cached archive must never replace the installed revision.
            if dawn_sdk::compare_mod_versions(
                &package.version,
                item.version.as_deref().unwrap_or(""),
            )
            .is_lt()
            {
                continue;
            }
            item.presentation = package.presentation.clone();
            item.archive_hash = Some(package.archive_hash.clone());
            // Keep deployed paths and installation status; the archive is an update candidate.
            item.name = dawn_sdk::localized(&package.name, locale).to_string();
            item.version = Some(package.version.clone());
        } else {
            items.push(ContentItem {
                id: package.id.clone(),
                name: dawn_sdk::localized(&package.name, locale).to_string(),
                paths: vec![],
                size: package.files.iter().map(|f| f.size).sum(),
                modified_ms: None,
                categories: categories(&package.kinds, false),
                kinds: package.kinds.clone(),
                managed: scan.game.as_ref().is_some_and(|game| {
                    dawn_sdk::sdk_archive_installed(
                        std::path::Path::new(&game.data_dir),
                        &package.id,
                        &package.archive_hash,
                    )
                }),
                native: false,
                version: Some(package.version.clone()),
                presentation: package.presentation.clone(),
                media_root: None,
                archive_hash: Some(package.archive_hash.clone()),
            });
        }
    }
    items.sort_by_key(|i| i.name.to_lowercase());
    items
}
pub fn page_range(
    total: usize,
    requested: usize,
    size: usize,
) -> (usize, usize, std::ops::Range<usize>) {
    let size = size.max(1);
    let pages = total.div_ceil(size).max(1);
    let page = requested.min(pages - 1);
    (page, pages, page * size..((page + 1) * size).min(total))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_native_stays_original() {
        assert_eq!(
            categories(&["mixed".into()], true),
            vec![Category::Original]
        );
        assert_eq!(categories(&[], false), vec![Category::Other]);
        assert_eq!(
            categories(&["map".into(), "building".into()], true),
            vec![Category::Maps, Category::Assets]
        );
    }
    #[test]
    fn pagination_clamps_and_handles_empty() {
        assert_eq!(page_range(27, 2, 10), (2, 3, 20..27));
        assert_eq!(page_range(3, 5, 10), (0, 1, 0..3));
        assert_eq!(page_range(0, 0, 10), (0, 1, 0..0));
    }
    #[test]
    fn metadata_wins_and_multifile_records_are_not_duplicated() {
        let mut scan = ScanSnapshot {
            game: Some(dawn_domain::GameInstallation {
                root: "C:/Game".into(),
                data_dir: "C:/Game/SimCityData".into(),
                exe: None,
                source: "test".into(),
                products: vec![],
                package_count: 0,
            }),
            ..ScanSnapshot::default()
        };
        scan.packages.push(dawn_domain::UnmanagedPackage {
            name: "map_guess.package".into(),
            path: "c:/game/simcitydata/MAP_GUESS.package".into(),
            size: 10,
            modified_ms: Some(5),
        });
        let module = InstalledMod {
            runtime_files: vec![],
            id: "typed-asset".into(),
            version: "1".into(),
            origin: ModOrigin::NativePackage,
            name: [("en-US".into(), "Building".into())].into_iter().collect(),
            content_kinds: vec!["building".into()],
            dependencies: Default::default(),
            playsets: vec![],
            files: vec![dawn_scp::ScpFile {
                restore_sha256: None,
                release_path: "map_guess.package".into(),
                install_name: "map_guess.package".into(),
                install_path: "SimCityData/map_guess.package".into(),
                sha256: "x".into(),
                size: 10,
                kind: "native-package".into(),
                role: "main".into(),
            }],
        };
        let result = build(&scan, &[module], "zh-CN");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].categories, vec![Category::Assets]);
        assert_eq!(result[0].name, "Building");
        assert_eq!(result[0].modified_ms, Some(5));
    }

    #[test]
    fn filename_is_not_type_evidence() {
        let mut scan = ScanSnapshot::default();
        scan.packages.push(dawn_domain::UnmanagedPackage {
            name: "map_asset.package".into(),
            path: "x/map_asset.package".into(),
            size: 1,
            modified_ms: None,
        });
        assert_eq!(
            build(&scan, &[], "zh-CN")[0].categories,
            vec![Category::Original]
        );
    }
}

pub fn package_matches(module: &InstalledMod, package: &dawn_sdk::ImportedMod) -> bool {
    module.origin == ModOrigin::Scmod
        && module.id == package.id
        && module.version == package.version
        && module
            .files
            .iter()
            .map(|f| (f.sha256.as_str(), f.size, f.role.as_str()))
            .collect::<BTreeSet<_>>()
            == package
                .files
                .iter()
                .map(|f| (f.digest.as_str(), f.size, f.role.as_str()))
                .collect::<BTreeSet<_>>()
}
pub fn with_presentations(
    scan: &ScanSnapshot,
    installed: &[InstalledMod],
    library: &[dawn_sdk::ImportedMod],
    presentations: &[dawn_sdk::InstalledPresentation],
    locale: &str,
) -> Vec<ContentItem> {
    let mut items = with_library(scan, installed, library, locale);
    for stored in presentations {
        if let Some(module) = installed
            .iter()
            .find(|m| package_matches(m, &stored.package))
        {
            if let Some(item) = items.iter_mut().find(|i| {
                i.managed
                    && i.id == module.id
                    && presentation_quality(&stored.package.presentation)
                        > presentation_quality(&i.presentation)
            }) {
                item.presentation = stored.package.presentation.clone();
                item.media_root = Some(stored.media_root.clone());
            }
        }
    }
    items
}

fn presentation_quality(p: &dawn_sdk::Presentation) -> usize {
    p.authors.len() * 4
        + p.description.values().filter(|s| !s.is_empty()).count() * 4
        + usize::from(p.avatar.is_some()) * 8
        + p.gallery.len() * 2
        + usize::from(p.license.is_some())
}

#[cfg(test)]
mod revision_tests {
    use super::*;
    fn package(version: &str, hash: &str) -> dawn_sdk::ImportedMod {
        serde_json::from_value(serde_json::json!({
            "id":"org.test.filter", "version":version, "name":{"en-US":"Filter"},
            "kinds":["picture-filter"],"archive_hash":hash,"files":[],
            "presentation":{"description":{},"authors":[],"gallery":[]},"requires":[],"optional":[],"conflicts":[],
            "platforms":["windows-x86"],"build_ids":[],"products":[],"has_save_payloads":false
        }))
        .unwrap()
    }
    #[test]
    fn one_row_per_identity_uses_latest_version_not_archive_order() {
        let scan = ScanSnapshot::default();
        let packages = vec![package("1.10.0", "new"), package("1.2.0", "old")];
        let rows = with_library(&scan, &[], &packages, "en-US");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "org.test.filter");
        assert_eq!(rows[0].archive_hash.as_deref(), Some("new"));
        let installed = InstalledMod {
            runtime_files: vec![],
            id: "org.test.filter".into(),
            version: "1.2.0".into(),
            origin: ModOrigin::Scmod,
            name: Default::default(),
            content_kinds: vec![],
            dependencies: Default::default(),
            playsets: vec![],
            files: vec![],
        };
        let rows = with_library(&scan, &[installed], &packages, "en-US");
        assert_eq!(rows.len(), 1);
        assert!(rows[0].managed);
        assert_eq!(rows[0].version.as_deref(), Some("1.10.0"));
        assert_eq!(rows[0].archive_hash.as_deref(), Some("new"));
    }
    #[test]
    fn equal_version_selects_most_recent_import_and_never_duplicates() {
        let packages = vec![package("1.0.0", "first"), package("1.0.0", "last")];
        let rows = with_library(&ScanSnapshot::default(), &[], &packages, "en-US");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].archive_hash.as_deref(), Some("last"));
    }
}
