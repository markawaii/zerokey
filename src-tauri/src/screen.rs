//! Shared image placement for every frame sent to the keyboard screen.
use crate::Result;
use image::{AnimationDecoder, DynamicImage, ImageDecoder, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScreenTransform {
    pub scale: f64,
    pub offset_x: f64,
    pub offset_y: f64,
}
impl Default for ScreenTransform {
    fn default() -> Self {
        Self {
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
        }
    }
}
impl ScreenTransform {
    pub fn validate(&self) -> Result<()> {
        if !self.scale.is_finite()
            || !(0.25..=4.0).contains(&self.scale)
            || !self.offset_x.is_finite()
            || !(-100.0..=100.0).contains(&self.offset_x)
            || !self.offset_y.is_finite()
            || !(-100.0..=100.0).contains(&self.offset_y)
        {
            return Err(
                "Ajuste de imagen inválido: tamaño entre 25 y 400 %, posición entre −100 y 100 %."
                    .into(),
            );
        }
        Ok(())
    }
    /// Fit inside a black 128px square, then scale around its center and move
    /// by a percentage of the canvas. Out-of-bounds pixels are clipped.
    pub fn apply(&self, image: &DynamicImage) -> Result<DynamicImage> {
        self.validate()?;
        if image.width() == 0 || image.height() == 0 {
            return Err("La imagen está vacía.".into());
        }
        let factor = 128.0 / f64::from(image.width().max(image.height())) * self.scale;
        let width = (f64::from(image.width()) * factor).round().max(1.0) as u32;
        let height = (f64::from(image.height()) * factor).round().max(1.0) as u32;
        let resized = image
            .resize_exact(width, height, image::imageops::FilterType::Triangle)
            .to_rgba8();
        let x = ((128.0 - f64::from(width)) / 2.0 + self.offset_x * 1.28).round() as i64;
        let y = ((128.0 - f64::from(height)) / 2.0 + self.offset_y * 1.28).round() as i64;
        let mut canvas = RgbaImage::from_pixel(128, 128, Rgba([0, 0, 0, 255]));
        image::imageops::overlay(&mut canvas, &resized, x, y);
        Ok(DynamicImage::ImageRgba8(canvas))
    }
}

/// Decode and frame every image before starting a USB transfer.
pub fn prepare_frames(bytes: &[u8], transform: ScreenTransform) -> Result<Vec<DynamicImage>> {
    transform.validate()?;
    if bytes.len() > 5 * 1024 * 1024 {
        return Err("El archivo supera 5 MB.".into());
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    limits.max_alloc = Some(64 * 1024 * 1024);
    let frames: Vec<DynamicImage> = if bytes.starts_with(b"GIF8") {
        let mut decoder =
            image::codecs::gif::GifDecoder::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
        decoder.set_limits(limits).map_err(|e| e.to_string())?;
        let frames = decoder
            .into_frames()
            .take(21)
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        if frames.len() > 20 {
            return Err("El GIF supera 20 fotogramas. Recórtalo antes de enviarlo".into());
        }
        frames
            .into_iter()
            .map(|frame| DynamicImage::ImageRgba8(frame.into_buffer()))
            .collect()
    } else {
        let mut reader = image::ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| e.to_string())?;
        reader.limits(limits);
        vec![reader.decode().map_err(|e| e.to_string())?]
    };
    if frames.is_empty() {
        return Err("La imagen no contiene fotogramas".into());
    }
    frames.iter().map(|frame| transform.apply(frame)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn solid(width: u32, height: u32) -> DynamicImage {
        DynamicImage::ImageRgba8(RgbaImage::from_pixel(width, height, Rgba([255, 0, 0, 255])))
    }
    #[test]
    fn contains_non_square_images_without_stretching() {
        let canvas = ScreenTransform::default()
            .apply(&solid(256, 128))
            .unwrap()
            .to_rgba8();
        assert_eq!(canvas.dimensions(), (128, 128));
        assert_eq!(canvas.get_pixel(64, 31).0, [0, 0, 0, 255]);
        assert_eq!(canvas.get_pixel(64, 32).0, [255, 0, 0, 255]);
        assert_eq!(canvas.get_pixel(64, 95).0, [255, 0, 0, 255]);
        assert_eq!(canvas.get_pixel(64, 96).0, [0, 0, 0, 255]);
    }
    #[test]
    fn scales_moves_and_clips_on_a_fixed_canvas() {
        let transform = ScreenTransform {
            scale: 0.5,
            offset_x: 25.0,
            offset_y: -25.0,
        };
        let canvas = transform.apply(&solid(128, 128)).unwrap().to_rgba8();
        assert_eq!(canvas.get_pixel(63, 0).0, [0, 0, 0, 255]);
        assert_eq!(canvas.get_pixel(64, 0).0, [255, 0, 0, 255]);
        assert_eq!(canvas.get_pixel(127, 63).0, [255, 0, 0, 255]);
        assert_eq!(canvas.get_pixel(127, 64).0, [0, 0, 0, 255]);
        let outside = ScreenTransform {
            offset_x: 100.0,
            ..Default::default()
        }
        .apply(&solid(128, 128))
        .unwrap()
        .to_rgba8();
        assert!(outside.pixels().all(|p| p.0 == [0, 0, 0, 255]));
    }
    #[test]
    fn zoom_crops_and_transparency_uses_black() {
        let mut image = RgbaImage::from_pixel(128, 128, Rgba([0, 0, 255, 255]));
        for y in 32..96 {
            for x in 32..96 {
                image.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            }
        }
        let zoomed = ScreenTransform {
            scale: 4.0,
            ..Default::default()
        }
        .apply(&DynamicImage::ImageRgba8(image))
        .unwrap()
        .to_rgba8();
        assert!(zoomed.pixels().all(|p| p.0 == [255, 0, 0, 255]));
        let transparent =
            DynamicImage::ImageRgba8(RgbaImage::from_pixel(128, 128, Rgba([255, 255, 255, 0])));
        let black = ScreenTransform::default()
            .apply(&transparent)
            .unwrap()
            .to_rgba8();
        assert!(black.pixels().all(|p| p.0 == [0, 0, 0, 255]));
    }
    #[test]
    fn animated_gif_keeps_all_frames_and_the_same_placement() {
        let mut bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
            let frames = [[255, 0, 0, 255], [0, 0, 255, 255]]
                .map(|color| image::Frame::new(RgbaImage::from_pixel(64, 32, Rgba(color))));
            encoder.encode_frames(frames).unwrap();
        }
        let frames = prepare_frames(
            &bytes,
            ScreenTransform {
                scale: 0.5,
                offset_x: 25.0,
                offset_y: 0.0,
            },
        )
        .unwrap();
        assert_eq!(frames.len(), 2);
        for (frame, color) in frames.iter().zip([[255, 0, 0, 255], [0, 0, 255, 255]]) {
            let canvas = frame.to_rgba8();
            assert_eq!(canvas.get_pixel(64, 48).0, color);
            assert_eq!(canvas.get_pixel(127, 79).0, color);
            assert_eq!(canvas.get_pixel(63, 48).0, [0, 0, 0, 255]);
            assert_eq!(canvas.get_pixel(64, 80).0, [0, 0, 0, 255]);
        }
    }

    #[test]
    fn rejects_invalid_geometry_before_sending() {
        for scale in [0.0, 4.1, f64::NAN, f64::INFINITY] {
            assert!(ScreenTransform {
                scale,
                ..Default::default()
            }
            .validate()
            .is_err());
        }
        assert!(ScreenTransform {
            offset_x: 101.0,
            ..Default::default()
        }
        .validate()
        .is_err());
        assert!(ScreenTransform {
            offset_y: f64::NEG_INFINITY,
            ..Default::default()
        }
        .validate()
        .is_err());
    }
}
