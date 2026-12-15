//! [INPUT]: 用户粘贴动作和输入框允许的内容类型。
//! [OUTPUT]: 返回文字、文件或图片。Windows 剪贴板忙时允许短暂重试。
//! [POS]: 文件优先于缩略图。位图只复制字节，交给附件后台任务解码。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::PathBuf;

pub(crate) enum Content {
    Text(String),
    Files(Vec<PathBuf>),
    Image(gpui::Image),
}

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
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, IsClipboardFormatAvailable,
        OpenClipboard, RegisterClipboardFormatW,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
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

    #[cfg(test)]
    mod tests {
        use super::text;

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
    }
}
