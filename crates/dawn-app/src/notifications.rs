use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationCategory {
    Mods,
    Game,
    System,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SystemNotification {
    pub id: i64,
    pub time_ms: i64,
    pub category: NotificationCategory,
    pub level: ToastLevel,
    pub title: String,
    pub detail: String,
    pub instance: Option<String>,
    pub read: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstallPhase {
    Installing,
    Failed,
    Succeeded,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstallAttempt {
    pub instance_id: String,
    pub archive_hash: String,
    pub phase: InstallPhase,
    pub detail: String,
    pub updated_ms: i64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct NotificationCenter {
    pub items: Vec<SystemNotification>,
    #[serde(default)]
    pub installations: Vec<InstallAttempt>,
    #[serde(skip)]
    pub(super) observed_status: String,
    #[serde(skip)]
    pub popups: Vec<(i64, std::time::Instant, ToastMessage)>,
}
impl NotificationCenter {
    pub(super) fn load(root: &Path) -> Self {
        let path = root.join("notifications.json");
        if fs::metadata(&path).is_ok_and(|m| m.len() <= 16 * 1024 * 1024)
            && let Ok(bytes) = fs::read(path)
            && let Ok(mut center) = serde_json::from_slice::<Self>(&bytes)
        {
            center.items.truncate(200);
            center.installations.truncate(512);
            for attempt in &mut center.installations {
                if attempt.phase == InstallPhase::Installing {
                    attempt.phase = InstallPhase::Failed;
                    attempt.detail = "上次安装被中断，请重试".into();
                }
            }
            return center;
        }
        Self::default()
    }
    pub fn unread(&self) -> usize {
        self.items.iter().filter(|n| !n.read).count()
    }
}
impl DawnState {
    pub fn install_attempt(&self, hash: &str) -> Option<&InstallAttempt> {
        let instance = self.settings.active_instance.as_deref()?;
        self.notifications
            .installations
            .iter()
            .find(|a| a.instance_id == instance && a.archive_hash == hash)
    }
    pub fn clear_install_attempt(&mut self, instance_id: &str, hash: &str) {
        self.notifications
            .installations
            .retain(|a| a.instance_id != instance_id || a.archive_hash != hash);
        self.persist_notifications();
    }
    pub fn record_install_attempt(
        &mut self,
        instance_id: &str,
        hash: &str,
        phase: InstallPhase,
        detail: impl Into<String>,
    ) {
        self.notifications
            .installations
            .retain(|a| a.instance_id != instance_id || a.archive_hash != hash);
        self.notifications.installations.insert(
            0,
            InstallAttempt {
                instance_id: instance_id.into(),
                archive_hash: hash.into(),
                phase,
                detail: detail.into().chars().take(4096).collect(),
                updated_ms: platform::format::now_ms(),
            },
        );
        self.notifications.installations.truncate(512);
        self.persist_notifications();
    }
    pub fn notify_event(
        &mut self,
        category: NotificationCategory,
        level: ToastLevel,
        title: impl Into<String>,
        detail: impl Into<String>,
    ) {
        let instance = self.active_instance().map(|i| i.name.clone());
        self.notify_event_for_instance(category, level, title, detail, instance);
    }
    pub fn notify_event_for_instance(
        &mut self,
        category: NotificationCategory,
        level: ToastLevel,
        title: impl Into<String>,
        detail: impl Into<String>,
        instance: Option<String>,
    ) {
        let title = title.into();
        let detail = detail.into();
        let now = platform::format::now_ms();
        let id = self
            .notifications
            .items
            .first()
            .map_or(now, |n| now.max(n.id.saturating_add(1)));
        self.notifications.items.insert(
            0,
            SystemNotification {
                id,
                time_ms: now,
                category,
                level,
                title: title.clone(),
                detail: detail.clone(),
                instance,
                read: false,
            },
        );
        self.notifications.items.truncate(200);
        self.notifications.observed_status = self.status.clone();
        self.toast = Some(ToastMessage {
            level,
            title,
            detail,
        });
        self.notifications.popups.push((
            id,
            std::time::Instant::now(),
            self.toast.clone().unwrap(),
        ));
        if self.notifications.popups.len() > 20 {
            self.notifications.popups.remove(0);
        }
        self.persist_notifications();
    }
    // Legacy operation results are also visible, while explicit notifications
    // own their status change to avoid recording the same result twice.
    pub fn capture_status_notification(&mut self) {
        if self.notifications.observed_status == self.status {
            return;
        }
        let initial = self.notifications.observed_status.is_empty();
        self.notifications.observed_status = self.status.clone();
        if self
            .notifications
            .items
            .first()
            .is_some_and(|n| n.detail == self.status)
        {
            return;
        }
        if self.status.is_empty() || (initial && self.status.starts_with("就绪")) {
            return;
        }
        self.notify_event(
            NotificationCategory::System,
            ToastLevel::Info,
            "系统消息",
            self.status.clone(),
        );
    }
    pub fn mark_notifications_read(&mut self) {
        for item in &mut self.notifications.items {
            item.read = true;
        }
        self.persist_notifications();
    }
    pub fn clear_notifications(&mut self) {
        self.notifications.items.clear();
        self.persist_notifications();
    }
    fn persist_notifications(&mut self) {
        let result = (|| -> std::io::Result<()> {
            fs::create_dir_all(&self.data_dir)?;
            let bytes = serde_json::to_vec_pretty(&self.notifications)?;
            // Same-directory temporary file prevents readers from seeing partial JSON.
            let staging = self.data_dir.join("notifications.json.tmp");
            fs::write(&staging, bytes)?;
            fs::rename(staging, self.data_dir.join("notifications.json"))
        })();
        if let Err(error) = result {
            if let Some(toast) = &mut self.toast {
                toast.detail.push_str(&format!(
                    "\nNotification history could not be saved: {error}"
                ));
            }
        }
    }
}
