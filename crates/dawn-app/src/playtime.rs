//! Persist confirmed playtime only. A launch PID is not a game session.
#[cfg(test)]
use dawn_sdk::GameProcess;
use dawn_sdk::{ProcessSnapshot, ProcessState};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Default, Serialize, Deserialize)]
struct History {
    #[serde(default)]
    totals_ms: BTreeMap<String, u64>,
    // Detect old files without deserializing any process identities.
    #[serde(rename = "owned", default, skip_serializing)]
    legacy_owned: Option<serde::de::IgnoredAny>,
}

#[derive(Default)]
struct Session {
    last_running: Option<Duration>,
    elapsed: Duration,
}
pub struct Playtime {
    path: PathBuf,
    history: History,
    trackers: BTreeMap<String, Session>,
    pub states: BTreeMap<String, ProcessState>,
    pub error: Option<String>,
    load_error: Option<String>,
    origin: Instant,
    pub generation: u64,
}
impl Playtime {
    pub fn load(directory: &Path) -> Self {
        let path = directory.join("playtime.json");
        let (history, error) = if path.exists() {
            let result = (|| {
                if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 2 << 20 {
                    return Err("Playtime history is too large".into());
                }
                serde_json::from_slice(&fs::read(&path).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())
            })();
            match result {
                Ok(h) => (h, None),
                Err(e) => (History::default(), Some(e)),
            }
        } else {
            (History::default(), None)
        };
        let mut time = Self {
            path,
            history,
            trackers: BTreeMap::new(),
            states: BTreeMap::new(),
            load_error: error.clone(),
            error,
            origin: Instant::now(),
            generation: 0,
        };
        if time.history.legacy_owned.take().is_some() {
            time.save();
        }
        time
    }
    pub fn total_ms(&self, instance: &str) -> u64 {
        self.history.totals_ms.get(instance).copied().unwrap_or(0)
    }
    pub fn session_ms(&self, instance: &str) -> u64 {
        self.trackers
            .get(instance)
            .map_or(0, |t| t.elapsed.as_millis().min(u64::MAX as u128) as u64)
    }
    pub fn observation_time(&self, sampled_at: Instant) -> Duration {
        sampled_at.saturating_duration_since(self.origin)
    }
    pub fn launched(&mut self, instance: String) {
        self.generation = self.generation.wrapping_add(1);
        self.trackers.remove(&instance);
        self.states.insert(instance, ProcessState::Unknown);
    }
    pub fn observe(&mut self, instance: &str, snapshot: Option<&ProcessSnapshot>, at: Duration) {
        let state = snapshot.map_or(ProcessState::Unknown, |s| s.state);
        self.states.insert(instance.into(), state);
        if state == ProcessState::NotRunning {
            self.trackers.remove(instance);
            return;
        }
        let session = self.trackers.entry(instance.into()).or_default();
        if state != ProcessState::Running {
            session.last_running = None;
            return;
        }
        // A launcher can hand off between polls. Only the live installation
        // state and monotonic sample times carry across observations.
        let Some(previous) = session.last_running else {
            session.last_running = Some(at);
            return;
        };
        let Some(delta) = at.checked_sub(previous) else {
            return;
        };
        session.last_running = Some(at);
        if delta > Duration::from_secs(60) || delta.is_zero() {
            return;
        }
        session.elapsed = session.elapsed.saturating_add(delta);
        let total = self.history.totals_ms.entry(instance.into()).or_default();
        *total = total.saturating_add(delta.as_millis() as u64);
        self.save();
    }
    fn save(&mut self) {
        // Preserve unreadable history for recovery rather than replacing it with zeros.
        if let Some(error) = &self.load_error {
            self.error = Some(error.clone());
            return;
        }
        let result = (|| -> Result<(), String> {
            if let Some(parent) = self.path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let bytes = serde_json::to_vec_pretty(&self.history).map_err(|e| e.to_string())?;
            let staging = self.path.with_extension("json.tmp");
            fs::write(&staging, bytes).map_err(|e| e.to_string())?;
            fs::rename(staging, &self.path).map_err(|e| e.to_string())
        })();
        self.error = result.err();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(pid: u32, start: u64, path: &Path) -> ProcessSnapshot {
        ProcessSnapshot {
            state: ProcessState::Running,
            processes: vec![GameProcess {
                pid,
                started_unix_ms: start,
                executable: path.into(),
            }],
            unresolved_pids: vec![],
        }
    }
    #[test]
    fn confirmed_installation_time_survives_restart_without_backfilling() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/playtime-tests")
            .join(format!(
                "{}-{}",
                std::process::id(),
                super::super::platform::format::now_ms()
            ));
        let exe = dir.join("SimCity.exe");
        let mut time = Playtime::load(&dir);
        let game = snapshot(42, 1000, &exe);
        time.observe("external", Some(&game), Duration::ZERO);
        time.observe("external", Some(&game), Duration::from_secs(10));
        assert_eq!(time.total_ms("external"), 10_000);
        time.launched("a".into());
        time.observe("a", Some(&game), Duration::ZERO);
        time.observe("a", Some(&game), Duration::from_secs(10));
        assert_eq!(time.total_ms("a"), 10_000);
        time.observe("a", None, Duration::from_secs(20));
        time.observe("a", Some(&game), Duration::from_secs(30));
        assert_eq!(time.total_ms("a"), 10_000);
        time.observe("a", Some(&game), Duration::from_secs(100));
        assert_eq!(time.total_ms("a"), 10_000);
        time.observe("a", Some(&game), Duration::from_secs(110));
        assert_eq!(time.total_ms("a"), 20_000);
        let mut restored = Playtime::load(&dir);
        assert_eq!(restored.total_ms("a"), 20_000);
        assert!(restored.states.is_empty());
        restored.observe("a", Some(&snapshot(42, 2000, &exe)), Duration::ZERO);
        assert_eq!(restored.states["a"], ProcessState::Running);
        assert_eq!(restored.total_ms("a"), 20_000);
    }
    #[test]
    fn instances_stay_separate_across_process_handoff_and_exit() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/playtime-tests")
            .join(format!(
                "multi-{}-{}",
                std::process::id(),
                super::super::platform::format::now_ms()
            ));
        let exe_a = dir.join("a/SimCity.exe");
        let exe_b = dir.join("b/SimCity.exe");
        let mut time = Playtime::load(&dir);
        time.launched("a".into());
        time.launched("b".into());
        for (id, pid, exe, end) in [("a", 1, &exe_a, 10), ("b", 2, &exe_b, 20)] {
            let state = snapshot(pid, 1000, exe);
            time.observe(id, Some(&state), Duration::ZERO);
            time.observe(id, Some(&state), Duration::from_secs(end));
        }
        assert_eq!(time.total_ms("a"), 10_000);
        assert_eq!(time.total_ms("b"), 20_000);
        let successor = snapshot(9, 2000, &exe_a);
        time.observe("a", Some(&successor), Duration::from_secs(30));
        assert_eq!(time.states["a"], ProcessState::Running);
        let stopped = ProcessSnapshot {
            state: ProcessState::NotRunning,
            processes: vec![],
            unresolved_pids: vec![],
        };
        time.observe("a", Some(&stopped), Duration::from_secs(40));
        assert_eq!(time.states["a"], ProcessState::NotRunning);
        assert_eq!(time.total_ms("a"), 30_000);
        assert_eq!(time.states["b"], ProcessState::Running);
    }
    #[test]
    fn ea_handoff_counts_new_verified_pid_after_launcher_disappears() {
        let dir = std::env::temp_dir().join(format!(
            "dawn-handoff-{}-{}",
            std::process::id(),
            super::super::platform::format::now_ms()
        ));
        let exe = dir.join("retail/SimCity.exe");
        let mut time = Playtime::load(&dir);
        time.launched("retail".into());
        let stopped = ProcessSnapshot {
            state: ProcessState::NotRunning,
            processes: vec![],
            unresolved_pids: vec![],
        };
        time.observe("retail", Some(&stopped), Duration::ZERO);
        assert_eq!(time.states["retail"], ProcessState::NotRunning);
        let game = snapshot(99, 50_000, &exe);
        time.observe("retail", Some(&game), Duration::from_secs(50));
        assert_eq!(time.total_ms("retail"), 0);
        time.observe("retail", Some(&game), Duration::from_secs(60));
        assert_eq!(time.total_ms("retail"), 10_000);
        assert_eq!(time.session_ms("retail"), 10_000);
        assert_eq!(time.total_ms("offline"), 0);
        // Unknown scans break continuity. A new process between running polls does not.
        time.observe("retail", None, Duration::from_secs(70));
        time.observe("retail", Some(&game), Duration::from_secs(80));
        assert_eq!(time.total_ms("retail"), 10_000);
        let reused = snapshot(99, 90_000, &exe);
        time.observe("retail", Some(&reused), Duration::from_secs(90));
        assert_eq!(time.total_ms("retail"), 20_000);
        time.observe("retail", Some(&reused), Duration::from_secs(100));
        assert_eq!(time.total_ms("retail"), 30_000);
        time.observe("retail", Some(&stopped), Duration::from_secs(110));
        time.observe("retail", Some(&stopped), Duration::from_secs(120));
        assert_eq!(time.total_ms("retail"), 30_000);
        assert_eq!(Playtime::load(&dir).total_ms("retail"), 30_000);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn optional_live_installation_observation_accrues_in_temporary_history() {
        let Some(root) = std::env::var_os("DAWN_LIVE_PLAYTIME_ROOT") else {
            return;
        };
        let dir = std::env::temp_dir().join(format!(
            "dawn-live-playtime-{}-{}",
            std::process::id(),
            super::super::platform::format::now_ms()
        ));
        let mut time = Playtime::load(&dir);
        let start = Instant::now();
        let first = dawn_sdk::scan_installation_process(Path::new(&root)).unwrap();
        assert_eq!(
            first.state,
            ProcessState::Running,
            "Live game must be running for this opt-in check"
        );
        time.observe("live", Some(&first), start.elapsed());
        std::thread::sleep(Duration::from_secs(2));
        let second = dawn_sdk::scan_installation_process(Path::new(&root)).unwrap();
        assert_eq!(second.state, ProcessState::Running);
        time.observe("live", Some(&second), start.elapsed());
        assert!(
            time.total_ms("live") >= 2000,
            "Stable verified game must accrue observed time"
        );
        println!("confirmed observed runtime: {} ms", time.total_ms("live"));
        assert_eq!(Playtime::load(&dir).total_ms("live"), time.total_ms("live"));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn legacy_launch_pid_never_marks_a_game_running() {
        let dir = std::env::temp_dir().join(format!(
            "dawn-legacy-session-{}-{}",
            std::process::id(),
            super::super::platform::format::now_ms()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("playtime.json");
        fs::write(
            &path,
            r#"{
            "totals_ms":{"game":1234},
            "owned":{"game":{"pid":42,"launched_ms":1,"executable":"SimCity.exe"}}
        }"#,
        )
        .unwrap();
        let time = Playtime::load(&dir);
        assert!(time.states.is_empty());
        assert_eq!(time.total_ms("game"), 1234);
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(saved, serde_json::json!({"totals_ms":{"game":1234}}));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn invalid_history_is_not_overwritten() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/playtime-tests")
            .join(format!(
                "corrupt-{}-{}",
                std::process::id(),
                super::super::platform::format::now_ms()
            ));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("playtime.json"), b"broken history").unwrap();
        let mut time = Playtime::load(&dir);
        time.launched("a".into());
        assert!(time.error.is_some());
        assert_eq!(
            fs::read(dir.join("playtime.json")).unwrap(),
            b"broken history"
        );
    }
}
