//! Keep launch and mod operations on the same installation guard as the installer.
use openscp_sdk::launch::process::ProcessScanner;
pub use openscp_sdk::launch::process::{GameProcess, ProcessSnapshot, ProcessState};
use std::path::Path;

pub fn scan_game_process(executable: &Path) -> Result<ProcessSnapshot, String> {
    ProcessScanner::for_executable(executable)
        .and_then(|scanner| scanner.scan())
        .map_err(|error| format!("{}: {error}", error.code()))
}

pub fn ensure_installation_stopped(root: &Path) -> Result<(), String> {
    ensure_selected_stopped(root, &[])
}

pub fn ensure_selected_stopped(root: &Path, selected: &[std::path::PathBuf]) -> Result<(), String> {
    openscp_sdk::distribution::install::scan_selected_processes(root, selected)?
        .ensure_stopped()
        .map_err(|error| format!("{}: {error}", error.code()))
}

pub fn scan_installation_process(root: &Path) -> Result<ProcessSnapshot, String> {
    openscp_sdk::distribution::install::scan_installation_process(root)
}
