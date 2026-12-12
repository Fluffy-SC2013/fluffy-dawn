use super::*;
use dawn_sdk::{ReleaseRequest, RuntimeCatalog};

/// One installation attempt, including any retries after explicit user approval.
pub struct RuntimeReview {
    file: Option<PathBuf>,
    pub(super) pending: Option<ReleaseRequest>,
    approved: Vec<ReleaseRequest>,
    pub(super) existing: Option<String>,
    preserve: Option<String>,
}

impl Default for RuntimeReview {
    fn default() -> Self {
        Self {
            file: user_catalog(),
            pending: None,
            approved: Vec::new(),
            existing: None,
            preserve: None,
        }
    }
}
impl RuntimeReview {
    #[cfg(test)]
    pub(super) fn isolated(path: PathBuf) -> Self {
        Self {
            file: Some(path),
            ..Self::default()
        }
    }

    pub(super) fn request(&mut self, request: ReleaseRequest) {
        if self.file.is_some() {
            self.pending = Some(request);
        }
    }

    pub fn pending(&self) -> Option<&ReleaseRequest> {
        self.pending.as_ref()
    }

    pub(super) fn request_existing(&mut self, hash: &str) {
        if self.file.is_some() && self.preserve.is_none() {
            self.existing = Some(hash.to_owned());
        }
    }
    pub fn existing_file(&self) -> Option<&str> {
        self.existing.as_deref()
    }

    pub fn approve_pending(&mut self) {
        if let Some(hash) = self.existing.take() {
            self.preserve = Some(hash);
        }

        if let Some(request) = self.pending.take() {
            self.approved.push(request);
        }
    }

    pub(super) fn configure(&self, catalog: &mut RuntimeCatalog) -> Result<(), String> {
        if let Some(file) = &self.file {
            if let Some(hash) = &self.preserve {
                catalog.preserve_existing(hash);
            }
            for (contract, hash) in read_pins(file)? {
                catalog.trust_release(&contract, &hash)?;
            }
        }
        for request in &self.approved {
            catalog.trust_release(&request.contract, &request.sha256)?;
        }
        Ok(())
    }

    pub(super) fn remember(&self) -> Result<(), String> {
        if self.approved.is_empty() {
            return Ok(());
        }
        let file = self.file.as_ref().ok_or("No local user profile")?;
        let mut pins = read_pins(file)?;
        for request in &self.approved {
            if pins
                .get(&request.contract)
                .is_some_and(|h| h != &request.sha256)
            {
                return Err("Conflicting native 8K release".into());
            }
            pins.insert(request.contract.clone(), request.sha256.clone());
        }
        write_pins(file, &pins)
    }
}

// Keep executable approvals outside the installation, mod cache and game directory.
// An administrator-provided catalog is authoritative and disables interactive enrollment.
fn user_catalog() -> Option<PathBuf> {
    if std::env::var_os("DAWN_NATIVE_8K_TRUST").is_some() {
        return None;
    }
    platform::legacy_app_data_dir().map(|dir| dir.join("native-8k-approvals.json"))
}

type Pins = BTreeMap<String, String>;
fn read_pins(path: &Path) -> Result<Pins, String> {
    use std::io::Read;
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Pins::new()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut bytes = Vec::new();
    file.take(65537)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 65536 {
        return Err(format!("Invalid release catalog: {}", path.display()));
    }
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_pins(path: &Path, pins: &Pins) -> Result<(), String> {
    use std::io::Write;
    let data = serde_json::to_vec_pretty(pins).map_err(|e| e.to_string())?;
    if data.len() > 65536 {
        return Err("Native release catalog is full".into());
    }
    let temp = path.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        platform::format::now_ms()
    ));
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = fs::File::create_new(&temp).map_err(|e| format!("{}: {e}", temp.display()))?;
    let save = || -> std::io::Result<()> {
        out.write_all(&data)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&temp, path)
    };
    save().map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("{}: {e}", path.display())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approvals_survive_restarts_and_allow_skipped_revisions() {
        let folder = std::env::temp_dir().join(format!(
            "dawn-pins-{}-{}",
            std::process::id(),
            platform::format::now_ms()
        ));
        let file = folder.join("trust.json");
        for n in [20, 30] {
            let mut pins = read_pins(&file).unwrap();
            pins.insert(
                format!("openscp.native-8k/2027-01-01-r{n}"),
                format!("{n:064x}"),
            );
            write_pins(&file, &pins).unwrap();
        }
        let mut catalog = RuntimeCatalog::default();
        let pins = read_pins(&file).unwrap();
        assert_eq!(pins.len(), 2);
        for (contract, hash) in pins {
            catalog.trust_release(&contract, &hash).unwrap();
        }
        assert!(
            catalog
                .trust_release("openscp.native-8k/2027-01-01-r30", &"a".repeat(64))
                .is_err()
        );
        fs::remove_file(file).unwrap();
        fs::remove_dir(folder).unwrap();
    }
}
