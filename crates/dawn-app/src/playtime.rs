//! Only launcher-owned process lifetimes contribute to persisted play time.
#[cfg(test)]
use dawn_sdk::GameProcess;
use dawn_sdk::{PlayTimeTracker, ProcessSnapshot, ProcessState};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Serialize, Deserialize)]
struct OwnedProcess {
    pid: u32,
    started_ms: Option<u64>,
    executable: PathBuf,
    launched_ms: u64,
}
#[derive(Default, Serialize, Deserialize)]
struct History {
    #[serde(default)]
    totals_ms: BTreeMap<String, u64>,
    #[serde(default)]
    owned: BTreeMap<String, OwnedProcess>,
}
pub struct Playtime {
    path: PathBuf,
    history: History,
    trackers: BTreeMap<String, PlayTimeTracker>,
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
        Self {
            path,
            history,
            trackers: BTreeMap::new(),
            states: BTreeMap::new(),
            load_error: error.clone(),
            error,
            origin: Instant::now(),
            generation: 0,
        }
    }
    pub fn targets(&self) -> Vec<(String, PathBuf)> {
        self.history
            .owned
            .iter()
            .map(|(id, p)| (id.clone(), p.executable.clone()))
            .collect()
    }
    pub fn total_ms(&self, instance: &str) -> u64 {
        self.history.totals_ms.get(instance).copied().unwrap_or(0)
    }
    pub fn session_ms(&self, instance: &str) -> u64 {
        self.trackers.get(instance).map_or(0, |t| {
            t.observed_running.as_millis().min(u64::MAX as u128) as u64
        })
    }
    pub fn owned(&self, instance: &str) -> bool {
        self.history.owned.contains_key(instance)
    }
    pub fn observation_time(&self, sampled_at: Instant) -> Duration {
        sampled_at.saturating_duration_since(self.origin)
    }
    pub fn launched(&mut self, instance: String, executable: PathBuf, pid: u32, now_ms: u64) {
        self.generation = self.generation.wrapping_add(1);
        self.history.owned.insert(
            instance.clone(),
            OwnedProcess {
                pid,
                started_ms: None,
                executable,
                launched_ms: now_ms,
            },
        );
        self.trackers.remove(&instance);
        self.states.insert(instance, ProcessState::Running);
        self.save();
    }
    pub fn observe(&mut self, instance: &str, snapshot: Option<&ProcessSnapshot>, at: Duration) {
        let state = snapshot.map_or(ProcessState::Unknown, |s| s.state);
        self.states.insert(instance.into(), state);
        let Some(owned) = self.history.owned.get_mut(instance) else {
            return;
        };
        let process = snapshot
            .and_then(|s| {
                s.processes.iter().find(|p| {
                    p.pid == owned.pid
                        && p.executable == owned.executable
                        && match owned.started_ms {
                            Some(start) => start == p.started_unix_ms,
                            None => p.started_unix_ms >= owned.launched_ms.saturating_sub(2000),
                        }
                })
            })
            .cloned();
        if let Some(p) = &process {
            owned.started_ms = Some(p.started_unix_ms);
        }
        let owned_state = if process.is_none()
            && snapshot.is_some_and(|s| s.unresolved_pids.contains(&owned.pid))
        {
            ProcessState::Unknown
        } else {
            state
        };
        let filtered = ProcessSnapshot {
            state: owned_state,
            processes: process.into_iter().collect(),
            unresolved_pids: vec![],
        };
        let tracker = self
            .trackers
            .entry(instance.into())
            .or_insert_with(|| PlayTimeTracker::new(Duration::from_secs(60)));
        let before = tracker.observed_running;
        if tracker.observe(at, snapshot.map(|_| &filtered)).is_err() {
            return;
        }
        let added = tracker
            .observed_running
            .saturating_sub(before)
            .as_millis()
            .min(u64::MAX as u128) as u64;
        if added > 0 {
            let total = self.history.totals_ms.entry(instance.into()).or_default();
            *total = total.saturating_add(added);
        }
        // Unknown is not stopped. Never adopt a different PID or reused PID.
        if owned_state != ProcessState::Unknown && filtered.processes.is_empty() {
            self.history.owned.remove(instance);
            self.trackers.remove(instance);
        }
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
    fn only_owned_identity_is_counted_and_totals_survive_restart() {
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
        assert_eq!(time.total_ms("external"), 0);
        time.launched("a".into(), exe.clone(), 42, 1000);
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
        assert!(restored.owned("a"));
        restored.observe("a", Some(&snapshot(42, 2000, &exe)), Duration::ZERO);
        assert!(!restored.owned("a"));
        assert_eq!(restored.total_ms("a"), 20_000);
    }
    #[test]
    fn instances_stay_separate_unknown_owned_pid_is_retained_and_exit_stops_timing() {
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
        time.launched("a".into(), exe_a.clone(), 1, 1000);
        time.launched("b".into(), exe_b.clone(), 2, 1000);
        for (id, pid, exe, end) in [("a", 1, &exe_a, 10), ("b", 2, &exe_b, 20)] {
            let state = snapshot(pid, 1000, exe);
            time.observe(id, Some(&state), Duration::ZERO);
            time.observe(id, Some(&state), Duration::from_secs(end));
        }
        assert_eq!(time.total_ms("a"), 10_000);
        assert_eq!(time.total_ms("b"), 20_000);
        let mut unknown = snapshot(9, 2000, &exe_a);
        unknown.unresolved_pids.push(1);
        time.observe("a", Some(&unknown), Duration::from_secs(30));
        assert!(time.owned("a"));
        let stopped = ProcessSnapshot {
            state: ProcessState::NotRunning,
            processes: vec![],
            unresolved_pids: vec![],
        };
        time.observe("a", Some(&stopped), Duration::from_secs(40));
        assert!(!time.owned("a"));
        assert_eq!(time.total_ms("a"), 10_000);
        assert!(time.owned("b"));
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
        time.launched("a".into(), dir.join("SimCity.exe"), 1, 1000);
        assert!(time.error.is_some());
        assert_eq!(
            fs::read(dir.join("playtime.json")).unwrap(),
            b"broken history"
        );
    }
}
