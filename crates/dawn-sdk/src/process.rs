//! Process identity and time accounting use the SDK. No game control actions.
pub use openscp_sdk::launch::process::{
    GameProcess, PlayTimeTracker, ProcessSnapshot, ProcessState,
};
use openscp_sdk::launch::process::{ProcessCandidate, ProcessScanner};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

pub fn scan_game_process(executable: &Path) -> Result<ProcessSnapshot, String> {
    if executable
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("SimCity.exe"))
    {
        let mut snapshot = ProcessScanner::new(executable)
            .map_err(|e| e.to_string())?
            .scan()
            .map_err(|e| e.to_string())?;
        for process in &mut snapshot.processes {
            process.executable = executable.to_owned();
        }
        return Ok(snapshot);
    }
    // The SDK's native scanner enumerates only SimCity.exe. The installer also
    // produces renamed map runtimes: enumerate that explicit name and classify
    // its exact canonical path with the SDK, never match a SimCity* prefix.
    classify_runtime(executable, runtime_candidates(executable)?)
}
fn path_key(path: &Path) -> String {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_owned())
        .to_string_lossy()
        .replace('/', "\\")
        .trim_start_matches("\\\\?\\")
        .to_lowercase()
}
fn classify_runtime(
    executable: &Path,
    candidates: Vec<ProcessCandidate>,
) -> Result<ProcessSnapshot, String> {
    let surrogate = executable.with_file_name("SimCity.exe");
    let candidates: Vec<_> = candidates
        .into_iter()
        .filter_map(|mut c| {
            if let Some(path) = &c.executable {
                if !path.is_absolute() {
                    c.executable = None;
                } else if path_key(path) == path_key(executable) {
                    c.executable = Some(surrogate.clone());
                } else {
                    return None;
                }
            }
            Some(c)
        })
        .collect();
    let mut result = ProcessScanner::new(surrogate)
        .map_err(|e| e.to_string())?
        .classify(&candidates);
    for process in &mut result.processes {
        process.executable = executable.to_owned();
    }
    Ok(result)
}
#[cfg(windows)]
fn runtime_candidates(executable: &Path) -> Result<Vec<ProcessCandidate>, String> {
    use std::{
        os::windows::process::CommandExt,
        process::{Command, Stdio},
        time::Instant,
    };
    let name = executable
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Invalid runtime filename")?;
    if !name
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
    {
        return Err("Invalid runtime filename".into());
    }
    let root = PathBuf::from(std::env::var_os("SystemRoot").ok_or("SystemRoot missing")?);
    let native = root.join("Sysnative/WindowsPowerShell/v1.0/powershell.exe");
    let host = if native.is_file() {
        native
    } else {
        root.join("System32/WindowsPowerShell/v1.0/powershell.exe")
    };
    const SCRIPT: &str = r#"$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false); $rows=@(Get-CimInstance Win32_Process -Filter "Name='$env:DAWN_SCAN_NAME'" | ForEach-Object { @{pid=[uint32]$_.ProcessId; executable=$_.ExecutablePath; started_unix_ms=$(if ($null -ne $_.CreationDate) { ([DateTimeOffset]$_.CreationDate).ToUnixTimeMilliseconds() } else { $null })} }); ConvertTo-Json -InputObject $rows -Compress"#;
    let mut child = Command::new(host)
        .env("DAWN_SCAN_NAME", name)
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if start.elapsed() >= Duration::from_secs(30) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Process enumeration timed out".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() || output.stdout.len() > 1_048_576 {
        return Err("Process enumeration failed".into());
    }
    let candidates: Vec<ProcessCandidate> =
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    if candidates.len() > 4096 {
        return Err("Too many process candidates".into());
    }
    Ok(candidates)
}
#[cfg(not(windows))]
fn runtime_candidates(_: &Path) -> Result<Vec<ProcessCandidate>, String> {
    Err("Process scanning requires Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renamed_runtime_checks_paths_creation_times_and_unknown_candidates() {
        let root = std::env::current_dir().unwrap();
        let exe = root.join("SimCity-Map.exe");
        let candidate = |pid, executable, started_unix_ms| ProcessCandidate {
            pid,
            executable,
            started_unix_ms,
        };
        let result = classify_runtime(
            &exe,
            vec![
                candidate(1, Some(exe.clone()), Some(10)),
                candidate(2, Some(root.join("other/SimCity-Map.exe")), Some(10)),
            ],
        )
        .unwrap();
        assert_eq!(result.state, ProcessState::Running);
        assert_eq!(result.processes.len(), 1);
        assert_eq!(result.processes[0].executable, exe);
        assert_eq!(
            classify_runtime(&exe, vec![candidate(3, None, None)])
                .unwrap()
                .state,
            ProcessState::Unknown
        );
        assert_eq!(
            classify_runtime(&exe, vec![]).unwrap().state,
            ProcessState::NotRunning
        );
    }
}

#[cfg(all(test, windows))]
mod native_tests {
    use super::*;
    #[test]
    fn reads_actual_process_path_and_creation_time_without_starting_a_game() {
        let exe = std::env::current_exe().unwrap();
        let result = scan_game_process(&exe).unwrap();
        assert_eq!(result.state, ProcessState::Running);
        let process = result
            .processes
            .iter()
            .find(|p| p.pid == std::process::id())
            .unwrap();
        assert!(process.started_unix_ms > 0);
        assert_eq!(process.executable, exe);
    }
}
