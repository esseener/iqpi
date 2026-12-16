//! [INPUT]: 用户粘贴或复制图片的动作、PNG 字节与操作系统剪贴板。
//! [OUTPUT]: 读取文字/文件/图片，以及跨平台写入图片（Windows 同时写入 PNG 与 CF_DIB）。
//! [POS]: 文件优先于缩略图。写入失败返回明确错误给轻量提示，避免静默失败。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::PathBuf;

pub(crate) enum Content {
    Text(String),
    Files(Vec<PathBuf>),
    Image(gpui::Image),
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn write_image(png_bytes: &[u8], cx: &mut gpui::App) -> Result<(), String> {
    let image = gpui::Image::from_bytes(gpui::ImageFormat::Png, png_bytes.to_vec());
    cx.write_to_clipboard(gpui::ClipboardItem::new(gpui::ClipboardEntry::Image(image)));
    Ok(())
}

#[cfg(target_os = "windows")]
pub(crate) use native::write_image;

#[cfg(not(target_os = "windows"))]
pub(crate) fn read(attachments: bool, cx: &gpui::App) -> Option<Content> {
    if attachments {
        let files = super::clipboard_file_paths();
        if !files.is_empty() {
            return Some(Content::Files(files));
        }
    }
    let item = cx.read_from_clipboard()?;
    let text = item.text();
    if attachments
        && let Some(image) = item.into_entries().find_map(|entry| match entry {
            gpui::ClipboardEntry::Image(image) => Some(image),
            _ => None,
        })
    {
        return Some(Content::Image(image));
    }
    text.map(Content::Text)
}

#[cfg(target_os = "windows")]
pub(crate) use native::{read, sequence};

#[cfg(target_os = "windows")]
mod native {
    use super::*;
    use gpui::{Image, ImageFormat};
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
        IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{
        GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
    };
    use windows::Win32::System::Ole::{CF_DIB, CF_DIBV5, CF_HDROP, CF_UNICODETEXT};
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
    use windows::core::w;

    struct Clipboard;
    impl Drop for Clipboard {
        fn drop(&mut self) {
            // SAFETY: 只在本线程成功打开后构造此守卫。
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }

    pub(crate) fn sequence() -> u32 {
        // SAFETY: 只读系统提供的剪贴板版本号。
        unsafe { GetClipboardSequenceNumber() }
    }

    impl Clipboard {
        fn files(&self) -> Option<Content> {
            // SAFETY: CF_HDROP 的句柄在守卫释放前有效。先查询每条路径长度。
            unsafe {
                let data = GetClipboardData(CF_HDROP.0.into()).ok()?;
                let hdrop = HDROP(data.0);
                let mut paths = Vec::new();
                for index in 0..DragQueryFileW(hdrop, u32::MAX, None) {
                    let len = DragQueryFileW(hdrop, index, None) as usize;
                    if len == 0 || len > 32_767 {
                        continue;
                    }
                    let mut path = vec![0; len + 1];
                    if DragQueryFileW(hdrop, index, Some(&mut path)) as usize == len {
                        paths.push(std::ffi::OsString::from_wide(&path[..len]).into());
                    }
                }
                (!paths.is_empty()).then_some(Content::Files(paths))
            }
        }

        fn bytes(&self, format: u32) -> Option<Vec<u8>> {
            // SAFETY: 只接受以 HGLOBAL 表示的格式。拷贝不越过分配大小，
            // 释放借用后再解锁，内存所有权始终属于系统。
            unsafe {
                if format == 0 || IsClipboardFormatAvailable(format).is_err() {
                    return None;
                }
                let data = HGLOBAL(GetClipboardData(format).ok()?.0);
                let size = GlobalSize(data);
                if size == 0 || size > 64 * 1024 * 1024 {
                    return None;
                }
                let src = GlobalLock(data).cast::<u8>();
                if src.is_null() {
                    return None;
                }
                let bytes = std::slice::from_raw_parts(src, size).to_vec();
                let _ = GlobalUnlock(data);
                Some(bytes)
            }
        }
    }

    fn text(bytes: &[u8]) -> Option<String> {
        // 遇到首个 NUL 就停。拒绝没有终止符的损坏数据。
        let mut words = Vec::new();
        for pair in bytes.chunks_exact(2) {
            let word = u16::from_le_bytes([pair[0], pair[1]]);
            if word == 0 {
                return (!words.is_empty()).then(|| String::from_utf16_lossy(&words));
            }
            words.push(word);
        }
        None
    }

    pub(crate) fn read(attachments: bool) -> Result<Option<Content>, ()> {
        // SAFETY: 不需要所有者窗口。守卫覆盖所有返回分支。
        unsafe { OpenClipboard(None).map_err(|_| ())? };
        let clip = Clipboard;
        if attachments {
            if let Some(files) = clip.files() {
                return Ok(Some(files));
            }
            for (name, format) in [
                (w!("PNG"), ImageFormat::Png),
                (w!("image/png"), ImageFormat::Png),
                (w!("JFIF"), ImageFormat::Jpeg),
                (w!("GIF"), ImageFormat::Gif),
                (w!("image/webp"), ImageFormat::Webp),
            ] {
                // SAFETY: 格式名均为静态且以 NUL 结尾的宽字符串。
                if let Some(data) = clip.bytes(unsafe { RegisterClipboardFormatW(name) }) {
                    return Ok(Some(Content::Image(Image::from_bytes(format, data))));
                }
            }
        }
        if let Some(bytes) = clip.bytes(CF_UNICODETEXT.0.into())
            && let Some(text) = text(&bytes)
        {
            return Ok(Some(Content::Text(text)));
        }
        if attachments
            && let Some(data) = clip
                .bytes(CF_DIBV5.0.into())
                .or_else(|| clip.bytes(CF_DIB.0.into()))
        {
            return Ok(Some(Content::Image(Image::from_bytes(
                ImageFormat::Bmp,
                data,
            ))));
        }
        Ok(None)
    }

    pub(crate) fn encode_dib(rgba: &image::RgbaImage) -> Vec<u8> {
        let (w, h) = rgba.dimensions();
        let pixel_bytes = w as usize * h as usize * 4;
        let mut out = Vec::with_capacity(40 + pixel_bytes);
        out.extend_from_slice(&40u32.to_le_bytes()); // biSize
        out.extend_from_slice(&(w as i32).to_le_bytes()); // biWidth
        out.extend_from_slice(&(h as i32).to_le_bytes()); // biHeight (正值表示自底向上 DIB)
        out.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
        out.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
        out.extend_from_slice(&0u32.to_le_bytes()); // biCompression = BI_RGB
        out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes()); // biSizeImage
        out.extend_from_slice(&[0u8; 16]);
        for y in (0..h).rev() {
            for x in 0..w {
                let [r, g, b, a] = rgba.get_pixel(x, y).0;
                // 旧版仅认 CF_DIB 的应用常忽略 Alpha；半透明像素预叠白底防黑块。
                let flatten = |ch: u8| {
                    if a == 255 {
                        ch
                    } else {
                        ((u16::from(ch) * u16::from(a) + 255 * u16::from(255 - a) + 127) / 255)
                            as u8
                    }
                };
                out.extend_from_slice(&[flatten(b), flatten(g), flatten(r), a]);
            }
        }
        out
    }

    fn set_hglobal(format: u32, bytes: &[u8]) -> Result<(), String> {
        // SAFETY: 分配可移动全局内存供剪贴板接管，失败时立即归还系统释放。
        unsafe {
            let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes.len())
                .map_err(|e| format!("GlobalAlloc failed: {e}"))?;
            let ptr = GlobalLock(hmem).cast::<u8>();
            if ptr.is_null() {
                let _ = GlobalFree(Some(hmem));
                return Err("GlobalLock returned null".into());
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let _ = GlobalUnlock(hmem);
            if let Err(err) = SetClipboardData(format, Some(HANDLE(hmem.0))) {
                let _ = GlobalFree(Some(hmem));
                return Err(format!("SetClipboardData failed: {err}"));
            }
        }
        Ok(())
    }

    pub(crate) fn write_image(png_bytes: &[u8], _cx: &mut gpui::App) -> Result<(), String> {
        let rgba = image::load_from_memory(png_bytes)
            .map_err(|e| format!("decode image: {e}"))?
            .to_rgba8();
        let dib = encode_dib(&rgba);
        for attempt in 0..3 {
            // SAFETY: 打开系统剪贴板，成功后由 Clipboard Drop 守护关闭。
            if unsafe { OpenClipboard(None) }.is_ok() {
                let _clip = Clipboard;
                unsafe {
                    EmptyClipboard().map_err(|e| format!("EmptyClipboard failed: {e}"))?;
                }
                let png_fmt = unsafe { RegisterClipboardFormatW(w!("PNG")) };
                if png_fmt != 0 {
                    set_hglobal(png_fmt, png_bytes)?;
                }
                set_hglobal(CF_DIB.0.into(), &dib)?;
                return Ok(());
            }
            if attempt < 2 {
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        }
        Err("clipboard busy".into())
    }

    #[cfg(test)]
    mod tests {
        use super::{encode_dib, text};

        #[test]
        fn windows_text_is_bounded_and_keeps_non_bmp_characters() {
            let bytes: Vec<_> = "你好🌧\r\nA\0tail"
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect();
            assert_eq!(text(&bytes).as_deref(), Some("你好🌧\r\nA"));
            assert_eq!(text(&bytes[..5]), None);
            assert_eq!(text(&[0, 0]), None);
        }

        #[test]
        fn dib_encoder_writes_bottom_up_bgra_pixels() {
            let mut img = image::RgbaImage::new(2, 2);
            img.put_pixel(0, 0, image::Rgba([255, 10, 20, 255]));
            img.put_pixel(1, 0, image::Rgba([0, 255, 0, 255]));
            img.put_pixel(0, 1, image::Rgba([10, 20, 30, 255]));
            img.put_pixel(1, 1, image::Rgba([100, 100, 100, 0]));
            let dib = encode_dib(&img);
            assert_eq!(dib.len(), 40 + 16);
            assert_eq!(u32::from_le_bytes(dib[0..4].try_into().unwrap()), 40);
            assert_eq!(i32::from_le_bytes(dib[4..8].try_into().unwrap()), 2);
            assert_eq!(i32::from_le_bytes(dib[8..12].try_into().unwrap()), 2);
            // 自底向上：第一组像素应为原图第 1 行。
            assert_eq!(&dib[40..44], &[30, 20, 10, 255]);
            assert_eq!(&dib[44..48], &[255, 255, 255, 0]);
            assert_eq!(&dib[48..52], &[20, 10, 255, 255]);
            assert_eq!(&dib[52..56], &[0, 255, 0, 255]);
        }
    }
}
