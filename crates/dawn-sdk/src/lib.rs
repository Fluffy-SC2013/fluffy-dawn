//! Integration boundary for the future openscp-sdk.
//!
//! Today the SDK is intentionally absent. Callers must treat every capability
//! as unavailable instead of falling back to ad-hoc file operations.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SdkStatus {
    #[default]
    NotIntegrated,
    Ready,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Capabilities {
    pub scmod_install: bool,
    pub dependency_resolve: bool,
    pub save_read: bool,
    pub save_write: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Sdk {
    status: SdkStatus,
}

impl Sdk {
    pub fn status(&self) -> SdkStatus {
        self.status
    }

    pub fn is_ready(&self) -> bool {
        self.status == SdkStatus::Ready
    }

    pub fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }

    pub fn summary(&self) -> &'static str {
        match self.status {
            SdkStatus::NotIntegrated => "openscp-sdk 未接入",
            SdkStatus::Ready => "openscp-sdk 已接入",
        }
    }
}
