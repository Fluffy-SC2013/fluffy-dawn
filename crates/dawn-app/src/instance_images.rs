use super::*;
use std::io::{Cursor, Write};

const MAX_IMAGE_BYTES: u64 = 16 << 20;
fn cache_name(name: &str) -> bool {
    name.strip_suffix(".png")
        .is_some_and(|hash| hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()))
}
impl DawnState {
    pub fn instance_image_path(&self, name: &str) -> Option<PathBuf> {
        if !cache_name(name) {
            return None;
        }
        let root = self.data_dir.join("instance-images").canonicalize().ok()?;
        let path = root.join(name).canonicalize().ok()?;
        (path.starts_with(root) && path.is_file()).then_some(path)
    }
    pub fn pick_instance_image(&self) -> Result<Option<String>, String> {
        let title = if self.settings.locale == "en-US" {
            "Choose a custom instance image"
        } else {
            "选择自定义实例图片"
        };
        let Some(path) = rfd::FileDialog::new()
            .set_title(title)
            .add_filter("PNG / JPEG / WebP", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
        else {
            return Ok(None);
        };
        cache_image(&path, &self.data_dir.join("instance-images")).map(Some)
    }
}
/// Normalize to a bounded PNG while retaining the complete image and aspect ratio.
/// Only the normalized cache name is persisted; moving the original has no effect.
fn cache_image(source: &Path, root: &Path) -> Result<String, String> {
    let mut bytes = Vec::new();
    fs::File::open(source)
        .map_err(|e| e.to_string())?
        .take(MAX_IMAGE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err("图片不能超过 16 MB".into());
    }
    let reader = image::ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    if !matches!(
        reader.format(),
        Some(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP)
    ) {
        return Err("请选择 PNG、JPEG 或 WebP 图片".into());
    }
    let (width, height) = reader
        .into_dimensions()
        .map_err(|_| "无法读取图片".to_string())?;
    if width == 0
        || height == 0
        || width > 8192
        || height > 8192
        || u64::from(width) * u64::from(height) > 16_000_000
    {
        return Err("图片尺寸过大，请选择不超过 1600 万像素的图片".into());
    }
    let mut reader = image::ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(128 << 20);
    reader.limits(limits);
    let thumbnail = reader
        .decode()
        .map_err(|_| "无法读取图片".to_string())?
        .resize(512, 512, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    let mut output = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(thumbnail)
        .write_to(&mut output, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let bytes = output.into_inner();
    let name = format!("{:x}.png", Sha256::digest(&bytes));
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let destination = root.join(&name);
    match fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&destination)
    {
        Ok(mut file) => {
            file.write_all(&bytes)
                .and_then(|_| file.sync_all())
                .map_err(|e| e.to_string())?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            if fs::read(&destination).map_err(|e| e.to_string())? != bytes {
                return Err("实例图片缓存校验失败".into());
            }
        }
        Err(e) => return Err(e.to_string()),
    }
    Ok(name)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_image_is_bounded_cached_and_survives_moving_the_source() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/instance-images-20261203")
            .join(format!(
                "{}-{}",
                std::process::id(),
                platform::format::now_ms()
            ));
        fs::create_dir_all(&root).unwrap();
        let source = root.join("source.png");
        image::RgbaImage::from_pixel(80, 40, image::Rgba([12, 34, 56, 255]))
            .save(&source)
            .unwrap();
        let cache = root.join("cache");
        let name = cache_image(&source, &cache).unwrap();
        assert_eq!(cache_image(&source, &cache).unwrap(), name);
        fs::rename(&source, root.join("moved.png")).unwrap();
        let icon = image::open(cache.join(&name)).unwrap().to_rgba8();
        assert_eq!(icon.dimensions(), (512, 256));
        assert_eq!(icon.get_pixel(256, 128).0, [12, 34, 56, 255]);
        assert_eq!(icon.get_pixel(0, 0).0, [12, 34, 56, 255]);
        assert!(!cache_name("../source.png"));
        fs::write(&source, b"not an image").unwrap();
        assert!(cache_image(&source, &cache).is_err());
        fs::write(&source, vec![0; (MAX_IMAGE_BYTES + 1) as usize]).unwrap();
        assert!(cache_image(&source, &cache).is_err());
    }
}
