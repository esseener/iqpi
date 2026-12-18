//! [INPUT]: Markdown 图片目标、裸 URL / 本地路径、代理 curl 配置与像素缩放解码器。
//! [OUTPUT]: 后台拉取并按条目与字节双重预算缓存图片，提供 `trim_background` 后台缩减、InlineMediaCard、remove_cached_remote 与增量更新追踪。
//! [POS]: 对话富媒体基础设施，兼顾轻量化内存上限并协同 lightbox、toast、selectable 和 ChatView 工作。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

static TMP_CACHE_SEQ: AtomicU64 = AtomicU64::new(0);

use base64::Engine as _;
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, Global, MouseButton, RenderImage,
    SharedString, Window, canvas, div, px,
};
use image::{DynamicImage, ImageDecoder, ImageFormat as ImgFmt, ImageReader};

use super::lightbox::{self, LightboxItem};
use super::prelude::*;
use super::raster::{self, Fit};
use super::toast;

const MAX_LOCAL_BYTES: u64 = 20 * 1024 * 1024;
const MAX_REMOTE_BYTES: usize = 16 * 1024 * 1024;
const MAX_CACHE_ENTRIES: usize = 32;
const MAX_CACHE_BYTES: usize = 24 * 1024 * 1024;
const BACKGROUND_CACHE_ENTRIES: usize = 6;
const BACKGROUND_CACHE_BYTES: usize = 8 * 1024 * 1024;
const MAX_BARE_MEDIA_PER_ROW: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MediaSource {
    Local(PathBuf),
    Remote(SharedString),
    Inline {
        format: gpui::ImageFormat,
        bytes: Arc<[u8]>,
    },
}

impl MediaSource {
    pub fn label(&self) -> String {
        match self {
            MediaSource::Local(path) => path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string()),
            MediaSource::Remote(url) => {
                let without_q = url.split(['?', '#']).next().unwrap_or(url.as_ref());
                without_q
                    .rsplit('/')
                    .find(|s| !s.is_empty())
                    .filter(|s| s.contains('.'))
                    .unwrap_or("image")
                    .to_string()
            }
            MediaSource::Inline { format, .. } => {
                let ext = match format {
                    gpui::ImageFormat::Png => "png",
                    gpui::ImageFormat::Jpeg => "jpg",
                    gpui::ImageFormat::Webp => "webp",
                    gpui::ImageFormat::Gif => "gif",
                    gpui::ImageFormat::Bmp => "bmp",
                    gpui::ImageFormat::Tiff => "tiff",
                    gpui::ImageFormat::Svg => "svg",
                };
                format!("image.{ext}")
            }
        }
    }

    pub fn is_svg_hint(&self) -> bool {
        match self {
            MediaSource::Local(p) => p
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("svg")),
            MediaSource::Remote(u) => extension_of(u).is_some_and(|e| e == "svg"),
            MediaSource::Inline { format, .. } => *format == gpui::ImageFormat::Svg,
        }
    }

    pub async fn load_raw_bytes(&self) -> Result<Vec<u8>, String> {
        match self {
            MediaSource::Local(path) => {
                let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
                if !meta.is_file() {
                    return Err("not a file".into());
                }
                if meta.len() > MAX_LOCAL_BYTES {
                    return Err("image file exceeds 20 MiB limit".into());
                }
                std::fs::read(path).map_err(|e| e.to_string())
            }
            MediaSource::Inline { bytes, .. } => Ok(bytes.to_vec()),
            MediaSource::Remote(url) => fetch_remote_bytes(url.as_ref()),
        }
    }
}

fn extension_of(target: &str) -> Option<String> {
    let clean = target.split(['?', '#']).next().unwrap_or(target).trim();
    let tail = clean.rsplit(['/', '\\']).next()?;
    let (_, ext) = tail.rsplit_once('.')?;
    (!ext.is_empty() && ext.len() <= 8).then(|| ext.to_ascii_lowercase())
}

pub fn is_image_extension(target: &str) -> bool {
    matches!(
        extension_of(target).as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg")
    )
}

pub fn parse_data_image_uri(url: &str) -> Option<(gpui::ImageFormat, Vec<u8>)> {
    let rest = url.trim().strip_prefix("data:")?;
    let (meta, payload) = rest.split_once(',')?;
    let meta_lower = meta.to_ascii_lowercase();
    if !meta_lower.ends_with(";base64") {
        return None;
    }
    let mime = meta_lower.strip_suffix(";base64")?.trim();
    let format = match mime {
        "image/png" => gpui::ImageFormat::Png,
        "image/jpeg" | "image/jpg" => gpui::ImageFormat::Jpeg,
        "image/webp" => gpui::ImageFormat::Webp,
        "image/gif" => gpui::ImageFormat::Gif,
        "image/bmp" => gpui::ImageFormat::Bmp,
        "image/svg+xml" => gpui::ImageFormat::Svg,
        _ => return None,
    };
    let clean: String = payload
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    if clean.len() > MAX_REMOTE_BYTES * 4 / 3 + 16 {
        return None;
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(clean.as_bytes())
        .ok()?;
    (!bytes.is_empty() && bytes.len() <= MAX_REMOTE_BYTES).then_some((format, bytes))
}

pub fn resolve_media_source(url: &str, base: Option<&Path>) -> Option<MediaSource> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((format, bytes)) = parse_data_image_uri(trimmed) {
        return Some(MediaSource::Inline {
            format,
            bytes: Arc::from(bytes),
        });
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Some(MediaSource::Remote(SharedString::from(trimmed.to_string())));
    }
    crate::selectable::resolve_file_link(trimmed, base)
        .filter(|path| path.is_file())
        .map(MediaSource::Local)
}

fn contains_image_hint(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".svg"]
        .iter()
        .any(|ext| lower.contains(ext))
}

/// 快速判断消息正文是否可能包含 Markdown 图片、data URI 或裸图片链接/路径，供对话行失效重排过滤使用。
pub fn may_contain_media(text: &str) -> bool {
    text.contains("![") || text.contains("data:image/") || contains_image_hint(text)
}

/// 匹配已解析的本地图片路径与消息原始文本（兼容相对路径、正斜杠、`file://` 与百分号编码文件名）。
pub fn local_path_matches_text(path: &Path, text: &str) -> bool {
    let raw = path.to_string_lossy();
    if !raw.is_empty() && text.contains(raw.as_ref()) {
        return true;
    }
    if raw.contains('\\') && text.contains(&raw.replace('\\', "/")) {
        return true;
    }
    let stem = raw.trim_end_matches(['/', '\\']);
    let Some(name) = stem.rsplit(['/', '\\']).next().filter(|s| !s.is_empty()) else {
        return may_contain_media(text);
    };
    let lower_text = text.to_ascii_lowercase();
    let lower_name = name.to_ascii_lowercase();
    if lower_text.contains(&lower_name) {
        return true;
    }
    text.contains('%')
        && crate::selectable::percent_decode(text)
            .to_ascii_lowercase()
            .contains(&lower_name)
}

fn strip_fenced_code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_fence: Option<char> = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(fence) = in_fence {
            if trimmed.starts_with(&fence.to_string().repeat(3)) {
                in_fence = None;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            in_fence = Some('`');
            continue;
        }
        if trimmed.starts_with("~~~") {
            in_fence = Some('~');
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

pub fn extract_bare_media_refs(
    text: &str,
    base: Option<&Path>,
    exclude_urls: &HashSet<String>,
) -> Vec<(MediaSource, String)> {
    if !contains_image_hint(text) {
        return Vec::new();
    }
    let clean = strip_fenced_code(text);
    let mut excluded_sources = HashSet::new();
    for url in exclude_urls {
        if let Some(src) = resolve_media_source(url, base) {
            excluded_sources.insert(src);
        }
    }

    let mut out = Vec::new();
    let mut seen = excluded_sources;
    let mut push_unique = |source: MediaSource, label: String| {
        if out.len() < MAX_BARE_MEDIA_PER_ROW && seen.insert(source.clone()) {
            out.push((source, label));
        }
    };

    for range in crate::selectable::bare_url_ranges(&clean) {
        let url = &clean[range];
        if exclude_urls.contains(url) || !is_image_extension(url) {
            continue;
        }
        if let Some(source) = resolve_media_source(url, base) {
            let label = source.label();
            push_unique(source, label);
        }
    }

    // 按分隔符切分并兼容紧跟中文标点（如“路径：C:\a b\c.png”）和反引号包裹的本地图片。
    let is_cjk_sep = |c: char| {
        matches!(
            c,
            '（' | '）'
                | '，'
                | '。'
                | '；'
                | '：'
                | '！'
                | '？'
                | '、'
                | '【'
                | '】'
                | '《'
                | '》'
                | '「'
                | '」'
                | '『'
                | '』'
        )
    };
    for segment in clean
        .split(|c: char| matches!(c, '`' | '\n' | '\r' | '<' | '>' | '"' | '\'') || is_cjk_sep(c))
    {
        let seg = segment.trim();
        if seg.is_empty() || seg.contains("://") {
            continue;
        }
        let direct =
            seg.trim_matches(|c: char| matches!(c, '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';'));
        if is_image_extension(direct)
            && !exclude_urls.contains(direct)
            && let Some(path) = crate::selectable::resolve_file_link(direct, base)
            && path.is_file()
        {
            let source = MediaSource::Local(path);
            let label = source.label();
            push_unique(source, label);
            continue;
        }
        for token in seg.split_whitespace() {
            let trimmed = token.trim_matches(|c: char| {
                matches!(
                    c,
                    '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' | '.' | '!' | '?'
                )
            });
            if trimmed.is_empty()
                || trimmed.contains("://")
                || exclude_urls.contains(trimmed)
                || !is_image_extension(trimmed)
            {
                continue;
            }
            if let Some(path) = crate::selectable::resolve_file_link(trimmed, base)
                && path.is_file()
            {
                let source = MediaSource::Local(path);
                let label = source.label();
                push_unique(source, label);
            }
        }
    }
    out
}

fn cache_file_for_url(url: &str) -> PathBuf {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in url.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    std::env::temp_dir()
        .join("iqpi-media-cache")
        .join(format!("{hash:016x}.bin"))
}

fn looks_like_html(bytes: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(96)])
        .trim_start()
        .to_ascii_lowercase();
    head.starts_with("<!doctype html") || head.starts_with("<html")
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(256)])
        .trim_start()
        .to_ascii_lowercase();
    head.starts_with("<svg") || (head.starts_with("<?xml") && head.contains("<svg"))
}

fn build_remote_curl_command(url: &str) -> Command {
    let mut command = Command::new("curl");
    command
        .args(["-fsSL", "--max-time", "15", "--max-filesize", "16777216"])
        .args([
            "-H",
            "User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        ])
        .args([
            "-H",
            "Accept: image/webp,image/png,image/jpeg,image/gif,image/svg+xml,image/*;q=0.8",
        ]);
    // Must append proxy/TLS options BEFORE `--`, otherwise curl treats them as extra URLs.
    crate::updater::configure_curl(&mut command, url);
    command.arg("--").arg(url);
    command
}

fn fetch_remote_bytes(url: &str) -> Result<Vec<u8>, String> {
    let lower = url.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err("unsupported image URL".into());
    }
    let cached = cache_file_for_url(url);
    if let Ok(meta) = std::fs::metadata(&cached)
        && meta.is_file()
        && meta.len() > 0
        && meta.len() as usize <= MAX_REMOTE_BYTES
        && let Ok(bytes) = std::fs::read(&cached)
        && !looks_like_html(&bytes)
    {
        return Ok(bytes);
    }

    let mut command = build_remote_curl_command(url);
    let output = command.output().map_err(|e| format!("curl: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("HTTP fetch failed ({})", output.status)
        } else {
            stderr
        });
    }
    let bytes = output.stdout;
    if bytes.is_empty() || bytes.len() > MAX_REMOTE_BYTES {
        return Err("empty or oversized remote image".into());
    }
    if looks_like_html(&bytes) {
        return Err("remote URL returned HTML page instead of image".into());
    }
    if let Some(parent) = cached.parent()
        && std::fs::create_dir_all(parent).is_ok()
    {
        let seq = TMP_CACHE_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = cached.with_extension(format!("tmp.{}.{}", std::process::id(), seq));
        let write_ok = std::fs::write(&tmp, &bytes).is_ok();
        if !write_ok || std::fs::rename(&tmp, &cached).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    Ok(bytes)
}

pub fn to_png_bytes(raw: &[u8]) -> Result<Vec<u8>, String> {
    if raw.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Ok(raw.to_vec());
    }
    let reader = ImageReader::new(Cursor::new(raw))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    img.apply_orientation(orientation);
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImgFmt::Png)
        .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

pub fn copy_image(source: MediaSource, cx: &mut App) {
    let task = cx.background_spawn(async move {
        let raw = source.load_raw_bytes().await?;
        if looks_like_svg(&raw) {
            return Err("SVG copy as bitmap requires raster image".to_string());
        }
        to_png_bytes(&raw)
    });
    cx.spawn(async move |cx| {
        let res = task.await;
        let _ = cx.update(|cx| match res {
            Ok(png) => match crate::platform::clipboard::write_image(&png, cx) {
                Ok(()) => toast::success(t!("toast-image-copied"), cx),
                Err(error) => toast::error(t!("toast-image-copy-failed", error = error), cx),
            },
            Err(error) => toast::error(t!("toast-image-copy-failed", error = error), cx),
        });
    })
    .detach();
}

pub fn save_image(source: MediaSource, suggested: String, cx: &mut App) {
    let directory = match &source {
        MediaSource::Local(path) => path.parent().filter(|p| p.exists()).map(Path::to_path_buf),
        _ => None,
    }
    .or_else(crate::sessions::home_directory)
    .unwrap_or_else(|| PathBuf::from("."));
    let picker = cx.prompt_for_new_path(&directory, Some(&suggested));
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(dest))) = picker.await else {
            return;
        };
        let bytes = cx
            .background_spawn(async move {
                let raw = source.load_raw_bytes().await?;
                std::fs::write(&dest, &raw).map_err(|e| e.to_string())
            })
            .await;
        let _ = cx.update(|cx| match bytes {
            Ok(()) => toast::success(t!("toast-image-saved"), cx),
            Err(error) => toast::error(t!("toast-image-save-failed", error = error), cx),
        });
    })
    .detach();
}

#[derive(Clone)]
enum MediaEntry {
    Loading {
        job_id: u64,
    },
    ReadyRaster {
        image: Arc<RenderImage>,
        size: (u32, u32),
        bytes: usize,
        touched: u64,
    },
    ReadySvg {
        image: Arc<gpui::Image>,
        bytes: usize,
        touched: u64,
    },
    Failed {
        error: SharedString,
        touched: u64,
    },
}

impl MediaEntry {
    fn touched(&self) -> u64 {
        match self {
            Self::Loading { job_id } => *job_id,
            Self::ReadyRaster { touched, .. }
            | Self::ReadySvg { touched, .. }
            | Self::Failed { touched, .. } => *touched,
        }
    }

    fn bytes(&self) -> usize {
        match self {
            Self::ReadyRaster { bytes, .. } | Self::ReadySvg { bytes, .. } => *bytes,
            Self::Loading { .. } | Self::Failed { .. } => 0,
        }
    }

    fn touch(&mut self, tick: u64) {
        match self {
            // 加载中保持 job_id 不变，避免重绘时 request() 覆盖代际号导致完成写回被误拒。
            Self::Loading { .. } => {}
            Self::ReadyRaster { touched, .. }
            | Self::ReadySvg { touched, .. }
            | Self::Failed { touched, .. } => *touched = tick,
        }
    }
}

fn should_commit_loaded(entry: Option<&MediaEntry>, expected_job: u64) -> bool {
    matches!(
        entry,
        Some(MediaEntry::Loading { job_id }) if *job_id == expected_job
    )
}

fn select_eviction_victims(
    entries: &HashMap<MediaSource, MediaEntry>,
    total_bytes: usize,
    max_entries: usize,
    max_bytes: usize,
    keep: Option<&MediaSource>,
) -> Vec<MediaSource> {
    if entries.len() <= max_entries && total_bytes <= max_bytes {
        return Vec::new();
    }
    let mut candidates: Vec<(u64, usize, MediaSource)> = entries
        .iter()
        .filter(|(k, entry)| !matches!(entry, MediaEntry::Loading { .. }) && keep != Some(*k))
        .map(|(k, entry)| (entry.touched(), entry.bytes(), k.clone()))
        .collect();
    candidates.sort_by_key(|(touched, _, _)| *touched);

    let mut rem_entries = entries.len();
    let mut rem_bytes = total_bytes;
    let mut victims = Vec::new();
    for (_, bytes, key) in candidates {
        if rem_entries <= max_entries && rem_bytes <= max_bytes {
            break;
        }
        rem_entries = rem_entries.saturating_sub(1);
        rem_bytes = rem_bytes.saturating_sub(bytes);
        victims.push(key);
    }
    victims
}

struct GlobalMedia(Entity<MediaStore>);
impl Global for GlobalMedia {}

const MAX_RECENT_UPDATES: usize = 64;

pub struct MediaStore {
    entries: HashMap<MediaSource, MediaEntry>,
    total_bytes: usize,
    clock: u64,
    change_seq: u64,
    recent_updates: VecDeque<(u64, MediaSource)>,
}

impl MediaStore {
    pub fn change_seq(&self) -> u64 {
        self.change_seq
    }

    /// 返回自 `since_seq` 之后累积更新的媒体源；超出环形窗口上限时返回 `None` 触发全量保守刷新。
    pub fn updates_since(&self, since_seq: u64) -> Option<(u64, Vec<MediaSource>)> {
        if self.change_seq <= since_seq {
            return Some((since_seq, Vec::new()));
        }
        if self
            .recent_updates
            .front()
            .is_none_or(|(seq, _)| *seq > since_seq + 1)
        {
            return None;
        }
        let sources = self
            .recent_updates
            .iter()
            .filter(|(seq, _)| *seq > since_seq)
            .map(|(_, src)| src.clone())
            .collect();
        Some((self.change_seq, sources))
    }

    fn record_update(&mut self, source: MediaSource) {
        self.change_seq += 1;
        self.recent_updates.push_back((self.change_seq, source));
        while self.recent_updates.len() > MAX_RECENT_UPDATES {
            self.recent_updates.pop_front();
        }
    }

    fn next_tick(&mut self) -> u64 {
        self.clock += 1;
        self.clock
    }

    fn remove_entry(&mut self, key: &MediaSource, cx: &mut Context<Self>) {
        if let Some(removed) = self.entries.remove(key) {
            self.total_bytes = self.total_bytes.saturating_sub(removed.bytes());
            if let MediaEntry::ReadyRaster { image, .. } = removed {
                cx.drop_image(image, None);
            }
        }
    }

    fn evict_to_budget(
        &mut self,
        max_entries: usize,
        max_bytes: usize,
        keep: Option<&MediaSource>,
        cx: &mut Context<Self>,
    ) {
        let victims = select_eviction_victims(
            &self.entries,
            self.total_bytes,
            max_entries,
            max_bytes,
            keep,
        );
        for key in victims {
            self.remove_entry(&key, cx);
        }
    }

    fn request(&mut self, source: &MediaSource, cx: &mut Context<Self>) -> MediaEntry {
        let tick = self.next_tick();
        if let Some(entry) = self.entries.get_mut(source) {
            entry.touch(tick);
            return entry.clone();
        }
        self.start_load(source.clone(), tick, cx)
    }

    fn retry(&mut self, source: &MediaSource, cx: &mut Context<Self>) {
        let tick = self.next_tick();
        if let MediaSource::Remote(url) = source {
            let _ = std::fs::remove_file(cache_file_for_url(url.as_ref()));
        }
        self.remove_entry(source, cx);
        self.record_update(source.clone());
        let _ = self.start_load(source.clone(), tick, cx);
        cx.notify();
    }

    fn evict_remote(&mut self, url: &str, cx: &mut Context<Self>) {
        let _ = std::fs::remove_file(cache_file_for_url(url));
        let key = MediaSource::Remote(SharedString::from(url.to_string()));
        self.remove_entry(&key, cx);
        self.record_update(key);
        cx.notify();
    }

    fn start_load(&mut self, source: MediaSource, tick: u64, cx: &mut Context<Self>) -> MediaEntry {
        self.evict_to_budget(
            MAX_CACHE_ENTRIES.saturating_sub(1),
            MAX_CACHE_BYTES,
            None,
            cx,
        );
        let entry = MediaEntry::Loading { job_id: tick };
        self.remove_entry(&source, cx);
        self.entries.insert(source.clone(), entry.clone());
        let decode_job = cx.background_spawn({
            let source = source.clone();
            async move { decode_thumbnail(&source).await }
        });
        cx.spawn(async move |this, cx| {
            let result = decode_job.await;
            let _ = this.update(cx, |store, cx| {
                // 仅当条目仍属于本次加载任务时才写回，避免重试/驱逐后被旧后台任务覆盖。
                if !should_commit_loaded(store.entries.get(&source), tick) {
                    if let Ok(DecodedThumb::Raster(image, _, _)) = result {
                        cx.drop_image(image, None);
                    }
                    return;
                }
                let done_tick = store.next_tick();
                let next = match result {
                    Ok(DecodedThumb::Raster(image, size, bytes)) => MediaEntry::ReadyRaster {
                        image,
                        size,
                        bytes,
                        touched: done_tick,
                    },
                    Ok(DecodedThumb::Svg(bytes)) => {
                        let byte_len = bytes.len();
                        MediaEntry::ReadySvg {
                            image: Arc::new(gpui::Image::from_bytes(gpui::ImageFormat::Svg, bytes)),
                            bytes: byte_len,
                            touched: done_tick,
                        }
                    }
                    Err(error) => MediaEntry::Failed {
                        error: error.into(),
                        touched: done_tick,
                    },
                };
                store.record_update(source.clone());
                store.remove_entry(&source, cx);
                store.total_bytes = store.total_bytes.saturating_add(next.bytes());
                store.entries.insert(source.clone(), next);
                store.evict_to_budget(MAX_CACHE_ENTRIES, MAX_CACHE_BYTES, Some(&source), cx);
                cx.notify();
            });
        })
        .detach();
        entry
    }
}

enum DecodedThumb {
    Raster(Arc<RenderImage>, (u32, u32), usize),
    Svg(Vec<u8>),
}

async fn decode_thumbnail(source: &MediaSource) -> Result<DecodedThumb, String> {
    let raw = source.load_raw_bytes().await?;
    if source.is_svg_hint() || looks_like_svg(&raw) {
        return Ok(DecodedThumb::Svg(raw));
    }
    let reader = ImageReader::new(Cursor::new(&raw))
        .with_guessed_format()
        .map_err(|_| "unsupported image format".to_string())?;
    let decoded = raster::decode(reader, Fit::Thumbnail(960, 640)).map_err(|e| match e {
        raster::DecodeError::TooLarge => "image exceeds maximum dimensions".to_string(),
        raster::DecodeError::Invalid => "invalid image data".to_string(),
    })?;
    let size = decoded.source;
    let bytes = decoded.pixels.width() as usize * decoded.pixels.height() as usize * 4;
    Ok(DecodedThumb::Raster(
        raster::texture(decoded.pixels),
        size,
        bytes,
    ))
}

/// 隐藏到托盘后主动将解码图片缓存收缩至后台低配额，释放 GPU 纹理占用；保留的图源在本地磁盘，回到前台时自动重解。
pub fn trim_background(cx: &mut App) {
    if let Some(store) = cx.try_global::<GlobalMedia>().map(|g| g.0.clone()) {
        store.update(cx, |s, cx| {
            s.evict_to_budget(BACKGROUND_CACHE_ENTRIES, BACKGROUND_CACHE_BYTES, None, cx);
        });
    }
}

pub fn remove_cached_remote(url: &str, cx: &mut App) {
    let _ = std::fs::remove_file(cache_file_for_url(url));
    if let Some(store) = cx.try_global::<GlobalMedia>().map(|g| g.0.clone()) {
        store.update(cx, |s, cx| s.evict_remote(url, cx));
    }
}

pub fn init(cx: &mut App) -> Entity<MediaStore> {
    if let Some(existing) = cx.try_global::<GlobalMedia>() {
        return existing.0.clone();
    }
    let entity = cx.new(|_| MediaStore {
        entries: HashMap::new(),
        total_bytes: 0,
        clock: 0,
        change_seq: 0,
        recent_updates: VecDeque::new(),
    });
    cx.set_global(GlobalMedia(entity.clone()));
    entity
}

#[derive(gpui::IntoElement)]
pub struct InlineMediaCard {
    id: SharedString,
    source: MediaSource,
    alt: SharedString,
    gallery: Arc<Vec<LightboxItem>>,
    index: usize,
}

impl InlineMediaCard {
    pub fn new(
        id: impl Into<SharedString>,
        source: MediaSource,
        alt: impl Into<SharedString>,
        gallery: Arc<Vec<LightboxItem>>,
        index: usize,
    ) -> Self {
        Self {
            id: id.into(),
            source,
            alt: alt.into(),
            gallery,
            index,
        }
    }
}

fn fitted_card_size(source: (u32, u32)) -> (f32, f32) {
    let (w, h) = (source.0.max(1) as f32, source.1.max(1) as f32);
    let max_w = 460.0_f32;
    let max_h = 300.0_f32;
    let scale = (max_w / w).min(max_h / h).min(1.0);
    ((w * scale).clamp(80., max_w), (h * scale).clamp(72., max_h))
}

impl gpui::RenderOnce for InlineMediaCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl gpui::IntoElement {
        let colors = cx.theme().colors.clone();
        let store = cx
            .try_global::<GlobalMedia>()
            .map(|g| g.0.clone())
            .unwrap_or_else(|| init(cx));
        let entry = store.update(cx, |s, cx| s.request(&self.source, cx));
        let caption = if self.alt.trim().is_empty() {
            SharedString::from(self.source.label())
        } else {
            self.alt.clone()
        };
        let card_group = SharedString::from(format!("media-card-{}", self.id));

        match entry {
            MediaEntry::Loading { .. } => h_flex()
                .w(px(260.))
                .h(px(120.))
                .justify_center()
                .gap(px(8.))
                .rounded(px(10.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.element_background)
                .child(Spinner::new().size(IconSize::Small).color(Color::Brand))
                .child(
                    Label::new(t!("media-loading"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .into_any_element(),
            MediaEntry::Failed { error, .. } => {
                let source_retry = self.source.clone();
                let store_retry = store.clone();
                let remote_url = match &self.source {
                    MediaSource::Remote(url) => Some(url.clone()),
                    _ => None,
                };
                h_flex()
                    .w_full()
                    .max_w(px(460.))
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(colors.border_variant)
                    .bg(colors.element_background)
                    .child(
                        Icon::new(IconName::Warning)
                            .size(IconSize::Small)
                            .color(Color::Warning),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Label::new(caption).size(LabelSize::Small).truncate())
                            .child(
                                div()
                                    .id(SharedString::from(format!("{}-err", self.id)))
                                    .min_w(px(0.))
                                    .tooltip(Tooltip::text(error.clone()))
                                    .child(
                                        Label::new(t!("media-load-failed", error = error))
                                            .size(LabelSize::XSmall)
                                            .color(Color::Muted)
                                            .truncate(),
                                    ),
                            ),
                    )
                    .child(
                        Button::new(
                            SharedString::from(format!("{}-retry", self.id)),
                            t!("media-retry"),
                        )
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Subtle)
                        .on_click(move |_, _, cx| {
                            store_retry.update(cx, |s, cx| s.retry(&source_retry, cx));
                            cx.stop_propagation();
                        }),
                    )
                    .when_some(remote_url, |row, url| {
                        row.child(
                            Button::new(
                                SharedString::from(format!("{}-open", self.id)),
                                t!("media-open-browser"),
                            )
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Subtle)
                            .on_click(move |_, _, cx| {
                                cx.open_url(url.as_ref());
                                cx.stop_propagation();
                            }),
                        )
                    })
                    .into_any_element()
            }
            MediaEntry::ReadyRaster { image, size, .. } => {
                let (w, h) = fitted_card_size(size);
                self.render_ready_frame(
                    card_group,
                    w,
                    h,
                    false,
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let dest = gpui::ObjectFit::Contain.get_bounds(bounds, image.size(0));
                            let corners =
                                gpui::Corners::all(px(10.)).clamp_radii_for_quad_size(dest.size);
                            let _ = window.paint_image(dest, corners, image, 0, false);
                        },
                    )
                    .size_full()
                    .into_any_element(),
                    &colors,
                )
            }
            MediaEntry::ReadySvg { image, .. } => self.render_ready_frame(
                card_group,
                320.,
                220.,
                true,
                gpui::img(image)
                    .size_full()
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element(),
                &colors,
            ),
        }
    }
}

impl InlineMediaCard {
    fn render_ready_frame(
        self,
        group: SharedString,
        w: f32,
        h: f32,
        ready_is_svg: bool,
        body: AnyElement,
        colors: &crate::ui::ThemeColors,
    ) -> AnyElement {
        let gallery = self.gallery;
        let index = self.index;
        let copy_src = self.source.clone();
        let save_src = self.source.clone();
        let suggested = self.source.label();
        let is_svg = ready_is_svg || self.source.is_svg_hint();
        let toolbar_bg = colors.elevated_surface_background.opacity(0.92);

        div()
            .id(SharedString::from(format!("media-{}", self.id)))
            .group(group.clone())
            .relative()
            .w(px(w))
            .max_w_full()
            .h(px(h))
            .rounded(px(10.))
            .border_1()
            .border_color(colors.border_variant)
            .bg(colors.element_background)
            .overflow_hidden()
            .cursor_pointer()
            .on_click(move |_, _, cx| {
                lightbox::open(gallery.as_ref().clone(), index, cx);
                cx.stop_propagation();
            })
            .child(body)
            .child(
                h_flex()
                    .absolute()
                    .top(px(6.))
                    .right(px(6.))
                    .gap(px(2.))
                    .px(px(4.))
                    .py(px(2.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(colors.border_variant)
                    .bg(toolbar_bg)
                    .opacity(0.)
                    .group_hover(group, |s| s.opacity(1.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .when(!is_svg, |bar| {
                        bar.child(
                            IconButton::new(
                                SharedString::from(format!("media-copy-{}", self.id)),
                                IconName::Copy,
                            )
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::text(t!("media-copy-image")))
                            .on_click(move |_, _, cx| {
                                copy_image(copy_src.clone(), cx);
                                cx.stop_propagation();
                            }),
                        )
                    })
                    .child(
                        IconButton::new(
                            SharedString::from(format!("media-save-{}", self.id)),
                            IconName::FolderOpen,
                        )
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("media-save-image")))
                        .on_click(move |_, _, cx| {
                            save_image(save_src.clone(), suggested.clone(), cx);
                            cx.stop_propagation();
                        }),
                    ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_image_extensions_and_data_uris() {
        assert!(is_image_extension(
            "https://example.com/a/pic.PNG?w=800#top"
        ));
        assert!(is_image_extension(r"C:\Users\me\out\shot.webp"));
        assert!(!is_image_extension("https://example.com/page.html"));
        let tiny_png = "data:image/png;base64,iVBORw0KGgo=";
        let (fmt, bytes) = parse_data_image_uri(tiny_png).unwrap();
        assert_eq!(fmt, gpui::ImageFormat::Png);
        assert_eq!(&bytes[..4], &[0x89, b'P', b'N', b'G']);
        assert!(parse_data_image_uri("data:text/plain;base64,YQ==").is_none());
    }

    #[test]
    fn extracts_bare_remote_and_local_images_outside_fenced_code() {
        let dir = std::env::temp_dir().join(format!("iqpi-media-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pic = dir.join("diagram.png");
        std::fs::write(&pic, b"png").unwrap();

        let body = format!(
            "```md\n![ignore](https://x.dev/code.png)\n```\n看这张图：https://x.dev/hero.jpg?v=1。\n本地生成：{}\n",
            pic.display()
        );
        let mut excluded = HashSet::new();
        excluded.insert("https://x.dev/code.png".to_string());
        let found = extract_bare_media_refs(&body, Some(&dir), &excluded);
        std::fs::remove_dir_all(&dir).ok();

        assert_eq!(found.len(), 2);
        assert_eq!(
            found[0].0,
            MediaSource::Remote("https://x.dev/hero.jpg?v=1".into())
        );
        assert_eq!(found[1].0, MediaSource::Local(pic));
    }

    #[test]
    fn remote_curl_command_places_all_options_before_double_dash_and_url() {
        let url = "https://fastly.picsum.photos/id/1015/800/500.jpg?hmac=abc";
        let cmd = build_remote_curl_command(url);
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let dash_pos = args.iter().position(|a| a == "--").expect("missing --");
        assert_eq!(dash_pos + 2, args.len(), "args={args:?}");
        assert_eq!(args.last().map(String::as_str), Some(url));
        #[cfg(target_os = "windows")]
        {
            let ssl_pos = args
                .iter()
                .position(|a| a == "--ssl-no-revoke")
                .expect("missing --ssl-no-revoke");
            assert!(ssl_pos < dash_pos, "args={args:?}");
        }
        assert!(
            !args.iter().any(|a| a.contains("avif")),
            "Accept header must not advertise unsupported avif: {args:?}"
        );
    }

    #[test]
    fn decodes_jpeg_bytes_into_thumbnail_dimensions() {
        let dir = std::env::temp_dir().join(format!("iqpi-jpeg-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pic = dir.join("sample.jpg");
        let img = image::RgbaImage::from_pixel(32, 20, image::Rgba([20, 120, 220, 255]));
        DynamicImage::ImageRgba8(img)
            .to_rgb8()
            .save_with_format(&pic, ImgFmt::Jpeg)
            .unwrap();

        let decoded = futures::executor::block_on(decode_thumbnail(&MediaSource::Local(pic)))
            .expect("jpeg decode should succeed");
        std::fs::remove_dir_all(&dir).ok();
        match decoded {
            DecodedThumb::Raster(_, size, bytes) => {
                assert_eq!(size, (32, 20));
                assert_eq!(bytes, 32 * 20 * 4);
            }
            DecodedThumb::Svg(_) => panic!("expected raster"),
        }
    }

    #[test]
    fn local_path_matching_handles_relative_forward_slash_and_encoded_names() {
        let abs = Path::new(r"D:\iqpi\workspace\docs\my shot.png");
        assert!(local_path_matches_text(abs, "![pic](docs/my shot.png)"));
        assert!(local_path_matches_text(
            abs,
            "file:///D:/iqpi/workspace/docs/my%20shot.png"
        ));
        let cjk = Path::new(r"D:\docs\截图.png");
        assert!(local_path_matches_text(
            cjk,
            "file:///D:/docs/%E6%88%AA%E5%9B%BE.png"
        ));
        assert!(local_path_matches_text(abs, "看这里 MY SHOT.PNG"));
        assert!(!local_path_matches_text(abs, "只有纯文本没有图片"));

        let posix = Path::new("/workspace/docs/my shot.png");
        assert!(local_path_matches_text(posix, "![pic](docs/my shot.png)"));
        assert!(local_path_matches_text(
            posix,
            "file:///workspace/docs/my%20shot.png"
        ));
        assert!(local_path_matches_text(
            Path::new("/workspace/docs"),
            "![pic](/workspace/docs)"
        ));
        // 空路径 / 根路径无法取文件名，回退到文本媒体提示判断。
        assert!(!local_path_matches_text(Path::new(""), "纯文本"));
        assert!(local_path_matches_text(Path::new("/"), "![pic](a.png)"));
        assert!(local_path_matches_text(Path::new(r"\"), "![pic](a.png)"));
    }

    #[test]
    fn loading_entry_keeps_job_id_across_redraw_touches_and_rejects_stale_jobs() {
        let mut entry = MediaEntry::Loading { job_id: 7 };
        entry.touch(8);
        entry.touch(9);
        assert!(should_commit_loaded(Some(&entry), 7));
        assert!(!should_commit_loaded(None, 7));
        let retried = MediaEntry::Loading { job_id: 10 };
        assert!(!should_commit_loaded(Some(&retried), 7));
        assert!(should_commit_loaded(Some(&retried), 10));
    }

    #[test]
    fn media_store_tracks_coalesced_updates_and_overflow_fallback() {
        let mut store = MediaStore {
            entries: HashMap::new(),
            total_bytes: 0,
            clock: 0,
            change_seq: 0,
            recent_updates: VecDeque::new(),
        };
        let s1 = MediaSource::Remote("https://example.com/1.png".into());
        let s2 = MediaSource::Remote("https://example.com/2.png".into());
        store.record_update(s1.clone());
        store.record_update(s2.clone());
        let (seq, batch) = store.updates_since(0).expect("within window");
        assert_eq!(seq, 2);
        assert_eq!(batch, vec![s1, s2]);
        assert_eq!(store.updates_since(2), Some((2, Vec::new())));

        for i in 0..=MAX_RECENT_UPDATES {
            store.record_update(MediaSource::Remote(
                format!("https://example.com/{i}.png").into(),
            ));
        }
        assert_eq!(store.updates_since(0), None);
        assert!(store.updates_since(store.change_seq() - 5).is_some());
    }

    #[test]
    fn eviction_enforces_byte_and_background_budgets_while_keeping_pinned() {
        let mut entries = HashMap::new();
        let make = |i: usize| MediaSource::Remote(format!("https://example.com/{i}.png").into());
        let svg_bytes = 6 * 1024 * 1024;
        for i in 0..5 {
            entries.insert(
                make(i),
                MediaEntry::ReadySvg {
                    image: Arc::new(gpui::Image::from_bytes(
                        gpui::ImageFormat::Svg,
                        b"<svg/>".to_vec(),
                    )),
                    bytes: svg_bytes,
                    touched: i as u64,
                },
            );
        }
        // 保护最旧的 pinned 项，总字节 30 MiB -> 24 MiB 应淘汰第 1 条（最旧未受保护项），且加载中不受影响。
        let loading = make(99);
        entries.insert(loading.clone(), MediaEntry::Loading { job_id: 10 });
        let pinned = make(0);
        let victims = select_eviction_victims(
            &entries,
            5 * svg_bytes,
            MAX_CACHE_ENTRIES,
            MAX_CACHE_BYTES,
            Some(&pinned),
        );
        assert_eq!(victims, vec![make(1)]);

        // 后台缩减预算为 6 条 / 8 MiB，需逐出至剩余字节 <= 8 MiB（1 条 6 MiB）。
        let bg_victims = select_eviction_victims(
            &entries,
            5 * svg_bytes,
            BACKGROUND_CACHE_ENTRIES,
            BACKGROUND_CACHE_BYTES,
            None,
        );
        assert_eq!(bg_victims, vec![make(0), make(1), make(2), make(3)]);
        assert!(!bg_victims.contains(&loading));
    }
}
