use serde::Deserialize;
use std::{fs::File, io::Read, path::Path};

#[derive(Clone, Debug, Deserialize)]
pub struct SaveMetadata {
    pub name: Option<String>,
    pub template_name: Option<String>,
    pub region_box_id: Option<u64>,
    pub last_played_unix_ms: Option<u64>,
    pub cities: Vec<CityMetadata>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct CityMetadata {
    pub box_id: u64,
    pub slot_uid: u64,
    pub name: Option<String>,
    pub template_name: Option<String>,
    pub claimed: Option<bool>,
    pub abandoned: Option<bool>,
    pub population: Option<i64>,
    pub simoleons: Option<i64>,
    pub mayor_rating: Option<i64>,
    pub ticks: Option<u64>,
    pub last_played_unix_ms: Option<u64>,
}
/// Parse the companion document through the SDK, without inspecting or editing saves.
pub fn read_save_metadata(path: &Path) -> Result<SaveMetadata, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| e.to_string())?
        .take((2 << 20) + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let summary = openscp_sdk::save::metadata::RegionSummary::parse(&bytes, 2 << 20, 1024)
        .map_err(|e| format!("{}: {e}", e.code()))?;
    serde_json::from_value(serde_json::to_value(summary).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}
/// Constructing a launch plan never starts a process. Box IDs are not slot UIDs.
pub fn launch_arguments(executable: &Path, box_id: Option<u64>) -> Result<Vec<String>, String> {
    Ok(plan(executable, box_id)?
        .args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect())
}
fn plan(executable: &Path, box_id: Option<u64>) -> Result<openscp_sdk::launch::LaunchPlan, String> {
    use openscp_sdk::launch::{BoxId, LaunchPlan, Options, Target};
    let target = match box_id {
        Some(id) => Target::LoadBox(BoxId::try_from(id).map_err(|e| e.to_string())?),
        None => Target::MainMenu,
    };
    LaunchPlan::direct(executable, target, Options::default()).map_err(|e| e.to_string())
}
pub fn launch_game(executable: &Path, box_id: Option<u64>) -> Result<u32, String> {
    let mut command = plan(executable, box_id)?.command();
    if !executable.is_file() {
        return Err("SimCity.exe is missing".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW; no console helper.
    }
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let pid = child.id();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(pid)
}
