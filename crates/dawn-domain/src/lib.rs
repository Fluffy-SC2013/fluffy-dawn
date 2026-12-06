//! Host-independent domain types shared by the launcher core and UI.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameInstallation {
    pub root: String,
    pub data_dir: String,
    pub exe: Option<String>,
    pub source: String,
    pub products: Vec<String>,
    pub package_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UnmanagedPackage {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub modified_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Health {
    Healthy,
    Incomplete,
    Unreadable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveCity {
    pub name: Option<String>,
    pub box_id: Option<u64>,
    pub population: Option<i64>,
    pub simoleons: Option<i64>,
    pub mayor_rating: Option<i64>,
    pub abandoned: Option<bool>,
    pub ticks: Option<u64>,
    pub last_played_ms: Option<i64>,
    pub slot: String,
    pub uid: Option<u32>,
    pub claimed: Option<bool>,
    pub template: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveRegion {
    pub name: Option<String>,
    pub region_guid: String,
    pub box_id: String,
    pub path: String,
    pub template: Option<String>,
    pub cities: Vec<SaveCity>,
    pub updated_ms: Option<i64>,
    pub bytes: u64,
    pub file_count: usize,
    pub health: Health,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScanSnapshot {
    pub game: Option<GameInstallation>,
    pub packages: Vec<UnmanagedPackage>,
    pub saves: Vec<SaveRegion>,
    pub errors: Vec<String>,
    pub openscp_records: usize,
    pub save_root: String,
    pub scanned_at_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticLevel {
    Ok,
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug)]
pub struct DiagnosticItem {
    pub level: DiagnosticLevel,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct PlaysetSummary {
    pub is_builtin: bool,
    pub name: String,
    pub active: bool,
    pub member_count: usize,
    pub issue_count: usize,
}

impl Default for PlaysetSummary {
    fn default() -> Self {
        Self {
            is_builtin: true,
            name: "原版体验".into(),
            active: true,
            member_count: 0,
            issue_count: 0,
        }
    }
}
