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
    pub displayed_simoleons: Option<i64>,
    pub residential_agents: Option<i64>,
    pub created_unix_ms: Option<u64>,
    pub updated_unix_ms: Option<u64>,
    pub creator_id: Option<u64>,
    pub position: Option<[f64; 3]>,
    #[serde(default)]
    pub resources: std::collections::BTreeMap<String, serde_json::Value>,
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
pub fn launch_game(executable: &Path, box_id: Option<u64>) -> Result<(), String> {
    let mut command = launch_command(executable, box_id)?;
    if !executable.is_file() {
        return Err("SimCity.exe is missing".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW; no console helper.
    }
    spawn_direct(command)
}

/// Direct launches run on a worker. Watch briefly for a loader error before
/// handing long-running games to the background reaper. EA handoffs use elevate.
pub fn spawn_direct(mut command: std::process::Command) -> Result<(), String> {
    let mut child = command.spawn().map_err(launch_io_error)?;
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        if let Ok(Some(status)) = child.try_wait() {
            if !status.success() {
                return Err(format!(
                    "游戏刚打开就异常退出。请用原来的快捷方式试一次，若仍打不开，请修复游戏。\n{status}"
                ));
            }
            // A successful short-lived process may have handed off to another PID.
            return Ok(());
        }
    }
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

// The installer verifies map-runtime executables before passing them here.
// Use the SDK for target validation and arguments, while retaining the actual
// runtime path and working directory (map runtimes have a different filename).
fn launch_command(executable: &Path, box_id: Option<u64>) -> Result<std::process::Command, String> {
    if !executable.is_absolute() {
        return Err("Expected an absolute game executable path".into());
    }
    let directory = executable.parent().ok_or("Missing executable directory")?;
    let arguments = launch_arguments(&directory.join("SimCity.exe"), box_id)?;
    let mut command = std::process::Command::new(executable);
    command.current_dir(directory).args(arguments);
    Ok(command)
}

#[cfg(test)]
mod launch_tests {
    use super::*;
    #[test]
    #[cfg(windows)]
    fn direct_launch_reports_immediate_failure() {
        use std::os::windows::process::CommandExt;
        let mut command = std::process::Command::new("cmd.exe");
        command
            .creation_flags(0x08000000)
            .args(["/d", "/c", "exit 7"]);
        assert!(spawn_direct(command).unwrap_err().contains("异常退出"));
    }
    #[test]
    fn map_runtime_keeps_its_path_directory_and_box_arguments() {
        let root = std::env::current_dir().unwrap().join("game with spaces");
        let exe = root.join("SimCity-HalfCoast-8192-Frontage.exe");
        let command = launch_command(&exe, Some(42)).unwrap();
        assert_eq!(command.get_program(), exe.as_os_str());
        assert_eq!(command.get_current_dir(), Some(root.as_path()));
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            vec!["-loadBox", "42"]
        );
        assert!(launch_command(&exe, Some(0)).is_err());
        assert!(launch_command(Path::new("SimCity.exe"), None).is_err());
        assert_eq!(
            launch_command(&root.join("SimCity.exe"), None)
                .unwrap()
                .get_args()
                .count(),
            0
        );
    }
}

/// Home never consults the map-runtime receipt. City routing uses that city's
/// snapshot environment, not the mere presence of an installed map package.
pub fn select_launch_executable(
    data: &Path,
    stock: &Path,
    city_environment: Option<u32>,
    map_environments: &[u32],
) -> Result<std::path::PathBuf, String> {
    let stock = stock
        .canonicalize()
        .map_err(|_| "未找到游戏主程序，请检查游戏安装文件夹。".to_string())?;
    if !stock.is_file()
        || !stock
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("SimCity.exe"))
    {
        return Err("未找到游戏主程序，请检查游戏安装文件夹。".into());
    }
    let Some(environment) = city_environment else {
        return Ok(stock);
    };
    let receipt = data
        .parent()
        .ok_or("Missing game root")?
        .join(".openscp-map-runtime.json");
    let mut required = map_environments.contains(&environment);
    if receipt.is_file() && std::fs::metadata(&receipt).is_ok_and(|m| m.len() <= 65536) {
        if let Ok(bytes) = std::fs::read(&receipt) {
            if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                if value["format"] == "openscp.map-runtime/1" {
                    required |= value["environments"].as_array().is_some_and(|envs| {
                        envs.iter().any(|v| v.as_u64() == Some(environment as u64))
                    });
                }
            }
        }
    }
    if !required {
        return Ok(stock);
    }
    openscp_sdk::distribution::install::effective_executable(data, None).map_err(|_| {
        "这座城市需要的地图程序缺失或无法通过检查。请重新安装这张地图的 SCMOD 文件。".to_owned()
    })
}

// ERROR_ELEVATION_REQUIRED means Windows refused to create the process.
// A game that starts and then exits must never be retried with more privileges.
pub const ELEVATION_REQUIRED: &str = "dawn.launch.windows_elevation_required";

pub fn launch_io_error(error: std::io::Error) -> String {
    if cfg!(windows) && error.raw_os_error() == Some(740) {
        ELEVATION_REQUIRED.into()
    } else {
        error.to_string()
    }
}

#[cfg(all(test, windows))]
#[test]
fn elevation_requires_a_windows_launch_request() {
    use std::io::Error;
    assert_eq!(
        launch_io_error(Error::from_raw_os_error(740)),
        ELEVATION_REQUIRED
    );
    for code in [2, 5, 193, 1223] {
        assert_ne!(
            launch_io_error(Error::from_raw_os_error(code)),
            ELEVATION_REQUIRED
        );
    }
}
