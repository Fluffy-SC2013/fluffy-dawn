use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
    time::{Duration, Instant},
};

/// Runs on Dawn's existing startup worker. Finish and drop all handles
/// before the UI can launch the game. A cold or invalid file is optional.
pub fn warm_menu_indexes(root: &Path) -> usize {
    let deadline = Instant::now() + Duration::from_millis(120);
    let mut buf = vec![0; 128 * 1024];
    let mut total = 0;
    for name in [
        "SimCity_App.package",
        "SimCity_Game.package",
        "SimCity_Graphics.package",
        "SimCityDataEP1.package",
    ] {
        if Instant::now() >= deadline {
            break;
        }
        let path = root.join("SimCityData").join(name);
        let Ok(mut f) = File::open(path) else {
            continue;
        };
        let mut header = [0; 120];
        if f.read_exact(&mut header).is_err() {
            continue;
        }
        // Only the four stock DBPF v3 files above use this layout.
        if &header[..8] != b"DBPF\x03\0\0\0" {
            continue;
        }
        let word = |at: usize| u32::from_le_bytes(header[at..at + 4].try_into().unwrap()) as u64;
        let (offset, size) = (word(64), word(44));
        if offset < 96 || size == 0 {
            continue;
        };
        let Some(end) = offset.checked_add(size) else {
            continue;
        };
        if size > 4 << 20
            || end > f.metadata().map_or(0, |m| m.len())
            || f.seek(SeekFrom::Start(offset)).is_err()
        {
            continue;
        }
        let mut left = size as usize;
        while left > 0 && Instant::now() < deadline {
            let n = left.min(buf.len());
            if f.read_exact(&mut buf[..n]).is_err() {
                break;
            }
            left -= n;
            total += n;
        }
    }
    total
}
