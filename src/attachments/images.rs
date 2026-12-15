//! [INPUT]: 用户明确选取的图片或剪贴板位图、共享解码器和 Pi 图片格式。
//! [OUTPUT]: 准备有大小上限的图片。原图和发送数据分离，不写入原文件。
//! [POS]: 只在附件后台任务中解码。历史路径和粘贴的普通文字不得触发上传。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use crate::ui::raster::{self, Fit};
use gpui::{Image, ImageFormat};
use std::io::{Cursor, Read};
use std::path::Path;
use std::sync::Arc;

const SOURCE_LIMIT: u64 = 64 * 1024 * 1024;
const MAX_EDGE: u32 = 2560;
const MAX_ENCODED: usize = 4 * 1024 * 1024;
pub(crate) const BATCH_LIMIT: usize = 16 * 1024 * 1024;

pub(super) fn from_file(path: &Path) -> Result<Arc<Image>, ()> {
    let file = std::fs::File::open(path).map_err(|_| ())?;
    let meta = file.metadata().map_err(|_| ())?;
    if !meta.is_file() || meta.len() > SOURCE_LIMIT {
        return Err(());
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.take(SOURCE_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ())?;
    prepare(&bytes, false)
}

pub(super) fn from_clipboard(image: &Image) -> Result<Arc<Image>, ()> {
    prepare(
        &image.bytes,
        image.format == ImageFormat::Bmp && !image.bytes.starts_with(b"BM"),
    )
}

fn prepare(bytes: &[u8], dib: bool) -> Result<Arc<Image>, ()> {
    if bytes.is_empty() || bytes.len() as u64 > SOURCE_LIMIT {
        return Err(());
    }
    let fit = Fit::Thumbnail(MAX_EDGE, MAX_EDGE);
    let (decoded, original) = if dib {
        // CF_DIB 和 CF_DIBV5 从位图信息头开始，没有 BMP 的 14 字节文件头。
        let decoder = image::codecs::bmp::BmpDecoder::new_without_file_header(Cursor::new(bytes))
            .map_err(|_| ())?;
        (raster::decode_pixels(decoder, fit), None)
    } else {
        let reader = image::ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|_| ())?;
        let format = match reader.format() {
            Some(image::ImageFormat::Png) => Some(ImageFormat::Png),
            Some(image::ImageFormat::Jpeg) => Some(ImageFormat::Jpeg),
            Some(image::ImageFormat::WebP) => Some(ImageFormat::Webp),
            Some(image::ImageFormat::Gif) => Some(ImageFormat::Gif),
            Some(image::ImageFormat::Bmp | image::ImageFormat::Tiff) => None,
            _ => return Err(()),
        };
        (raster::decode(reader, fit), format)
    };
    let decoded = decoded.map_err(|_| ())?;
    if let Some(format) = original
        && bytes.len() <= MAX_ENCODED
        && decoded.source == decoded.pixels.dimensions()
    {
        return Ok(Arc::new(Image::from_bytes(format, bytes.to_vec())));
    }
    let image = image::DynamicImage::ImageRgba8(decoded.pixels);
    let mut data = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut data), image::ImageFormat::Png)
        .map_err(|_| ())?;
    let format = if data.len() <= MAX_ENCODED {
        ImageFormat::Png
    } else {
        data.clear();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, 88)
            .encode_image(&image.into_rgb8())
            .map_err(|_| ())?;
        if data.len() > MAX_ENCODED {
            return Err(());
        }
        ImageFormat::Jpeg
    };
    Ok(Arc::new(Image::from_bytes(format, data)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_dib_is_an_upright_png_with_correct_channels() {
        let mut pixels = image::RgbImage::new(3, 2);
        pixels.put_pixel(0, 0, image::Rgb([220, 175, 30]));
        pixels.put_pixel(2, 1, image::Rgb([12, 42, 155]));
        let mut bmp = Cursor::new(Vec::new());
        pixels.write_to(&mut bmp, image::ImageFormat::Bmp).unwrap();
        for start in [0, 14] {
            let raw = Image::from_bytes(ImageFormat::Bmp, bmp.get_ref()[start..].to_vec());
            let prepared = from_clipboard(&raw).unwrap();
            assert_eq!(prepared.format, ImageFormat::Png);
            assert_eq!(
                image::load_from_memory(&prepared.bytes)
                    .unwrap()
                    .into_rgb8(),
                pixels
            );
        }
    }

    #[test]
    fn invalid_image_data_is_not_sent_and_large_bitmaps_are_rejected() {
        assert!(prepare(b"not an image", false).is_err());
        let mut dib = [0u8; 40];
        dib[..4].copy_from_slice(&40u32.to_le_bytes());
        dib[4..8].copy_from_slice(&9000u32.to_le_bytes());
        dib[8..12].copy_from_slice(&9000u32.to_le_bytes());
        dib[12] = 1;
        dib[14] = 24;
        assert!(prepare(&dib, true).is_err());
    }
}
