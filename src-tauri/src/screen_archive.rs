//! Local records of completed screen uploads. This is not hardware readback.
use crate::{
    safety::DeviceIdentity,
    screen::{prepare_frames, ScreenTransform},
    Result,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedScreenImage {
    pub version: u8,
    pub device: DeviceIdentity,
    pub slot: u8,
    pub name: String,
    pub frame_delay: u8,
    pub transform: ScreenTransform,
    pub uploaded_at: u64,
    pub bytes: Vec<u8>,
    pub thumbnail_png: Vec<u8>,
}
#[derive(Serialize)]
pub struct ScreenImageSummary {
    pub slot: u8,
    pub name: String,
    pub uploaded_at: u64,
    pub thumbnail_png: Vec<u8>,
}
fn slot_path(root: &Path, device: &DeviceIdentity, slot: u8) -> Result<PathBuf> {
    if slot > 1 {
        return Err("Ranura de pantalla inválida.".into());
    }
    Ok(root
        .join(device.storage_key()?)
        .join(if slot == 0 { "image.json" } else { "gif.json" }))
}
impl SavedScreenImage {
    pub fn prepare(
        device: DeviceIdentity,
        name: &str,
        bytes: Vec<u8>,
        frame_delay: u8,
        transform: ScreenTransform,
    ) -> Result<Self> {
        if frame_delay == 0 {
            return Err("Ranura o intervalo de pantalla inválido.".into());
        }
        let frames = prepare_frames(&bytes, transform)?;
        let slot = if frames.len() > 1 { 1 } else { 0 };
        let mut thumbnail = Cursor::new(Vec::new());
        frames[0]
            .write_to(&mut thumbnail, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        Ok(Self {
            version: 1,
            device,
            slot,
            name: name.chars().take(255).collect(),
            frame_delay,
            transform,
            uploaded_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs(),
            bytes,
            thumbnail_png: thumbnail.into_inner(),
        })
    }
    fn validate(&self, device: &DeviceIdentity, slot: u8) -> Result<()> {
        if self.version != 1
            || self.device != *device
            || self.slot != slot
            || self.bytes.len() > 5 * 1024 * 1024
            || self.thumbnail_png.len() > 128 * 128 * 4 + 4096
        {
            return Err("La copia de pantalla no corresponde a este teclado o ranura.".into());
        }
        self.transform.validate()
    }
    /// Called only after the USB transfer completes. An atomic replacement keeps
    /// the last successful record intact if writing the new record fails.
    pub fn save(&self, root: &Path) -> Result<()> {
        self.validate(&self.device, self.slot)?;
        let path = slot_path(root, &self.device, self.slot)?;
        let dir = path.parent().ok_or("Ruta de pantalla inválida.")?;
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(dir).map_err(|e| e.to_string())?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let result = (|| -> Result<()> {
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temp).map_err(|e| e.to_string())?;
            serde_json::to_writer(&mut file, self).map_err(|e| e.to_string())?;
            file.flush().map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            // rename replaces an existing file on Unix and Windows.
            fs::rename(&temp, &path).map_err(|e| e.to_string())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }
}
pub fn read_image(
    root: &Path,
    device: &DeviceIdentity,
    slot: u8,
) -> Result<Option<SavedScreenImage>> {
    let path = slot_path(root, device, slot)?;
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    if file.metadata().map_err(|e| e.to_string())?.len() > 24 * 1024 * 1024 {
        return Err("La copia de pantalla supera el tamaño permitido.".into());
    }
    let image: SavedScreenImage = serde_json::from_reader(file).map_err(|e| e.to_string())?;
    image.validate(device, slot)?;
    Ok(Some(image))
}
pub fn list_images(root: &Path, device: &DeviceIdentity) -> Result<Vec<ScreenImageSummary>> {
    let mut result = Vec::new();
    for slot in 0..2 {
        if let Some(image) = read_image(root, device, slot)? {
            result.push(ScreenImageSummary {
                slot,
                name: image.name,
                uploaded_at: image.uploaded_at,
                thumbnail_png: image.thumbnail_png,
            });
        }
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Protocol;
    fn device(serial: &str) -> DeviceIdentity {
        DeviceIdentity::new(
            "x85-pro",
            "3151:4015".into(),
            1724,
            Protocol::Yc3121,
            "/dev/hidraw7",
            Some(serial),
        )
    }
    fn record(device: DeviceIdentity, slot: u8, color: u8) -> SavedScreenImage {
        let mut data = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            8,
            8,
            image::Rgb([color, 0, 0]),
        ))
        .write_to(&mut data, image::ImageFormat::Png)
        .unwrap();
        if slot == 1 {
            data = Cursor::new(Vec::new());
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut data);
            let frames = [color, color / 2].map(|c| {
                image::Frame::new(image::RgbaImage::from_pixel(
                    8,
                    8,
                    image::Rgba([c, 0, 0, 255]),
                ))
            });
            encoder.encode_frames(frames).unwrap();
        }
        SavedScreenImage::prepare(
            device,
            "photo.png",
            data.into_inner(),
            50,
            ScreenTransform::default(),
        )
        .unwrap()
    }
    #[test]
    fn completed_uploads_are_separate_per_device_and_slot_and_survive_reopen() {
        let dir = std::env::temp_dir().join(format!("zerokey-screen-test-{}", std::process::id()));
        let a = device("a");
        let b = device("b");
        let first = record(a.clone(), 0, 255);
        first.save(&dir).unwrap();
        record(a.clone(), 1, 100).save(&dir).unwrap();
        record(b.clone(), 0, 50).save(&dir).unwrap();
        assert_eq!(list_images(&dir, &a).unwrap().len(), 2);
        assert_eq!(list_images(&dir, &b).unwrap().len(), 1);
        assert_eq!(read_image(&dir, &a, 0).unwrap().unwrap().bytes, first.bytes);
        assert!(read_image(&dir, &b, 1).unwrap().is_none());
        assert!(read_image(&dir, &a, 2).is_err());
        let replacement = record(a.clone(), 0, 200);
        replacement.save(&dir).unwrap();
        assert_eq!(
            read_image(&dir, &a, 0).unwrap().unwrap().bytes,
            replacement.bytes
        );
        assert_eq!(list_images(&dir, &a).unwrap().len(), 2);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(slot_path(&dir, &a, 0).unwrap())
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
        fs::write(
            slot_path(&dir, &a, 0).unwrap(),
            serde_json::to_vec(&record(b, 0, 0)).unwrap(),
        )
        .unwrap();
        assert!(read_image(&dir, &a, 0).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
