//! Read-only inspection of the selected installation. No DLL is loaded.
use super::*;
use object::{LittleEndian, pe, read::pe::PeFile32};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};

const DLL: &str = "SimCity/d3d9.dll";
const INI: &str = "SimCity/OpenSCP-map-runtime.ini";
const REPORT: &str = "SimCity/OpenSCP-map-runtime.status.json";
const R12: &str = "5b4d509a5a6cabda138db1ae47ae83453c3b6b84c1f9326825d6a7c2409ef0ae";
// Identification only. This table never grants installation approval.
const RELEASES: &[&str] = &[
    "efbb0bd22e2fc1eec9a5d55648b078ba52fd398d40a2f9b43a84310eb763e8c0",
    "d86c17de31f0c8db54900eb7721e0e34b52ba7d42ec7e8817182515db6a390af",
    "7a2ae9ba8bf00904e1f0827b915114887aba535afd55cf75be02ee067e3bdc9a",
    "2702b0ff88bbb8ea88f93a1404cf71a459ecbb6d1d4692686291c31c818fc0a8",
    "8dca26382af0464756856a870f719d545830143a95cb2e2c5ba49d477d429ead",
    "ea090f31941a04239deb98ce36c38e0233de0082a0107ad361d375e8676508d5",
    "266b7278565a0f46116baecd7647e2b163034d37b8863e86c056aa0b25d46880",
    R12,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapCheck {
    SelectGame,
    Layout,
    Unknown,
    Ready,
    Plugin,
    Missing,
    Changed,
    Config,
    NoMaps,
    Unverified,
    Active,
    Inactive,
    Stale,
    Fallback,
}

impl DawnState {
    fn map_records(&self) -> impl Iterator<Item = &dawn_scp::ScpFile> {
        self.installed
            .iter()
            .flat_map(|m| &m.runtime_files)
            .filter(|f| f.install_path.replace('\\', "/").eq_ignore_ascii_case(DLL))
    }

    pub fn map_diagnostic(&self) -> MapCheck {
        let Some(game) = self.game() else {
            return MapCheck::SelectGame;
        };
        let root = Path::new(&game.root);
        let exe = root.join("SimCity/SimCity.exe");
        if check_installation(root).ok().as_ref() != Some(&exe)
            || game.exe.as_deref().map(Path::new) != Some(&exe)
        {
            return MapCheck::Layout;
        }
        inspect(root, self.map_records()).unwrap_or(MapCheck::Unknown)
    }

    // Only a verified break in an existing managed runtime stops a launch.
    // Never use an old status report as a launch gate.
    pub(super) fn check_map_entry(&self, root: &Path) -> Result<(), String> {
        check_managed_entry(root, self.map_records())
    }
}

fn check_managed_entry<'a>(
    root: &Path,
    records: impl Iterator<Item = &'a dawn_scp::ScpFile>,
) -> Result<(), String> {
    let records: Vec<_> = records.filter(|r| r.role == "shared-runtime").collect();
    if records.is_empty() {
        return Ok(());
    }
    match entry(root, records.into_iter()) {
        Ok(Entry::Broken(_)) => Err(
            "大地图启动文件缺失或已被替换。请在「诊断」中查看大地图兼容性，修复后再启动。".into(),
        ),
        _ => Ok(()),
    }
}

fn bounded(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let f = File::open(path)?;
    if !f.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut data = Vec::new();
    f.take(limit + 1).read_to_end(&mut data)?;
    if data.len() as u64 > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(data)
}

enum Entry {
    Empty,
    Broken(MapCheck),
    Installed(String),
}
fn entry<'a>(
    root: &Path,
    records: impl Iterator<Item = &'a dawn_scp::ScpFile>,
) -> io::Result<Entry> {
    let records: Vec<_> = records.collect();
    let path = root.join(DLL);
    let ini = root.join(INI).try_exists()?;
    if !path.try_exists()? {
        return Ok(if ini || !records.is_empty() {
            Entry::Broken(MapCheck::Missing)
        } else {
            Entry::Empty
        });
    }
    let hash = dawn_sdk::hash_file(&path).map_err(io::Error::other)?;
    if !RELEASES.contains(&hash.as_str())
        && records
            .iter()
            .any(|r| r.role == "shared-runtime" && !r.sha256.eq_ignore_ascii_case(&hash))
    {
        return Ok(Entry::Broken(MapCheck::Changed));
    }
    if !RELEASES.contains(&hash.as_str())
        && !records
            .iter()
            .any(|r| r.role == "shared-runtime" && r.sha256.eq_ignore_ascii_case(&hash))
    {
        return Ok(Entry::Broken(if ini {
            MapCheck::Changed
        } else {
            MapCheck::Plugin
        }));
    }
    if !ini {
        return Ok(Entry::Broken(MapCheck::Config));
    }
    Ok(Entry::Installed(hash))
}

fn inspect<'a>(
    root: &Path,
    records: impl Iterator<Item = &'a dawn_scp::ScpFile>,
) -> io::Result<MapCheck> {
    let exe = root.join("SimCity/SimCity.exe");
    let mut head = Vec::new();
    File::open(&exe)?.take(65536).read_to_end(&mut head)?;
    let Ok(pe) = PeFile32::parse(head.as_slice()) else {
        return Ok(MapCheck::Unknown);
    };
    let h = &pe.nt_headers().file_header;
    if h.machine.get(LittleEndian) != pe::IMAGE_FILE_MACHINE_I386
        || h.characteristics
            .get(LittleEndian)
            .contains(pe::IMAGE_FILE_DLL)
    {
        return Ok(MapCheck::Layout);
    }
    let data = root.join("SimCityData");
    let mut latest = fs::metadata(&exe)?.modified()?;
    let mut maps = 0u64;
    for file in fs::read_dir(&data)? {
        let file = file?;
        let name = file.file_name().to_string_lossy().to_ascii_lowercase();
        if let Some(hash) = name
            .strip_prefix("openscp_")
            .and_then(|n| n.strip_suffix(".package"))
            && hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
            && file.file_type()?.is_file()
            && discoverable(&mut File::open(file.path())?)?
        {
            maps += 1;
            latest = latest.max(file.metadata()?.modified()?);
        }
    }
    let hash = match entry(root, records)? {
        Entry::Empty => {
            return Ok(if maps != 0 {
                MapCheck::Missing
            } else if ![
                ("SimCity_App.package", "000_LauncherTweak.package"),
                ("SimCity_Game.package", "openscp-panel-runtime-v1.package"),
            ]
            .iter()
            .all(|(base, overlay)| data.join(base).is_file() || data.join(overlay).is_file())
            {
                // An archive may supply these scripts itself. Defer to the actual installer.
                MapCheck::Unknown
            } else {
                MapCheck::Ready
            });
        }
        Entry::Broken(reason) => return Ok(reason),
        Entry::Installed(hash) => hash,
    };
    let ini = root.join(INI);
    let raw = bounded(&ini, 65536)?;
    let config = String::from_utf8_lossy(&raw).to_ascii_lowercase();
    let mut map = false;
    let (mut width, mut env) = (false, None);
    for line in config.lines().map(str::trim) {
        if line.starts_with('[') {
            map = line == "[map]";
            continue;
        }
        if map && let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "width" => width = v.trim() == "8192",
                "environment" => {
                    env = u32::from_str_radix(v.trim().strip_prefix("0x").unwrap_or(""), 16).ok()
                }
                _ => {}
            }
        }
    }
    if !width || env.unwrap_or_default() == 0 {
        return Ok(MapCheck::Config);
    }
    if maps == 0 {
        return Ok(MapCheck::NoMaps);
    }
    let status = root.join(REPORT);
    if !status.try_exists()? {
        return Ok(MapCheck::Unverified);
    }
    for file in [
        ini,
        root.join(DLL),
        root.join("SimCity/OpenSCP-d3d9-backend.dll"),
    ] {
        if file.try_exists()? {
            latest = latest.max(fs::metadata(file)?.modified()?);
        }
    }
    if fs::metadata(&status)?.modified()? < latest {
        return Ok(MapCheck::Stale);
    }
    let s: serde_json::Value =
        serde_json::from_slice(&bounded(&status, 65536)?).map_err(io::Error::other)?;
    if let Some(index) = RELEASES.iter().position(|&pin| pin == hash)
        && !s["contract"]
            .as_str()
            .is_some_and(|v| v.ends_with(&format!("-r{}", index + 5)))
    {
        return Ok(MapCheck::Stale);
    }
    if s["state"] == "disabled" || s["state"] == "deferred" {
        return Ok(MapCheck::Inactive);
    }
    if s["state"] != "active"
        || !s["contract"]
            .as_str()
            .is_some_and(|s| s.starts_with("openscp.native-8k/"))
    {
        return Ok(MapCheck::Unverified);
    }
    if s["hooksInstalled"] != true || s["discoveredMaps"].as_u64().unwrap_or(0) == 0 {
        return Ok(MapCheck::Inactive);
    }
    if s["discoveredMaps"] != maps
        || !s["configuredEnvironment"]
            .as_str()
            .is_some_and(|v| v.eq_ignore_ascii_case(&format!("0x{:08x}", env.unwrap())))
    {
        return Ok(MapCheck::Stale);
    }
    if s["d3d9Backend"]
        .as_str()
        .is_some_and(|v| v.starts_with("system ("))
    {
        return Ok(MapCheck::Fallback);
    }
    Ok(MapCheck::Active)
}

// Mirrors native_map_runtime/map_environments.h. Read only the index and F0 header.
fn discoverable(f: &mut File) -> io::Result<bool> {
    fn word(b: &[u8], n: usize) -> u32 {
        u32::from_le_bytes(b[n * 4..n * 4 + 4].try_into().unwrap())
    }
    let mut h = [0; 96];
    let size = f.metadata()?.len();
    if size < 96 {
        return Ok(false);
    }
    f.read_exact(&mut h)?;
    let (count, len, start) = (word(&h, 9), word(&h, 11), word(&h, 16));
    if &h[..4] != b"DBPF"
        || !(1..=65536).contains(&count)
        || len != 8 + 28 * count
        || start < 96
        || start as u64 + len as u64 > size
    {
        return Ok(false);
    }
    f.seek(SeekFrom::Start(start.into()))?;
    let mut idx = vec![0; len as usize];
    f.read_exact(&mut idx)?;
    if word(&idx, 0) != 4 || word(&idx, 1) != 0 {
        return Ok(false);
    }
    let (mut bootstrap, mut found) = (false, false);
    for row in idx[8..].as_chunks::<28>().0 {
        bootstrap |= word(row, 0) == 0x08068aed;
        if word(row, 0) != 0x03e421f0 || word(row, 2) != 0x8238c400 || word(row, 5) != 0x200014 {
            continue;
        }
        let offset = word(row, 3);
        if found
            || word(row, 1) == 0
            || word(row, 4) & 0x7fffffff != 0x200014
            || word(row, 6) & 0xffff != 0
            || offset < 96
            || offset as u64 + 0x200014 > start as u64
        {
            return Ok(false);
        }
        let mut image = [0; 20];
        f.seek(SeekFrom::Start(offset.into()))?;
        f.read_exact(&mut image)?;
        if word(&image, 1) != 0x40000 || word(&image, 2) != 0x40000 || word(&image, 4) != 0x2000 {
            return Ok(false);
        }
        found = true;
    }
    Ok(bootstrap && found)
}

#[cfg(test)]
mod tests;
