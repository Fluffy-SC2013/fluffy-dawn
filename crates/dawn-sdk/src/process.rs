//! All process enumeration, identity, installation scope and time accounting
//! belong to the public SDK. This module is only a host-facing error adapter.
use openscp_sdk::launch::process::ProcessScanner;
pub use openscp_sdk::launch::process::{
    GameProcess, PlayTimeTracker, ProcessSnapshot, ProcessState,
};
use std::path::Path;

pub fn scan_game_process(executable: &Path) -> Result<ProcessSnapshot, String> {
    ProcessScanner::for_executable(executable)
        .and_then(|scanner| scanner.scan())
        .map_err(|error| format!("{}: {error}", error.code()))
}

pub fn ensure_installation_stopped(root: &Path) -> Result<(), String> {
    ProcessScanner::for_installation(root)
        .and_then(|scanner| scanner.ensure_stopped())
        .map_err(|error| format!("{}: {error}", error.code()))
}

pub fn scan_installation_process(root: &Path) -> Result<ProcessSnapshot, String> {
    ProcessScanner::for_installation(root)
        .and_then(|scanner| scanner.scan())
        .map_err(|error| format!("{}: {error}", error.code()))
}
