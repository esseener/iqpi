//! [INPUT]: 本地图片库、用户配置、窗口物理尺寸与 GPUI 任务。
//! [OUTPUT]: 提供壁纸、逐图压暗、磨砂纹理、缩略图、主题色与轮换状态。
//! [POS]: 切图时同步换入纹理与压暗值。打开图库时暂停自动轮换。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md
//!
//! 原图只保存路径。后台最多同时解码一张壁纸和一张缩略图。
//! 切换选择只更新目标，过期结果不进入 GPUI 纹理缓存。

mod config;
mod decoder;
mod dimming;
mod frost;
mod library;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Context, Entity, Global, Hsla, RenderImage, Task};

pub(crate) use config::GlassSettings;
pub use config::{AccentMode, DisplayMode, WallpaperFit};
use config::{PersistedConfig, config_path};
use decoder::DecodedWallpaper;
use library::{Library, WallpaperFolder, WallpaperItem};

pub const MAX_FOLDERS: usize = 8;
pub const MAX_IMAGES: usize = 2000;
pub const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
pub const DEFAULT_DIM: u8 = 58;
pub const MAX_DIM: u8 = 95;
pub const DEFAULT_ROTATION_MINUTES: u32 = 30;
pub const GALLERY_PAGE_SIZE: usize = 12;
const SCAN_INTERVAL: Duration = Duration::from_secs(30);
const SAVE_DELAY: Duration = Duration::from_millis(220);

struct GlobalWallpaper(Entity<WallpaperStore>);

impl Global for GlobalWallpaper {}

/// Snapshot of wallpaper theme flags read by `settings::apply_theme_for`
/// without re-borrowing the `WallpaperStore` entity.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WallpaperThemeOverride {
    pub wallpaper_active: bool,
    pub solid_black: bool,
    pub accent: Option<Hsla>,
}

impl Global for WallpaperThemeOverride {}

#[derive(Default)]
pub struct WallpaperStore {
    config: PersistedConfig,
    library: Library,
    current: Option<(PathBuf, DecodedWallpaper)>,
    viewport: (u32, u32),
    resize: Option<Task<()>>,
    error: Option<String>,
    gallery_page: usize,
    gallery_open: bool,
    thumbs: HashMap<PathBuf, Arc<RenderImage>>,
    failed: HashSet<PathBuf>,
    last_scan: Option<Instant>,
    scanning: bool,
    rescan: bool,
    force_reload: bool,
    // 同一路径的文件被改写时也要丢弃之前的解码结果。
    image_revision: u64,
    thumb_revision: u64,
    decoding: bool,
    frost_busy: bool,
    thumb_busy: bool,
    rotation: Option<Task<()>>,
    dirty: bool,
    save_deadline: Option<Instant>,
    save: crate::storage::PendingSave,
}

impl WallpaperStore {
    pub fn init(cx: &mut App) {
        let store = cx.new(|cx| {
            let mut this = Self {
                config: PersistedConfig::load(),
                ..Default::default()
            };
            cx.set_global(this.theme());
            if this.config.mode == DisplayMode::Wallpaper {
                this.scan(true, cx);
            }
            cx.on_app_quit(|store, _| {
                if store.dirty {
                    store.queue_save();
                }
                if let Err(error) = store.save.flush() {
                    eprintln!("iqpi: saving wallpaper failed: {error}");
                }
                async {}
            })
            .detach();
            this
        });
        cx.set_global(GlobalWallpaper(store));
    }

    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<GlobalWallpaper>().0.clone()
    }

    pub fn try_global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<GlobalWallpaper>().map(|g| g.0.clone())
    }

    pub fn mode(&self) -> DisplayMode {
        self.config.mode
    }

    /// 只在停止拖动后重新解码。最小化和同尺寸移动不影响现有壁纸。
    pub fn fit_window(&mut self, window: &gpui::Window, cx: &mut Context<Self>) {
        let size = window.viewport_size();
        let physical = |v: gpui::Pixels| (f32::from(v) * window.scale_factor()).ceil() as u32;
        let viewport = (physical(size.width), physical(size.height));
        if viewport.0 == 0 || viewport.1 == 0 || self.viewport == viewport {
            return;
        }
        self.viewport = viewport;
        self.resize = None;
        if self.mode() != DisplayMode::Wallpaper
            || (!self.decoding
                && self
                    .current
                    .as_ref()
                    .is_none_or(|(_, image)| image.fits(viewport)))
        {
            return;
        }
        self.resize = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            this.update(cx, |this, cx| {
                this.resize = None;
                this.ensure_active_image(cx);
            })
            .ok();
        }));
    }

    pub fn current_image(&self) -> Option<Arc<RenderImage>> {
        self.current.as_ref().map(|(_, image)| image.image.clone())
    }

    pub fn fit(&self) -> WallpaperFit {
        self.config.fit
    }

    pub fn accent_mode(&self) -> AccentMode {
        self.config.accent_mode
    }

    pub fn effective_accent(&self) -> Option<Hsla> {
        self.current
            .as_ref()
            .filter(|_| self.config.accent_mode == AccentMode::Wallpaper)
            .and_then(|(_, image)| image.accent)
    }

    pub fn accent_hex(&self) -> Option<&str> {
        self.current
            .as_ref()
            .and_then(|(_, image)| image.accent_hex.as_deref())
    }

    pub fn selected_path(&self) -> Option<&Path> {
        self.config.selected.as_deref()
    }

    pub fn folders(&self) -> &[WallpaperFolder] {
        &self.library.folders
    }

    pub fn items(&self) -> &[WallpaperItem] {
        &self.library.items
    }

    pub fn rotation_enabled(&self) -> bool {
        self.config.rotation_enabled
    }

    pub fn rotation_minutes(&self) -> u32 {
        self.config.rotation_minutes
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn gallery_page(&self) -> usize {
        self.gallery_page.min(self.page_count().saturating_sub(1))
    }

    pub fn page_count(&self) -> usize {
        self.library.items.len().div_ceil(GALLERY_PAGE_SIZE).max(1)
    }

    pub fn page_items(&self) -> &[WallpaperItem] {
        let page = self.gallery_page();
        let start = page * GALLERY_PAGE_SIZE;
        let end = (start + GALLERY_PAGE_SIZE).min(self.library.items.len());
        if start < end {
            &self.library.items[start..end]
        } else {
            &[]
        }
    }

    pub fn thumbnail(&self, path: &Path) -> Option<Arc<RenderImage>> {
        if let Some((current, image)) = &self.current
            && path == current
        {
            return Some(image.image.clone());
        }
        self.thumbs.get(path).cloned()
    }

    pub fn thumbnail_failed(&self, path: &Path) -> bool {
        self.failed.contains(path)
    }

    pub fn scanning(&self) -> bool {
        self.scanning
    }

    pub fn set_gallery_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.gallery_open == open {
            return;
        }
        self.gallery_open = open;
        self.arm_rotation(cx);
        if open {
            self.scan(false, cx);
            self.load_next_thumbnail(cx);
        } else {
            self.clear_thumbnails(cx);
        }
    }

    pub fn set_gallery_page(&mut self, page: usize, cx: &mut Context<Self>) {
        let page = page.min(self.page_count() - 1);
        if self.gallery_page != page {
            self.gallery_page = page;
            self.clear_thumbnails(cx);
            self.load_next_thumbnail(cx);
            cx.notify();
        }
    }

    pub fn set_mode(&mut self, mode: DisplayMode, cx: &mut Context<Self>) {
        if self.config.mode == mode {
            return;
        }
        self.config.mode = mode;
        self.error = None;
        if mode == DisplayMode::Wallpaper {
            self.scan(false, cx);
        }
        self.ensure_active_image(cx);
        self.arm_rotation(cx);
        self.changed(cx);
    }

    pub fn set_fit(&mut self, fit: WallpaperFit, cx: &mut Context<Self>) {
        if self.config.fit != fit {
            self.config.fit = fit;
            cx.refresh_windows();
            self.changed(cx);
        }
    }

    pub fn set_accent_mode(&mut self, mode: AccentMode, cx: &mut Context<Self>) {
        if self.config.accent_mode != mode {
            self.config.accent_mode = mode;
            self.changed(cx);
        }
    }

    pub fn set_rotation(&mut self, enabled: bool, minutes: u32, cx: &mut Context<Self>) {
        let minutes = minutes.clamp(1, 1440);
        if self.config.rotation_enabled == enabled && self.config.rotation_minutes == minutes {
            return;
        }
        self.config.rotation_enabled = enabled;
        self.config.rotation_minutes = minutes;
        self.rotation = None;
        self.arm_rotation(cx);
        self.changed(cx);
    }

    pub fn select(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let Some(index) = self.items().iter().position(|item| item.path == path) else {
            return;
        };
        if self.selected_path() == Some(&path)
            && self.config.mode == DisplayMode::Wallpaper
            && self
                .current
                .as_ref()
                .is_some_and(|(current, _)| current == &path)
        {
            return;
        }
        self.failed.remove(&path);
        self.config.selected = Some(path);
        self.config.mode = DisplayMode::Wallpaper;
        self.error = None;
        self.rotation = None;
        self.ensure_active_image(cx);
        self.set_gallery_page(index / GALLERY_PAGE_SIZE, cx);
        self.arm_rotation(cx);
        self.changed(cx);
    }

    pub fn advance(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = self.library.next(self.selected_path(), &self.failed) {
            self.select(path, cx);
        }
    }

    pub fn connect_folders(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.add_sources(paths, true, cx);
    }

    pub fn add_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.add_sources(paths, false, cx);
    }

    fn add_sources(&mut self, paths: Vec<PathBuf>, directories: bool, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async move { library::resolve(paths, directories) });
        cx.spawn(async move |this, cx| {
            let resolved = job.await;
            this.update(cx, |this, cx| {
                if resolved.is_empty() {
                    this.error = Some(t!("wallpaper-invalid-source"));
                    cx.notify();
                    return;
                }
                let (sources, limit) = if directories {
                    (&mut this.config.folders, MAX_FOLDERS)
                } else {
                    (&mut this.config.direct_files, MAX_IMAGES)
                };
                let mut known: HashSet<PathBuf> = sources.iter().cloned().collect();
                let mut first = None;
                this.error = None;
                for path in resolved {
                    if known.insert(path.clone()) {
                        if sources.len() >= limit {
                            this.error = Some(if directories {
                                t!("wallpaper-too-many-folders", max = MAX_FOLDERS)
                            } else {
                                t!("wallpaper-too-many-images", max = MAX_IMAGES)
                            });
                            break;
                        }
                        sources.push(path.clone());
                    }
                    first.get_or_insert(path);
                }
                if first.is_some() {
                    if !directories || this.config.selected.is_none() {
                        this.config.mode = DisplayMode::Wallpaper;
                        this.config.selected = if directories { None } else { first };
                    }
                    this.sources_changed(cx);
                } else {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn disconnect_folder(&mut self, folder: &Path, cx: &mut Context<Self>) {
        let count = self.config.folders.len();
        self.config.folders.retain(|item| item != folder);
        if self.config.folders.len() != count {
            self.config.retain_source_dims();
            self.sources_changed(cx);
        }
    }

    pub fn remove_direct_file(&mut self, path: &Path, cx: &mut Context<Self>) {
        let count = self.config.direct_files.len();
        self.config.direct_files.retain(|item| item != path);
        if self.config.direct_files.len() != count {
            self.config.retain_source_dims();
            self.sources_changed(cx);
        }
    }

    fn sources_changed(&mut self, cx: &mut Context<Self>) {
        self.scan(true, cx);
        self.defer_save(cx);
        cx.notify();
    }

    pub fn refresh_folders(&mut self, force: bool, cx: &mut Context<Self>) {
        if !force && !self.gallery_open && self.mode() != DisplayMode::Wallpaper {
            return;
        }
        if force {
            self.force_reload = true;
            self.error = None;
        }
        self.scan(force, cx);
    }

    fn scan(&mut self, force: bool, cx: &mut Context<Self>) {
        if self.scanning {
            self.rescan |= force;
            return;
        }
        if !force
            && self
                .last_scan
                .is_some_and(|time| time.elapsed() < SCAN_INTERVAL)
        {
            return;
        }
        if self.config.direct_files.is_empty() && self.config.folders.is_empty() {
            self.apply_library(Library::default(), cx);
            return;
        }
        self.scanning = true;
        let direct = self.config.direct_files.clone();
        let folders = self.config.folders.clone();
        let job = cx.background_spawn(async move { Library::scan(&direct, &folders) });
        cx.spawn(async move |this, cx| {
            let library = job.await;
            this.update(cx, |this, cx| {
                this.scanning = false;
                if std::mem::take(&mut this.rescan) {
                    this.scan(true, cx);
                } else {
                    this.apply_library(library, cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn apply_library(&mut self, library: Library, cx: &mut Context<Self>) {
        let refresh = std::mem::take(&mut self.force_reload);
        let first_scan = self.last_scan.is_none();
        self.last_scan = Some(Instant::now());
        let changed = self.library != library;
        let selected = library.selection(self.selected_path(), &self.config.direct_files);
        let replaced = self.config.selected != selected;
        let image_changed = refresh
            || (changed
                && self
                    .current
                    .as_ref()
                    .is_some_and(|(path, _)| self.library.find(path) != library.find(path)));
        let pending_changed = self.decoding
            && changed
            && self
                .selected_path()
                .is_some_and(|path| self.library.find(path) != library.find(path));
        if changed || refresh {
            self.failed.clear();
            self.clear_thumbnails(cx);
            self.library = library;
            self.gallery_page = self.gallery_page();
        }
        if image_changed || pending_changed {
            self.image_revision += 1;
        }
        if image_changed {
            self.drop_current(cx);
        }
        if replaced {
            self.config.selected = selected;
            self.defer_save(cx);
        }
        if (first_scan || changed || replaced)
            && let Some(index) = self
                .items()
                .iter()
                .position(|i| Some(i.path.as_path()) == self.selected_path())
        {
            self.gallery_page = index / GALLERY_PAGE_SIZE;
        }
        self.ensure_active_image(cx);
        self.load_next_thumbnail(cx);
        self.arm_rotation(cx);
        self.update_theme(cx);
        cx.notify();
    }

    fn drop_current(&mut self, cx: &mut Context<Self>) {
        if let Some((_, mut image)) = self.current.take() {
            cx.drop_image(image.image, None);
            image.frost.release(cx);
        }
    }

    fn desired_image(&self) -> Option<&Path> {
        let path = self.selected_path()?;
        (self.mode() == DisplayMode::Wallpaper
            && !self.failed.contains(path)
            && self.library.find(path).is_some())
        .then_some(path)
    }

    fn ensure_active_image(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.desired_image() else {
            self.drop_current(cx);
            self.load_next_thumbnail(cx);
            return;
        };
        let viewport = self.viewport;
        if self.decoding
            || self.current.as_ref().is_some_and(|(path, image)| {
                path == target && (self.resize.is_some() || image.fits(viewport))
            })
        {
            return;
        }
        let target = target.to_owned();
        let revision = self.image_revision;
        self.decoding = true;
        let glass = self.config.glass;
        let job = cx.background_spawn(async move {
            let result = decoder::wallpaper(&target, viewport, glass);
            (target, result)
        });
        cx.spawn(async move |this, cx| {
            let (target, result) = job.await;
            this.update(cx, |this, cx| {
                this.decoding = false;
                if this.image_revision != revision || this.desired_image() != Some(&target) {
                    // 快速连续切换时，只处理最后一次选择。
                    this.ensure_active_image(cx);
                    return;
                }
                match result {
                    Ok(mut image) => {
                        // 同一张图的采样位置受分辨率影响，调窗口大小时保持强调色。
                        if let Some((path, previous)) = &this.current
                            && path == &target
                        {
                            image.accent = previous.accent;
                            image.accent_hex.clone_from(&previous.accent_hex);
                            this.error = None;
                        }
                        this.drop_current(cx);
                        this.current = Some((target, image));
                        this.ensure_frost(cx);
                        // 新旧壁纸强调色相同时，缓存的会话仍要切换磨砂纹理。
                        cx.refresh_windows();
                        if viewport != this.viewport {
                            this.ensure_active_image(cx);
                        }
                    }
                    Err(error) if this.current.as_ref().is_some_and(|(p, _)| *p == target) => {
                        // 原图在调整窗口期间离线时保留已有纹理和用户选择。
                        this.error = Some(error);
                    }
                    Err(error) => {
                        this.error = Some(error);
                        this.failed.insert(target);
                        let previous = this.current.as_ref().map(|(p, _)| p.clone());
                        let fallback = previous
                            .or_else(|| this.library.next(this.selected_path(), &this.failed));
                        if let Some(path) = fallback {
                            this.config.selected = Some(path);
                            this.defer_save(cx);
                            this.ensure_active_image(cx);
                        }
                    }
                }
                this.update_theme(cx);
                this.load_next_thumbnail(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn clear_thumbnails(&mut self, cx: &mut Context<Self>) {
        self.thumb_revision += 1;
        for (_, image) in self.thumbs.drain() {
            cx.drop_image(image, None);
        }
    }

    fn load_next_thumbnail(&mut self, cx: &mut Context<Self>) {
        if !self.gallery_open || self.thumb_busy {
            return;
        }
        let selected = self.desired_image();
        let Some(item) = self.page_items().iter().find(|item| {
            Some(item.path.as_path()) != selected
                && !self.thumbs.contains_key(&item.path)
                && !self.failed.contains(&item.path)
                && self.current.as_ref().is_none_or(|(p, _)| *p != item.path)
        }) else {
            return;
        };
        let path = item.path.clone();
        let revision = self.thumb_revision;
        self.thumb_busy = true;
        let work = cx.background_spawn(async move {
            let result = decoder::thumbnail(&path);
            (path, result)
        });
        cx.spawn(async move |this, cx| {
            let (path, result) = work.await;
            this.update(cx, |this, cx| {
                this.thumb_busy = false;
                if this.gallery_open
                    && this.thumb_revision == revision
                    && this.desired_image() != Some(&path)
                {
                    match result {
                        Ok(image) => {
                            this.thumbs.insert(path, image);
                        }
                        Err(_) => {
                            this.failed.insert(path);
                        }
                    }
                    cx.notify();
                }
                this.load_next_thumbnail(cx);
            })
            .ok();
        })
        .detach();
    }

    fn arm_rotation(&mut self, cx: &mut Context<Self>) {
        if self.gallery_open
            || self.mode() != DisplayMode::Wallpaper
            || !self.rotation_enabled()
            || self.items().len() < 2
        {
            self.rotation = None;
            return;
        }
        if self.rotation.is_some() {
            return;
        }
        let delay = Duration::from_secs(u64::from(self.rotation_minutes()) * 60);
        self.rotation = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |this, cx| {
                this.rotation = None;
                this.advance(cx);
                this.scan(false, cx);
                this.arm_rotation(cx);
            })
            .ok();
        }));
    }

    /// 连续调节时合并保存，退出时补写尚未提交的修改。
    fn defer_save(&mut self, cx: &mut Context<Self>) {
        self.dirty = true;
        // 一次拖动只保留一个计时任务，后续输入仅推迟保存时间。
        if self
            .save_deadline
            .replace(Instant::now() + SAVE_DELAY)
            .is_some()
        {
            return;
        }
        cx.spawn(async move |this, cx| {
            let mut delay = SAVE_DELAY;
            let writer = loop {
                cx.background_executor().timer(delay).await;
                let Ok(next) = this.update(cx, |this, _| {
                    if let Some(remaining) = this
                        .save_deadline
                        .and_then(|at| at.checked_duration_since(Instant::now()))
                    {
                        return Err(remaining);
                    }
                    this.save_deadline = None;
                    this.queue_save();
                    Ok(this.save.clone())
                }) else {
                    return;
                };
                match next {
                    Ok(writer) => break writer,
                    Err(remaining) => delay = remaining,
                }
            };
            let result = cx.background_spawn(async move { writer.flush() }).await;
            if let Err(error) = result {
                this.update(cx, |this, cx| {
                    this.dirty = true;
                    this.error = Some(t!("settings-could-not-save", error = error));
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn queue_save(&mut self) {
        if let Some(path) = config_path() {
            self.save.replace(path, self.config.to_json());
            self.dirty = false;
        }
    }

    fn theme(&self) -> WallpaperThemeOverride {
        WallpaperThemeOverride {
            wallpaper_active: self.mode() == DisplayMode::Wallpaper && self.current.is_some(),
            solid_black: self.mode() == DisplayMode::SolidBlack,
            accent: self.effective_accent(),
        }
    }

    fn update_theme(&self, cx: &mut Context<Self>) {
        let next = self.theme();
        if cx.global::<WallpaperThemeOverride>() != &next {
            cx.set_global(next);
            crate::settings::apply_theme(cx);
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.defer_save(cx);
        self.update_theme(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_or_missing_wallpaper_falls_back_to_the_normal_theme() {
        let mut store = WallpaperStore::default();
        store.config.mode = DisplayMode::Wallpaper;
        store.config.selected = Some("missing.png".into());
        assert!(store.desired_image().is_none());
        assert_eq!(store.theme(), WallpaperThemeOverride::default());
        store.config.mode = DisplayMode::SolidBlack;
        assert!(store.theme().solid_black);
        assert!(store.current_image().is_none());
    }

    #[test]
    fn empty_gallery_has_a_stable_first_page() {
        let store = WallpaperStore {
            gallery_page: 8,
            ..Default::default()
        };
        assert_eq!(store.page_count(), 1);
        assert_eq!(store.gallery_page(), 0);
        assert!(store.page_items().is_empty());
    }
}
