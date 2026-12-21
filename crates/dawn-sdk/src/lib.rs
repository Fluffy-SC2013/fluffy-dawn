//! OpenSCP distribution adapter. SDK types stay inside this crate.
mod distribution;
mod presentation;
pub use presentation::*;
mod game;
mod startup;
pub use startup::warm_menu_indexes;
mod process;
mod saves;
pub use distribution::*;
pub use game::*;
pub use openscp_sdk::distribution::install::native_8k::{ReleaseRequest, RuntimeCatalog};
pub use openscp_sdk::distribution::install::{
    InstallPlan, STOCK_EXECUTABLES, bundled::PROVIDERS,
    capability_version as installer_capability_version, effective_executable, install_name,
    prepare as prepare_install, transaction as install_transaction,
};
pub use process::*;
pub use saves::*;
#[cfg(test)]
mod tests;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SdkStatus {
    NotIntegrated,
    #[default]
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
pub struct Sdk;
impl Sdk {
    pub fn status(&self) -> SdkStatus {
        SdkStatus::Ready
    }
    pub fn is_ready(&self) -> bool {
        true
    }
    pub fn capabilities(&self) -> Capabilities {
        Capabilities {
            scmod_install: true,
            dependency_resolve: true,
            save_read: true,
            ..Capabilities::default()
        }
    }
    pub fn summary(&self) -> &'static str {
        "openscp-sdk 0.3.13"
    }
}

pub use openscp_sdk::distribution::install::archive_install::{
    Targets as InstallTargets, install_archive, install_archive_with_event, installed_receipt,
    is_installed as sdk_archive_installed, prepare_archive,
};

pub use openscp_sdk::distribution::update::{ModChange, ModInstallEvent};

pub use openscp_sdk::save_context;
mod save_identity;
pub use save_identity::*;

pub use openscp_sdk::distribution::{install::manager, manifest::Dependency};
