//! [INPUT]: 用户选取、粘贴、拖入的本地文件和 Pi 图片数据。
//! [OUTPUT]: 创建短路径和显示名。编辑消息时恢复附件标签。按可见区域解码缩略图。
//! [POS]: 文件和剪贴板图片在后台准备。提交时才展开标签，目录不递归复制。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md
//!
//! Files and images attached to a message, the way pi's terminal UI does it:
//! the message carries a path and the model reads the file with its tools.
//!
//! - A pasted image is written to `$TMPDIR/pi-clipboard-<id>.<ext>`, exactly
//!   where pi's terminal UI puts it.
//! - A pasted or dropped file gets a temporary link,
//!   `$TMPDIR/pi-gpui-attachments/<id>/<name>`, so the path in the message is
//!   short and stable while the original stays where it is. Windows cannot
//!   make symlinks without extra privileges. Only individual files are copied.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::AppContext as _;

const IMAGE_EXTENSIONS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "tiff"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentKind {
    Image,
    File,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    /// Shown in the message field as `[label]`; unique within the field.
    pub label: String,
    /// What the message sends.
    pub path: PathBuf,
    pub kind: AttachmentKind,
}

/// 输入栏只获取剪贴板内容，图片转码和文件系统操作由会话后台任务执行。
#[derive(Clone)]
pub enum AttachmentBatch {
    Files(Vec<PathBuf>),
    Image {
        label: String,
        image: std::sync::Arc<gpui::Image>,
    },
}

impl AttachmentBatch {
    pub fn prepare(self) -> Result<Vec<Attachment>, ()> {
        match self {
            Self::Files(files) => Ok(files.iter().map(|file| Attachment::prepare(file)).collect()),
            Self::Image { label, image } => {
                let path = save_clipboard_image(&image).map_err(|_| ())?;
                Ok(vec![Attachment {
                    label,
                    path,
                    kind: AttachmentKind::Image,
                }])
            }
        }
    }
}

impl Attachment {
    pub fn prepare(path: &Path) -> Self {
        let kind = if is_image(path) {
            AttachmentKind::Image
        } else {
            AttachmentKind::File
        };
        let label = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let path = link_file(path).unwrap_or_else(|_| path.to_path_buf());
        Self { label, path, kind }
    }

    pub fn token(&self) -> String {
        format!("[{}]", self.label)
    }
}

pub fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            IMAGE_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
        })
}

/// 文件夹保持引用。Windows 无权建链接时也不递归复制目录。
fn link_file(original: &Path) -> std::io::Result<PathBuf> {
    let name = original
        .file_name()
        .ok_or_else(|| std::io::Error::other("the path has no file name"))?;
    let base = std::env::temp_dir().join("pi-gpui-attachments");
    std::fs::create_dir_all(&base)?;
    let directory = base.join(unique_id());
    std::fs::create_dir(&directory)?;
    let link = directory.join(name);
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(original, &link);
    #[cfg(target_os = "windows")]
    let linked = if original.is_dir() {
        std::os::windows::fs::symlink_dir(original, &link)
    } else {
        std::os::windows::fs::symlink_file(original, &link)
            .or_else(|_| std::fs::copy(original, &link).map(drop))
    };
    if let Err(error) = linked {
        // 创建失败时只清理本次的临时文件。原始路径由调用方保留。
        let _ = std::fs::remove_file(&link);
        let _ = std::fs::remove_dir(&directory);
        return Err(error);
    }
    Ok(link)
}

/// Writes a clipboard image where pi's terminal UI writes it. TIFF and BMP
/// (what macOS screenshots often put on the clipboard) become PNG, which
/// every model and pi's `read` tool understand.
fn save_clipboard_image(image: &gpui::Image) -> std::io::Result<PathBuf> {
    use gpui::ImageFormat;
    let extension = match image.format {
        ImageFormat::Png | ImageFormat::Tiff | ImageFormat::Bmp => "png",
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Webp => "webp",
        ImageFormat::Gif => "gif",
        ImageFormat::Svg => "svg",
    };
    let path = std::env::temp_dir().join(format!("pi-clipboard-{}.{extension}", unique_id()));
    match image.format {
        ImageFormat::Tiff | ImageFormat::Bmp => {
            let format = if image.format == ImageFormat::Tiff {
                image::ImageFormat::Tiff
            } else {
                image::ImageFormat::Bmp
            };
            let decoded = image::load_from_memory_with_format(&image.bytes, format)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let file = std::fs::File::create(&path)?;
            decoded
                .write_to(&mut std::io::BufWriter::new(file), image::ImageFormat::Png)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
        }
        _ => std::fs::write(&path, &image.bytes)?,
    }
    Ok(path)
}

/// 支持空格和中英文标点。只比较扩展名的几个字节，避免反复复制整段回复。
pub fn image_paths_in(text: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut search_from = 0;
    while let Some(start) = next_path_start(text, search_from) {
        search_from = start + 1;
        let rest = text[start..].split(['\r', '\n']).next().unwrap_or_default();
        let mut best = None;
        for (index, _) in rest.match_indices('.') {
            let tail = &rest.as_bytes()[index + 1..];
            let Some(extension) = IMAGE_EXTENSIONS.iter().find(|extension| {
                tail.get(..extension.len())
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(extension.as_bytes()))
            }) else {
                continue;
            };
            let end = index + 1 + extension.len();
            let ends_word = rest[end..]
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || "\"').,`，。！？；、：）》】”」".contains(c));
            if ends_word && Path::new(&rest[..end]).is_file() {
                best = Some(end);
            }
        }
        if let Some(end) = best {
            let path = PathBuf::from(&rest[..end]);
            if !found.contains(&path) {
                found.push(path);
            }
            search_from = start + end;
        }
    }
    found
}

/// The next index where an absolute path starts a word: `/…` anywhere, and
/// `C:\…` or `C:/…` on Windows.
fn next_path_start(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    // `from` is 0 or just past an ASCII character, so it is a char boundary.
    let mut previous = text[..from].chars().next_back();
    for (offset, character) in text[from..].char_indices() {
        let index = from + offset;
        let starts_word = previous.is_none_or(|previous| {
            previous.is_whitespace() || "\"'(`：“（《【「，。、".contains(previous)
        });
        previous = Some(character);
        if !starts_word {
            continue;
        }
        if character == '/' {
            return Some(index);
        }
        if character.is_ascii_alphabetic()
            && bytes.get(index + 1) == Some(&b':')
            && matches!(bytes.get(index + 2), Some(b'\\' | b'/'))
        {
            return Some(index);
        }
    }
    None
}

fn unique_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!(
        "{:x}-{:x}-{:x}",
        nanos,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_in_any_language_is_searched_for_paths() {
        // Every character here but the path is longer than one byte.
        assert!(image_paths_in("привет, посмотри 你好 🙂").is_empty());
        let image = std::env::temp_dir().join(format!("pi-gpui-{}.png", unique_id()));
        std::fs::write(&image, "x").unwrap();
        let text = format!("посмотри {} — вот", image.display());
        assert_eq!(image_paths_in(&text), vec![image.clone()]);
        let _ = std::fs::remove_file(&image);
    }

    /// A screenshot copied on a Mac arrives as TIFF.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_tiff_from_the_clipboard_is_saved_as_png() {
        let tiff = std::env::temp_dir().join(format!("pi-gpui-{}.tiff", unique_id()));
        let converted = std::process::Command::new("sips")
            .args([
                "-s",
                "format",
                "tiff",
                "resources/linux/pi-gpui.png",
                "--out",
            ])
            .arg(&tiff)
            .output()
            .unwrap();
        assert!(converted.status.success());
        let image = gpui::Image::from_bytes(gpui::ImageFormat::Tiff, std::fs::read(&tiff).unwrap());
        let saved = save_clipboard_image(&image).unwrap();
        assert_eq!(saved.extension().and_then(|e| e.to_str()), Some("png"));
        let decoded = image::open(&saved).unwrap();
        assert!(decoded.width() > 0 && decoded.height() > 0);
        let _ = std::fs::remove_file(&tiff);
        let _ = std::fs::remove_file(&saved);
    }

    #[test]
    fn links_keep_the_file_name_and_point_at_the_original() {
        let original = std::env::temp_dir().join(format!("pi-gpui-original-{}.txt", unique_id()));
        std::fs::write(&original, "hello").unwrap();
        let file = Attachment::prepare(&original);
        assert_eq!(file.label, original.file_name().unwrap().to_string_lossy());
        assert_eq!(file.kind, AttachmentKind::File);
        let link = file.path;
        assert_ne!(link, original);
        assert_eq!(link.file_name(), original.file_name());
        assert_eq!(std::fs::read_to_string(&link).unwrap(), "hello");
        let display = display_text(&format!("核对 {} 谢谢", link.display()));
        let _ = std::fs::remove_file(&original);
        let _ = std::fs::remove_dir_all(link.parent().unwrap());
        assert_eq!(display, format!("核对 [{}] 谢谢", file.label));
    }

    #[test]
    fn a_folder_attachment_never_copies_the_tree() {
        let folder = std::env::temp_dir().join(format!("iqpi-folder-{}", unique_id()));
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join("示例.txt");
        std::fs::write(&file, "first").unwrap();
        let attachment = Attachment::prepare(&folder);
        std::fs::write(&file, "changed").unwrap();
        let content = std::fs::read_to_string(attachment.path.join("示例.txt")).unwrap();
        if attachment.path != folder {
            assert!(attachment.path.is_symlink());
            #[cfg(windows)]
            std::fs::remove_dir(&attachment.path).unwrap();
            #[cfg(unix)]
            std::fs::remove_file(&attachment.path).unwrap();
            std::fs::remove_dir(attachment.path.parent().unwrap()).unwrap();
        }
        std::fs::remove_file(&file).unwrap();
        std::fs::remove_dir(&folder).unwrap();
        assert_eq!(content, "changed");
    }

    #[test]
    fn labels_keep_punctuation_and_ignore_unrelated_paths() {
        let image = std::env::temp_dir().join("pi-clipboard-abc.png");
        let unrelated = std::env::temp_dir().join("other.png");
        let text = format!("参考{}。原图为{}。", image.display(), unrelated.display());
        assert_eq!(
            display_text(&text),
            format!("参考[Image]。原图为{}。", unrelated.display())
        );
        assert_eq!(attachment_label("pi-gpui-attachments/../file"), None);
    }

    #[test]
    fn editing_restores_distinct_attachments_without_overwriting_literal_labels() {
        let one = std::env::temp_dir().join("pi-clipboard-first.png");
        let two = std::env::temp_dir().join("pi-clipboard-second.png");
        let original = format!("[Image] {}，再看{}。", one.display(), two.display());
        let (mut draft, files) = editable_text(&original);
        assert_eq!(draft, "[Image] [Image 2]，再看[Image 3]。");
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].path, one);
        assert_eq!(files[1].path, two);
        for file in files {
            draft = draft.replacen(&file.token(), &file.path.to_string_lossy(), 1);
        }
        assert_eq!(draft, original);
        assert!(editable_text("[Image] fake.png").1.is_empty());
    }

    #[test]
    fn chinese_punctuation_keeps_an_image_visible() {
        let path = std::env::temp_dir().join(format!("临时 照片-{}.PNG", unique_id()));
        std::fs::write(&path, b"image").unwrap();
        let text = format!("请看：{}，这是原图。", path.display());
        let pictures = image_paths_in(&text);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(pictures, vec![path]);
    }

    #[test]
    fn previews_limit_both_local_and_inline_images() {
        let path = Path::new("resources/linux/pi-gpui.png");
        let bytes = std::fs::read(path).unwrap();
        let data = Picture::Data(std::sync::Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Png,
            bytes,
        )));
        for picture in [Picture::File(path.into()), data] {
            let image = picture.decode_preview().unwrap();
            assert!(
                image.as_bytes(0).unwrap().len()
                    <= (PREVIEW_PIXELS.0 * PREVIEW_PIXELS.1 * 4) as usize
            );
        }
        assert!(
            Picture::File(PathBuf::from("Cargo.toml"))
                .decode_preview()
                .is_err()
        );
    }

    #[test]
    fn finds_existing_image_paths_even_with_spaces() {
        let directory = std::env::temp_dir().join(format!("pi gpui images {}", unique_id()));
        std::fs::create_dir_all(&directory).unwrap();
        let image = directory.join("screen shot.png");
        std::fs::write(&image, b"png").unwrap();
        let text = format!("look at {} and /nope/missing.png, thanks", image.display());
        assert_eq!(image_paths_in(&text), vec![image.clone()]);
        assert!(is_image(&image));
        assert!(!is_image(Path::new("/tmp/notes.txt")));
        let pasted = std::env::temp_dir().join("pi-clipboard-abc.png");
        assert_eq!(
            display_text(&format!("see {} now", pasted.display())),
            "see [Image] now"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// An image shown in the transcript: a file on disk, or bytes that came
/// inline with a message (base64 image blocks).
#[derive(Clone, Hash)]
pub enum Picture {
    File(PathBuf),
    Data(std::sync::Arc<gpui::Image>),
}

const PREVIEW_SOURCE_BYTES: u64 = 64 * 1024 * 1024;
const PREVIEW_PIXELS: (u32, u32) = (480, 320);

/// 多张大图一起出现时，按顺序解码，避免同时分配多张原图的内存。
#[derive(Default)]
struct PreviewQueue(std::sync::Arc<futures::lock::Mutex<()>>);
impl gpui::Global for PreviewQueue {}

struct PreviewState {
    result: Option<Result<std::sync::Arc<gpui::RenderImage>, ()>>,
    _task: gpui::Task<()>,
}

impl PreviewState {
    fn start(picture: Picture, cx: &mut gpui::Context<Self>) -> Self {
        let queue = cx.default_global::<PreviewQueue>().0.clone();
        let job = cx.background_spawn(async move {
            let _guard = queue.lock().await;
            picture.decode_preview()
        });
        let task = cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |state, cx| {
                state.result = Some(result);
                cx.notify();
            })
            .ok();
        });
        cx.on_release(|state, cx| {
            if let Some(Ok(image)) = state.result.take() {
                cx.drop_image(image, None);
            }
        })
        .detach();
        Self {
            result: None,
            _task: task,
        }
    }
}

#[derive(gpui::IntoElement)]
pub(crate) struct PicturePreview(Picture);

impl gpui::RenderOnce for PicturePreview {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        use crate::ui::prelude::*;
        use std::hash::{Hash as _, Hasher as _};

        if let Picture::Data(image) = &self.0
            && image.format == gpui::ImageFormat::Svg
        {
            return gpui::img(image.clone())
                .size_full()
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element();
        }
        // 状态绑定到列表中的预览。离开渲染区后 GPUI 回收任务和纹理。
        let mut key = std::collections::hash_map::DefaultHasher::new();
        self.0.hash(&mut key);
        let state = window.use_keyed_state(("attachment", key.finish()), cx, |_, cx| {
            PreviewState::start(self.0, cx)
        });
        let icon = match &state.read(cx).result {
            Some(Ok(image)) => {
                // 直接使用已经量好的槽位，防止图片固有比例反过来撑高列表。
                let image = image.clone();
                return gpui::canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let dest = gpui::ObjectFit::Contain.get_bounds(bounds, image.size(0));
                        let corners =
                            gpui::Corners::all(gpui::px(9.)).clamp_radii_for_quad_size(dest.size);
                        let _ = window.paint_image(dest, corners, image, 0, false);
                    },
                )
                .size_full()
                .into_any_element();
            }
            Some(Err(())) => IconName::Warning,
            None => IconName::Image,
        };
        h_flex()
            .size_full()
            .justify_center()
            .child(Icon::new(icon).color(Color::Muted))
            .into_any_element()
    }
}

impl Picture {
    pub fn preview(&self) -> PicturePreview {
        PicturePreview(self.clone())
    }

    fn decode_preview(&self) -> Result<std::sync::Arc<gpui::RenderImage>, ()> {
        use crate::ui::raster::{self, Fit};
        let fit = Fit::Thumbnail(PREVIEW_PIXELS.0, PREVIEW_PIXELS.1);
        let pixels = match self {
            Picture::File(path) => {
                let file = std::fs::File::open(path).map_err(|_| ())?;
                let meta = file.metadata().map_err(|_| ())?;
                if !meta.is_file() || meta.len() > PREVIEW_SOURCE_BYTES {
                    return Err(());
                }
                let reader = image::ImageReader::new(std::io::BufReader::new(file))
                    .with_guessed_format()
                    .map_err(|_| ())?;
                raster::decode(reader, fit)
            }
            Picture::Data(image) => {
                if image.bytes.len() as u64 > PREVIEW_SOURCE_BYTES {
                    return Err(());
                }
                let reader = image::ImageReader::new(std::io::Cursor::new(&image.bytes))
                    .with_guessed_format()
                    .map_err(|_| ())?;
                raster::decode(reader, fit)
            }
        };
        pixels
            .map(|decoded| raster::texture(decoded.pixels))
            .map_err(|_| ())
    }

    /// Image blocks of a message or tool result:
    /// `{"type": "image", "data": "<base64>", "mimeType": "image/png"}`.
    pub fn from_content(content: &serde_json::Value) -> Vec<Picture> {
        use base64::Engine as _;
        content
            .as_array()
            .into_iter()
            .flatten()
            .filter(|block| block["type"] == "image")
            .filter_map(|block| {
                let format = gpui::ImageFormat::from_mime_type(block["mimeType"].as_str()?)?;
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(block["data"].as_str()?)
                    .ok()?;
                Some(Picture::Data(std::sync::Arc::new(gpui::Image::from_bytes(
                    format, bytes,
                ))))
            })
            .collect()
    }

    /// Pictures of a user message: inline image blocks, then image files
    /// whose paths appear in its text.
    pub fn of_message(content: &serde_json::Value, text: &str) -> Vec<Picture> {
        let mut pictures = Self::from_content(content);
        pictures.extend(image_paths_in(text).into_iter().map(Picture::File));
        pictures
    }
}

/// 将本程序的临时路径还原为文件标签。保留正文的标点和空格。
pub fn display_text(text: &str) -> String {
    replace_attachment_paths(text, |label, _| label)
}

/// 只还原本应用生成的临时路径。相同文件名使用不同标签，保留原文中的方括号。
pub fn editable_text(text: &str) -> (String, Vec<Attachment>) {
    let mut files: Vec<Attachment> = Vec::new();
    let display = replace_attachment_paths(text, |token, path| {
        let base = &token[1..token.len() - 1];
        let mut label = base.to_string();
        let mut n = 1;
        while files.iter().any(|a| a.label == label) || text.contains(&format!("[{label}]")) {
            n += 1;
            label = format!("{base} {n}");
        }
        let file = Attachment {
            label,
            kind: if is_image(path) {
                AttachmentKind::Image
            } else {
                AttachmentKind::File
            },
            path: path.to_path_buf(),
        };
        let token = file.token();
        files.push(file);
        token
    });
    (display, files)
}

fn replace_attachment_paths(text: &str, mut render: impl FnMut(String, &Path) -> String) -> String {
    let temp = std::env::temp_dir();
    let temp = temp.to_string_lossy();
    let temp = temp.trim_end_matches(std::path::is_separator);
    if temp.is_empty() || !text.contains(temp) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(position) = rest.find(temp) {
        out.push_str(&rest[..position]);
        let original = &rest[position..];
        rest = &rest[position + temp.len()..];
        if let Some(after) = rest.strip_prefix(std::path::is_separator)
            && let Some((label, remaining)) = attachment_label(after)
        {
            let path = Path::new(&original[..original.len() - remaining.len()]);
            out.push_str(&render(label, path));
            rest = remaining;
        } else {
            out.push_str(temp);
        }
    }
    out.push_str(rest);
    out
}

fn attachment_label(path: &str) -> Option<(String, &str)> {
    if let Some(image) = path.strip_prefix("pi-clipboard-") {
        let end = image
            .find(|ch: char| !ch.is_ascii_alphanumeric() && !matches!(ch, '-' | '_' | '.'))
            .unwrap_or(image.len());
        let file = image[..end].trim_end_matches('.');
        if is_image(Path::new(file)) {
            return Some((
                format!("[{}]", t!("attachment-image-label")),
                &image[file.len()..],
            ));
        }
    }
    let (folder, tail) = path.split_once(std::path::is_separator)?;
    if folder != "pi-gpui-attachments" {
        return None;
    }
    let (id, file_and_rest) = tail.split_once(std::path::is_separator)?;
    // 只识别本程序创建的临时目录编号。
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        return None;
    }
    let directory = std::env::temp_dir().join(folder).join(id);
    let name = std::fs::read_dir(directory).ok()?.next()?.ok()?.file_name();
    let name = name.to_string_lossy();
    let remaining = file_and_rest.strip_prefix(name.as_ref())?;
    Some((format!("[{name}]"), remaining))
}
