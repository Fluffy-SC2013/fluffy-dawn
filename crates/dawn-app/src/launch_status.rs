//! UI lifecycle evidence, independent of PID-owned playtime accounting.
use dawn_sdk::ProcessState;
use std::{collections::BTreeMap, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchEvent {
    Waiting,
    Delayed,
    DetectionFailed,
    Running,
    Unknown,
    Exited,
    TimedOut,
    Idle,
}
#[derive(Default)]
struct Session {
    requested: Option<Duration>,
    running_since: Option<Duration>,
    confirmed: bool,
    warned: bool,
    absent_since: Option<Duration>,
}
#[derive(Default)]
pub struct LaunchStatus {
    sessions: BTreeMap<String, Session>,
}
impl LaunchStatus {
    pub fn requested(&mut self, id: String, at: Duration) {
        self.sessions.insert(
            id,
            Session {
                requested: Some(at),
                ..Default::default()
            },
        );
    }
    pub fn waiting(&self, id: &str) -> bool {
        self.sessions
            .get(id)
            .is_some_and(|s| s.requested.is_some() && !s.confirmed)
    }
    pub fn observe(&mut self, id: &str, state: Option<ProcessState>, at: Duration) -> LaunchEvent {
        let session = self.sessions.entry(id.into()).or_default();
        if !session.confirmed
            && let Some(start) = session.requested
        {
            let elapsed = at.saturating_sub(start);
            if elapsed >= Duration::from_secs(180) && state != Some(ProcessState::Running) {
                self.sessions.remove(id);
                return if state == Some(ProcessState::NotRunning) {
                    LaunchEvent::TimedOut
                } else {
                    LaunchEvent::DetectionFailed
                };
            }
            if elapsed >= Duration::from_secs(12)
                && !session.warned
                && state != Some(ProcessState::Running)
            {
                session.warned = true;
                session.running_since = None;
                return LaunchEvent::Delayed;
            }
        }
        match state {
            Some(ProcessState::Running) => {
                session.absent_since = None;
                let since = *session.running_since.get_or_insert(at);
                // Ignore short-lived launcher/bootstrap processes.
                if at.saturating_sub(since) >= Duration::from_secs(4) {
                    session.confirmed = true;
                }
                if session.confirmed {
                    LaunchEvent::Running
                } else {
                    LaunchEvent::Waiting
                }
            }
            Some(ProcessState::NotRunning) => {
                session.running_since = None;
                if session.confirmed {
                    let absent = *session.absent_since.get_or_insert(at);
                    if at.saturating_sub(absent) < Duration::from_secs(4) {
                        return LaunchEvent::Unknown;
                    }
                    self.sessions.remove(id);
                    LaunchEvent::Exited
                } else if session.requested.is_some() {
                    LaunchEvent::Waiting
                } else {
                    LaunchEvent::Idle
                }
            }
            _ => {
                session.absent_since = None;
                session.running_since = None;
                LaunchEvent::Unknown
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn at(s: u64) -> Duration {
        Duration::from_secs(s)
    }
    #[test]
    fn official_client_delay_and_bootstrap_are_not_exit_evidence() {
        let mut status = LaunchStatus::default();
        status.requested("a".into(), at(0));
        assert_eq!(
            status.observe("a", Some(ProcessState::NotRunning), at(2)),
            LaunchEvent::Waiting
        );
        assert_eq!(
            status.observe("a", Some(ProcessState::Running), at(4)),
            LaunchEvent::Waiting
        );
        assert_eq!(
            status.observe("a", Some(ProcessState::NotRunning), at(6)),
            LaunchEvent::Waiting
        );
        assert_eq!(status.observe("a", None, at(40)), LaunchEvent::Delayed);
        assert_eq!(
            status.observe("a", Some(ProcessState::NotRunning), at(90)),
            LaunchEvent::Waiting
        );
        status.observe("a", Some(ProcessState::Running), at(100));
        status.observe("a", Some(ProcessState::Running), at(104));
        assert!(!status.waiting("a"));
        assert_eq!(
            status.observe("a", Some(ProcessState::NotRunning), at(106)),
            LaunchEvent::Unknown
        );
        status.observe("a", Some(ProcessState::Running), at(108));
        status.observe("a", Some(ProcessState::NotRunning), at(110));
        assert_eq!(
            status.observe("a", Some(ProcessState::NotRunning), at(114)),
            LaunchEvent::Exited
        );
        assert_eq!(
            status.observe("a", Some(ProcessState::NotRunning), at(116)),
            LaunchEvent::Idle
        );
    }
    #[test]
    fn failed_detection_cannot_wait_forever() {
        let mut status = LaunchStatus::default();
        status.requested("a".into(), at(0));
        assert_eq!(status.observe("a", None, at(12)), LaunchEvent::Delayed);
        assert_eq!(status.observe("a", None, at(14)), LaunchEvent::Unknown);
        assert_eq!(
            status.observe("a", None, at(180)),
            LaunchEvent::DetectionFailed
        );
        assert!(!status.waiting("a"));
    }
    #[test]
    fn timeout_is_distinct_from_exit_and_instances_are_independent() {
        let mut status = LaunchStatus::default();
        status.requested("a".into(), at(0));
        status.observe("b", Some(ProcessState::Running), at(1));
        status.observe("b", Some(ProcessState::Running), at(5));
        assert_eq!(
            status.observe("a", Some(ProcessState::NotRunning), at(180)),
            LaunchEvent::TimedOut
        );
        assert_eq!(
            status.observe("b", Some(ProcessState::NotRunning), at(181)),
            LaunchEvent::Unknown
        );
        assert_eq!(
            status.observe("b", Some(ProcessState::NotRunning), at(185)),
            LaunchEvent::Exited
        );
        // A game that appears after timeout is still monitored.
        status.observe("a", Some(ProcessState::Running), at(200));
        status.observe("a", Some(ProcessState::Running), at(204));
        status.observe("a", Some(ProcessState::NotRunning), at(210));
        assert_eq!(
            status.observe("a", Some(ProcessState::NotRunning), at(214)),
            LaunchEvent::Exited
        );
    }
}
