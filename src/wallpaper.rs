//! Native lightweight wallpaper engine for iqpi (pure Rust + GPUI).
//!
//! Mirrors the core principles of Hermes's `umi-wallpaper`:
//! - References external folders / local image files directly without copying
//!   originals to disk (0-byte image duplication).
//! - Supports PNG, JPG/JPEG, WebP (<= 16 MiB per file, up to 8 folders / 2000
//!   images, top-level files only).
//! - Per-image darkening mask (0..=95%, default 58%), fit modes
//!   (cover/contain/stretch), automatic timed rotation, and 36-bin HSL accent
//!   color extraction from a 48x48 sample.
//! - Frees replaced GPU textures via `cx.drop_image` immediately so steady-state
//!   memory stays minimal even with large wallpaper libraries.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use gpui::{App, AppContext, Context, Entity, Global, Hsla, ObjectFit, RenderImage, Task, rgba};
use serde_json::{Value, json};

pub const MAX_FOLDERS: usize = 8;
pub const MAX_IMAGES: usize = 2000;
pub const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
pub const DEFAULT_DIM: u8 = 58;
pub const MAX_DIM: u8 = 95;
pub const DEFAULT_ROTATION_MINUTES: u32 = 30;
pub const GALLERY_PAGE_SIZE: usize = 12;

/// Cap decoded wallpaper longest edge to keep GPU atlas & RAM lightweight
/// while staying crisp on 2K/4K displays.
const MAX_DECODE_DIMENSION: u32 = 2560;
const THUMB_WIDTH: u32 = 176;
const THUMB_HEIGHT: u32 = 104;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WallpaperFit {
    #[default]
    Cover,
    Contain,
    Stretch,
}

impl WallpaperFit {
    pub fn key(self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Contain => "contain",
            Self::Stretch => "stretch",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "contain" => Self::Contain,
            "stretch" => Self::Stretch,
            _ => Self::Cover,
        }
    }

    pub fn object_fit(self) -> ObjectFit {
        match self {
            Self::Cover => ObjectFit::Cover,
            Self::Contain => ObjectFit::Contain,
            Self::Stretch => ObjectFit::Fill,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccentMode {
    #[default]
    Wallpaper,
    Theme,
}

impl AccentMode {
    pub fn key(self) -> &'static str {
        match self {
            Self::Wallpaper => "wallpaper",
            Self::Theme => "theme",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "theme" => Self::Theme,
            _ => Self::Wallpaper,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayMode {
    /// Normal iqpi theme (wallpaper disabled).
    #[default]
    Normal,
    /// Translucent frameless layout over the selected wallpaper.
    Wallpaper,
    /// Pure black surface without wallpaper (library kept intact).
    SolidBlack,
}

impl DisplayMode {
    pub fn key(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Wallpaper => "wallpaper",
            Self::SolidBlack => "solid_black",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "wallpaper" => Self::Wallpaper,
            "solid_black" => Self::SolidBlack,
            _ => Self::Normal,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WallpaperFolder {
    pub path: PathBuf,
    pub name: String,
    pub count: usize,
    pub missing: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WallpaperItem {
    pub path: PathBuf,
    pub name: String,
    /// Owning folder path if discovered from a connected folder; `None` for
    /// directly referenced individual files.
    pub folder: Option<PathBuf>,
    pub size: u64,
}

#[derive(Clone, Debug)]
struct PersistedConfig {
    mode: DisplayMode,
    folders: Vec<PathBuf>,
    direct_files: Vec<PathBuf>,
    selected: Option<PathBuf>,
    dims: HashMap<PathBuf, u8>,
    fit: WallpaperFit,
    rotation_enabled: bool,
    rotation_minutes: u32,
    accent_mode: AccentMode,
}

impl Default for PersistedConfig {
    fn default() -> Self {
        Self {
            mode: DisplayMode::Normal,
            folders: Vec::new(),
            direct_files: Vec::new(),
            selected: None,
            dims: HashMap::new(),
            fit: WallpaperFit::Cover,
            rotation_enabled: false,
            rotation_minutes: DEFAULT_ROTATION_MINUTES,
            accent_mode: AccentMode::Wallpaper,
        }
    }
}

struct DecodedWallpaper {
    path: PathBuf,
    image: Arc<RenderImage>,
    accent: Option<Hsla>,
    accent_hex: Option<String>,
}

struct GlobalWallpaper(Entity<WallpaperStore>);

impl Global for GlobalWallpaper {}

/// Snapshot of wallpaper theme flags read by `settings::apply_theme_for`
/// without re-borrowing the `WallpaperStore` entity.
#[derive(Clone, Copy, Debug, Default)]
pub struct WallpaperThemeOverride {
    pub wallpaper_active: bool,
    pub solid_black: bool,
    pub accent: Option<Hsla>,
}

impl Global for WallpaperThemeOverride {}

/// Shared wallpaper state & lightweight image controller.
pub struct WallpaperStore {
    config: PersistedConfig,
    folders: Vec<WallpaperFolder>,
    items: Vec<WallpaperItem>,
    current_path: Option<PathBuf>,
    current_image: Option<Arc<RenderImage>>,
    accent: Option<Hsla>,
    accent_hex: Option<String>,
    status: Option<String>,
    error: Option<String>,
    gallery_page: usize,
    gallery_open: bool,
    thumbs: HashMap<PathBuf, Arc<RenderImage>>,
    thumb_loading: HashSet<PathBuf>,
    last_scan: Option<Instant>,
    decode_generation: u64,
    _decode_task: Task<()>,
    _thumb_task: Task<()>,
    _rotation_task: Task<()>,
}

impl WallpaperStore {
    pub fn init(cx: &mut App) {
        let store = cx.new(|cx| {
            let config = load_config();
            let mut this = Self {
                config,
                folders: Vec::new(),
                items: Vec::new(),
                current_path: None,
                current_image: None,
                accent: None,
                accent_hex: None,
                status: None,
                error: None,
                gallery_page: 0,
                gallery_open: false,
                thumbs: HashMap::new(),
                thumb_loading: HashSet::new(),
                last_scan: None,
                decode_generation: 0,
                _decode_task: Task::ready(()),
                _thumb_task: Task::ready(()),
                _rotation_task: Task::ready(()),
            };
            this.scan_sources(true, cx);
            this.sync_theme_override(cx);
            this.ensure_active_image(cx);
            this.arm_rotation(cx);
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

    /// True when wallpaper backdrop & translucent theme are actively rendered.
    pub fn is_wallpaper_active(&self) -> bool {
        self.config.mode == DisplayMode::Wallpaper && self.current_image.is_some()
    }

    pub fn is_solid_black(&self) -> bool {
        self.config.mode == DisplayMode::SolidBlack
            || (self.config.mode == DisplayMode::Wallpaper && self.current_image.is_none())
    }

    pub fn current_image(&self) -> Option<Arc<RenderImage>> {
        if self.config.mode == DisplayMode::Wallpaper {
            self.current_image.clone()
        } else {
            None
        }
    }

    pub fn fit(&self) -> WallpaperFit {
        self.config.fit
    }

    pub fn accent_mode(&self) -> AccentMode {
        self.config.accent_mode
    }

    /// Accent color to apply to theme when wallpaper or solid mode uses
    /// wallpaper-extracted accent.
    pub fn effective_accent(&self) -> Option<Hsla> {
        if self.config.mode == DisplayMode::Wallpaper
            && self.config.accent_mode == AccentMode::Wallpaper
        {
            self.accent
        } else {
            None
        }
    }

    pub fn accent_hex(&self) -> Option<&str> {
        self.accent_hex.as_deref()
    }

    pub fn selected_path(&self) -> Option<&Path> {
        self.config.selected.as_deref()
    }

    pub fn selected_item(&self) -> Option<&WallpaperItem> {
        let path = self.config.selected.as_ref()?;
        self.items.iter().find(|item| &item.path == path)
    }

    pub fn current_dim(&self) -> u8 {
        self.config
            .selected
            .as_ref()
            .and_then(|path| self.config.dims.get(path).copied())
            .unwrap_or(DEFAULT_DIM)
            .min(MAX_DIM)
    }

    pub fn folders(&self) -> &[WallpaperFolder] {
        &self.folders
    }

    pub fn items(&self) -> &[WallpaperItem] {
        &self.items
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
        self.items.len().div_ceil(GALLERY_PAGE_SIZE).max(1)
    }

    pub fn page_items(&self) -> &[WallpaperItem] {
        let page = self.gallery_page();
        let start = page * GALLERY_PAGE_SIZE;
        let end = (start + GALLERY_PAGE_SIZE).min(self.items.len());
        if start < end {
            &self.items[start..end]
        } else {
            &[]
        }
    }

    pub fn thumbnail(&self, path: &Path) -> Option<Arc<RenderImage>> {
        self.thumbs.get(path).cloned()
    }

    /// Called when the Settings page opens/closes so thumbnails are only held
    /// in memory while the gallery is visible.
    pub fn set_gallery_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.gallery_open == open {
            return;
        }
        self.gallery_open = open;
        if open {
            self.scan_sources(false, cx);
            self.load_visible_thumbnails(cx);
        } else {
            self.clear_thumbnails(cx);
        }
    }

    pub fn set_gallery_page(&mut self, page: usize, cx: &mut Context<Self>) {
        let clamped = page.min(self.page_count().saturating_sub(1));
        if clamped == self.gallery_page {
            return;
        }
        self.gallery_page = clamped;
        self.clear_thumbnails(cx);
        if self.gallery_open {
            self.load_visible_thumbnails(cx);
        }
        cx.notify();
    }

    pub fn set_mode(&mut self, mode: DisplayMode, cx: &mut Context<Self>) {
        if self.config.mode == mode {
            return;
        }
        self.config.mode = mode;
        self.error = None;
        if mode != DisplayMode::Wallpaper
            && let Some(old) = self.current_image.take()
        {
            cx.drop_image(old, None);
            self.current_path = None;
        } else {
            self.ensure_active_image(cx);
        }
        self.save_and_refresh(cx);
        self.arm_rotation(cx);
    }

    pub fn set_fit(&mut self, fit: WallpaperFit, cx: &mut Context<Self>) {
        if self.config.fit == fit {
            return;
        }
        self.config.fit = fit;
        self.save_and_refresh(cx);
    }

    pub fn set_accent_mode(&mut self, mode: AccentMode, cx: &mut Context<Self>) {
        if self.config.accent_mode == mode {
            return;
        }
        self.config.accent_mode = mode;
        self.save_and_refresh(cx);
    }

    pub fn set_current_dim(&mut self, dim: u8, cx: &mut Context<Self>) {
        let dim = dim.min(MAX_DIM);
        let Some(selected) = self.config.selected.clone() else {
            return;
        };
        if self.config.dims.get(&selected).copied() == Some(dim) {
            return;
        }
        self.config.dims.insert(selected, dim);
        self.save_config();
        cx.notify();
    }

    pub fn set_rotation(&mut self, enabled: bool, minutes: u32, cx: &mut Context<Self>) {
        let minutes = minutes.clamp(1, 1440);
        self.config.rotation_enabled = enabled;
        self.config.rotation_minutes = minutes;
        self.save_config();
        self.arm_rotation(cx);
        cx.notify();
    }

    pub fn select(&mut self, path: PathBuf, activate: bool, cx: &mut Context<Self>) {
        self.config.selected = Some(path);
        if activate {
            self.config.mode = DisplayMode::Wallpaper;
        }
        self.error = None;
        self.ensure_active_image(cx);
        self.save_and_refresh(cx);
        self.arm_rotation(cx);
    }

    pub fn advance(&mut self, cx: &mut Context<Self>) {
        self.scan_sources(false, cx);
        if self.items.len() < 2 {
            return;
        }
        let next_index = self
            .config
            .selected
            .as_ref()
            .and_then(|sel| self.items.iter().position(|item| &item.path == sel))
            .map(|idx| (idx + 1) % self.items.len())
            .unwrap_or(0);
        let next_path = self.items[next_index].path.clone();
        self.select(next_path, true, cx);
    }

    pub fn connect_folders(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let mut added = 0usize;
        for path in paths {
            if self.config.folders.len() >= MAX_FOLDERS {
                self.error = Some(t!("wallpaper-too-many-folders", max = MAX_FOLDERS));
                break;
            }
            let canonical = crate::platform::canonical(&path).unwrap_or(path);
            if !canonical.is_dir() || self.config.folders.contains(&canonical) {
                continue;
            }
            self.config.folders.push(canonical);
            added += 1;
        }
        if added > 0 {
            self.error = None;
            self.scan_sources(true, cx);
            if self.config.selected.is_none()
                && let Some(first) = self.items.first()
            {
                self.config.selected = Some(first.path.clone());
                self.config.mode = DisplayMode::Wallpaper;
            }
            self.ensure_active_image(cx);
            self.save_and_refresh(cx);
            self.arm_rotation(cx);
            if self.gallery_open {
                self.clear_thumbnails(cx);
                self.load_visible_thumbnails(cx);
            }
        }
    }

    pub fn disconnect_folder(&mut self, folder: &Path, cx: &mut Context<Self>) {
        let before = self.config.folders.len();
        self.config.folders.retain(|item| item != folder);
        if self.config.folders.len() == before {
            return;
        }
        self.scan_sources(true, cx);
        self.reconcile_selection(cx);
        self.save_and_refresh(cx);
        self.arm_rotation(cx);
        if self.gallery_open {
            self.clear_thumbnails(cx);
            self.load_visible_thumbnails(cx);
        }
    }

    pub fn add_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let mut first_added = None;
        for path in paths {
            let canonical = crate::platform::canonical(&path).unwrap_or(path);
            if !is_supported_image_file(&canonical) {
                continue;
            }
            if !self.config.direct_files.contains(&canonical) {
                self.config.direct_files.push(canonical.clone());
            }
            if first_added.is_none() {
                first_added = Some(canonical);
            }
        }
        if let Some(target) = first_added {
            self.error = None;
            self.scan_sources(true, cx);
            self.config.selected = Some(target);
            self.config.mode = DisplayMode::Wallpaper;
            self.ensure_active_image(cx);
            self.save_and_refresh(cx);
            self.arm_rotation(cx);
            if self.gallery_open {
                self.clear_thumbnails(cx);
                self.load_visible_thumbnails(cx);
            }
        }
    }

    pub fn remove_direct_file(&mut self, path: &Path, cx: &mut Context<Self>) {
        let before = self.config.direct_files.len();
        self.config.direct_files.retain(|item| item != path);
        if self.config.direct_files.len() == before {
            return;
        }
        self.scan_sources(true, cx);
        self.reconcile_selection(cx);
        self.save_and_refresh(cx);
        self.arm_rotation(cx);
        if self.gallery_open {
            self.clear_thumbnails(cx);
            self.load_visible_thumbnails(cx);
        }
    }

    pub fn refresh_folders(&mut self, force: bool, cx: &mut Context<Self>) {
        self.scan_sources(force, cx);
        self.reconcile_selection(cx);
        self.ensure_active_image(cx);
        if self.gallery_open {
            self.clear_thumbnails(cx);
            self.load_visible_thumbnails(cx);
        }
        self.save_and_refresh(cx);
        self.arm_rotation(cx);
    }

    /// Scans connected folders and direct image references. Debounced unless
    /// `force` is true so window reactivation does not hit disk repeatedly.
    fn scan_sources(&mut self, force: bool, _cx: &mut Context<Self>) {
        if !force
            && self
                .last_scan
                .is_some_and(|at| at.elapsed() < Duration::from_secs(3))
        {
            return;
        }
        self.last_scan = Some(Instant::now());

        let mut folders_out = Vec::new();
        let mut items_out = Vec::new();
        let mut seen = HashSet::new();

        for file in &self.config.direct_files {
            if items_out.len() >= MAX_IMAGES {
                break;
            }
            if let Ok(meta) = fs::metadata(file)
                && meta.is_file()
                && meta.len() >= 1
                && meta.len() <= MAX_FILE_BYTES
                && is_supported_image_extension(file)
                && seen.insert(file.clone())
            {
                items_out.push(WallpaperItem {
                    name: stem_name(file),
                    path: file.clone(),
                    folder: None,
                    size: meta.len(),
                });
            }
        }

        for folder in &self.config.folders {
            let name = folder
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| folder.display().to_string());
            let Ok(entries) = fs::read_dir(folder) else {
                folders_out.push(WallpaperFolder {
                    path: folder.clone(),
                    name,
                    count: 0,
                    missing: true,
                });
                continue;
            };
            let mut candidates: Vec<(PathBuf, u64)> = Vec::new();
            for entry in entries.flatten() {
                let path = entry.path();
                if !is_supported_image_extension(&path) {
                    continue;
                }
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if meta.is_file() && meta.len() >= 1 && meta.len() <= MAX_FILE_BYTES {
                    candidates.push((path, meta.len()));
                }
            }
            candidates.sort_by(|a, b| a.0.cmp(&b.0));
            let mut added = 0usize;
            for (path, size) in candidates {
                if items_out.len() >= MAX_IMAGES {
                    break;
                }
                if seen.insert(path.clone()) {
                    items_out.push(WallpaperItem {
                        name: stem_name(&path),
                        path,
                        folder: Some(folder.clone()),
                        size,
                    });
                    added += 1;
                }
            }
            folders_out.push(WallpaperFolder {
                path: folder.clone(),
                name,
                count: added,
                missing: false,
            });
        }

        self.folders = folders_out;
        self.items = items_out;
        let max_page = self.page_count().saturating_sub(1);
        if self.gallery_page > max_page {
            self.gallery_page = max_page;
        }
        self.status = Some(t!("wallpaper-library-count", count = self.items.len()));
    }

    fn reconcile_selection(&mut self, cx: &mut Context<Self>) {
        if let Some(selected) = &self.config.selected
            && self.items.iter().any(|item| &item.path == selected)
        {
            return;
        }
        self.config.selected = self.items.first().map(|item| item.path.clone());
        if self.config.selected.is_none()
            && let Some(old) = self.current_image.take()
        {
            cx.drop_image(old, None);
            self.current_path = None;
            self.accent = None;
            self.accent_hex = None;
        }
    }

    fn ensure_active_image(&mut self, cx: &mut Context<Self>) {
        if self.config.mode != DisplayMode::Wallpaper {
            return;
        }
        let Some(target) = self.config.selected.clone() else {
            if let Some(old) = self.current_image.take() {
                cx.drop_image(old, None);
            }
            self.current_path = None;
            self.accent = None;
            self.accent_hex = None;
            return;
        };
        if self.current_path.as_ref() == Some(&target) && self.current_image.is_some() {
            return;
        }
        self.decode_generation += 1;
        let generation = self.decode_generation;
        let decode = cx.background_spawn(async move { decode_wallpaper(&target) });
        self._decode_task = cx.spawn(async move |this, cx| {
            let result = decode.await;
            this.update(cx, |this, cx| {
                if this.decode_generation != generation {
                    if let Ok(decoded) = result {
                        cx.drop_image(decoded.image, None);
                    }
                    return;
                }
                match result {
                    Ok(decoded) => {
                        if let Some(old) = this.current_image.replace(decoded.image) {
                            cx.drop_image(old, None);
                        }
                        this.current_path = Some(decoded.path);
                        this.accent = decoded.accent;
                        this.accent_hex = decoded.accent_hex;
                        this.error = None;
                        this.sync_theme_override(cx);
                        crate::settings::apply_theme(cx);
                        cx.notify();
                    }
                    Err(error) => {
                        this.error = Some(error);
                        cx.notify();
                    }
                }
            })
            .ok();
        });
    }

    fn clear_thumbnails(&mut self, cx: &mut Context<Self>) {
        self._thumb_task = Task::ready(());
        self.thumb_loading.clear();
        for (_, image) in self.thumbs.drain() {
            cx.drop_image(image, None);
        }
    }

    fn load_visible_thumbnails(&mut self, cx: &mut Context<Self>) {
        let missing: Vec<PathBuf> = self
            .page_items()
            .iter()
            .map(|item| item.path.clone())
            .filter(|path| !self.thumbs.contains_key(path) && !self.thumb_loading.contains(path))
            .collect();
        if missing.is_empty() {
            return;
        }
        for path in &missing {
            self.thumb_loading.insert(path.clone());
        }
        let work = cx.background_spawn(async move {
            let mut decoded = Vec::with_capacity(missing.len());
            for path in missing {
                if let Ok(image) = decode_thumbnail(&path) {
                    decoded.push((path, image));
                }
            }
            decoded
        });
        self._thumb_task = cx.spawn(async move |this, cx| {
            let results = work.await;
            this.update(cx, |this, cx| {
                if !this.gallery_open {
                    for (_, image) in results {
                        cx.drop_image(image, None);
                    }
                    return;
                }
                let visible: HashSet<PathBuf> = this
                    .page_items()
                    .iter()
                    .map(|item| item.path.clone())
                    .collect();
                for (path, image) in results {
                    this.thumb_loading.remove(&path);
                    if visible.contains(&path) {
                        if let Some(old) = this.thumbs.insert(path, image) {
                            cx.drop_image(old, None);
                        }
                    } else {
                        cx.drop_image(image, None);
                    }
                }
                cx.notify();
            })
            .ok();
        });
    }

    fn arm_rotation(&mut self, cx: &mut Context<Self>) {
        self._rotation_task = Task::ready(());
        if self.config.mode != DisplayMode::Wallpaper
            || !self.config.rotation_enabled
            || self.items.len() < 2
        {
            return;
        }
        let delay = Duration::from_secs(u64::from(self.config.rotation_minutes.clamp(1, 1440)) * 60);
        self._rotation_task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |this, cx| {
                if this.config.mode == DisplayMode::Wallpaper
                    && this.config.rotation_enabled
                    && this.items.len() >= 2
                {
                    this.advance(cx);
                }
            })
            .ok();
        });
    }

    fn save_config(&self) {
        let Some(path) = config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let dims: serde_json::Map<String, Value> = self
            .config
            .dims
            .iter()
            .map(|(k, v)| (k.to_string_lossy().into_owned(), json!(v)))
            .collect();
        let data = json!({
            "version": 1,
            "mode": self.config.mode.key(),
            "folders": self.config.folders.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>(),
            "directFiles": self.config.direct_files.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>(),
            "selected": self.config.selected.as_ref().map(|p| p.to_string_lossy().into_owned()),
            "dims": dims,
            "fit": self.config.fit.key(),
            "rotation": {
                "enabled": self.config.rotation_enabled,
                "minutes": self.config.rotation_minutes,
            },
            "accentMode": self.config.accent_mode.key(),
        });
        if let Ok(bytes) = serde_json::to_vec_pretty(&data) {
            let _ = fs::write(path, bytes);
        }
    }

    fn sync_theme_override(&self, cx: &mut Context<Self>) {
        cx.set_global(WallpaperThemeOverride {
            wallpaper_active: self.is_wallpaper_active(),
            solid_black: self.is_solid_black(),
            accent: self.effective_accent(),
        });
    }

    fn save_and_refresh(&self, cx: &mut Context<Self>) {
        self.save_config();
        self.sync_theme_override(cx);
        crate::settings::apply_theme(cx);
        cx.notify();
    }
}

fn config_path() -> Option<PathBuf> {
    Some(crate::sessions::app_data_directory()?.join("wallpaper.json"))
}

fn load_config() -> PersistedConfig {
    let Some(path) = config_path() else {
        return PersistedConfig::default();
    };
    let Ok(bytes) = fs::read(path) else {
        return PersistedConfig::default();
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return PersistedConfig::default();
    };
    let mut config = PersistedConfig::default();
    if let Some(mode) = value["mode"].as_str() {
        config.mode = DisplayMode::from_key(mode);
    }
    if let Some(folders) = value["folders"].as_array() {
        config.folders = folders
            .iter()
            .filter_map(|v| v.as_str())
            .map(PathBuf::from)
            .take(MAX_FOLDERS)
            .collect();
    }
    if let Some(files) = value["directFiles"].as_array() {
        config.direct_files = files
            .iter()
            .filter_map(|v| v.as_str())
            .map(PathBuf::from)
            .take(MAX_IMAGES)
            .collect();
    }
    config.selected = value["selected"].as_str().map(PathBuf::from);
    if let Some(dims) = value["dims"].as_object() {
        for (k, v) in dims {
            if let Some(num) = v.as_u64() {
                config.dims.insert(PathBuf::from(k), (num as u8).min(MAX_DIM));
            }
        }
    }
    if let Some(fit) = value["fit"].as_str() {
        config.fit = WallpaperFit::from_key(fit);
    }
    config.rotation_enabled = value["rotation"]["enabled"].as_bool().unwrap_or(false);
    config.rotation_minutes = value["rotation"]["minutes"]
        .as_u64()
        .map(|m| (m as u32).clamp(1, 1440))
        .unwrap_or(DEFAULT_ROTATION_MINUTES);
    if let Some(accent) = value["accentMode"].as_str() {
        config.accent_mode = AccentMode::from_key(accent);
    }
    config
}

fn is_supported_image_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp"))
}

fn is_supported_image_file(path: &Path) -> bool {
    is_supported_image_extension(path)
        && fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() >= 1 && m.len() <= MAX_FILE_BYTES)
}

fn stem_name(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

fn decode_wallpaper(path: &Path) -> Result<DecodedWallpaper, String> {
    let meta = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(t!("wallpaper-file-too-large"));
    }
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let decoded = image::load_from_memory(&bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;

    // Sample a 48x48 RGB image for fast HSL accent extraction before BGRA swap.
    let sample = decoded
        .resize_exact(48, 48, image::imageops::FilterType::Triangle)
        .into_rgba8();
    let (accent, accent_hex) = extract_accent_from_rgba(sample.as_raw());

    let resized = if decoded.width() > MAX_DECODE_DIMENSION || decoded.height() > MAX_DECODE_DIMENSION
    {
        decoded.resize(
            MAX_DECODE_DIMENSION,
            MAX_DECODE_DIMENSION,
            image::imageops::FilterType::Triangle,
        )
    } else {
        decoded
    };
    let mut pixels = resized.into_rgba8();
    // GPUI textures are BGRA.
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let image = Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]));
    Ok(DecodedWallpaper {
        path: path.to_path_buf(),
        image,
        accent,
        accent_hex,
    })
}

fn decode_thumbnail(path: &Path) -> Result<Arc<RenderImage>, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let decoded = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
    let thumb = decoded.thumbnail(THUMB_WIDTH, THUMB_HEIGHT);
    let mut pixels = thumb.into_rgba8();
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

/// 36-bin HSL hue cluster accent extraction (ported from Hermes `umi-wallpaper`).
/// Normalizes relative luminance to ~0.34 so the accent reads cleanly on dark
/// translucent surfaces for text, borders, and active toggles.
pub fn extract_accent_from_rgba(pixels: &[u8]) -> (Option<Hsla>, Option<String>) {
    #[derive(Clone, Copy, Default)]
    struct Bin {
        weight: f64,
        x: f64,
        y: f64,
        saturation: f64,
    }

    let mut bins = [Bin::default(); 36];
    let mut colored = 0usize;
    let total_pixels = pixels.len() / 4;

    for px in pixels.chunks_exact(4) {
        if px[3] < 128 {
            continue;
        }
        let r = f64::from(px[0]) / 255.0;
        let g = f64::from(px[1]) / 255.0;
        let b = f64::from(px[2]) / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let light = (max + min) * 0.5;
        if delta < 0.04 || !(0.08..=0.92).contains(&light) {
            continue;
        }
        let saturation = delta / (1.0 - (2.0 * light - 1.0).abs());
        if saturation < 0.16 {
            continue;
        }
        let mut hue = if (max - r).abs() < f64::EPSILON {
            ((g - b) / delta) % 6.0
        } else if (max - g).abs() < f64::EPSILON {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        } * 60.0;
        hue = (hue + 360.0) % 360.0;
        let weight = saturation * (0.5 + 0.5 * (1.0 - (2.0 * light - 1.0).abs()));
        let idx = ((hue / 10.0).floor() as usize).min(35);
        let rad = hue.to_radians();
        bins[idx].weight += weight;
        bins[idx].x += rad.cos() * weight;
        bins[idx].y += rad.sin() * weight;
        bins[idx].saturation += saturation * weight;
        colored += 1;
    }

    if colored < (total_pixels as f64 * 0.005).max(1.0) as usize {
        return (None, None);
    }

    let mut winner = 0usize;
    let mut best = 0.0f64;
    for i in 0..36 {
        let score = bins[(i + 35) % 36].weight + bins[i].weight + bins[(i + 1) % 36].weight;
        if score > best {
            best = score;
            winner = i;
        }
    }
    if best <= 0.0 {
        return (None, None);
    }

    let cluster = [bins[(winner + 35) % 36], bins[winner], bins[(winner + 1) % 36]];
    let sum_x: f64 = cluster.iter().map(|b| b.x).sum();
    let sum_y: f64 = cluster.iter().map(|b| b.y).sum();
    let sum_sat: f64 = cluster.iter().map(|b| b.saturation).sum();
    let hue = (sum_y.atan2(sum_x).to_degrees() + 360.0) % 360.0;
    let saturation = (sum_sat / best).clamp(0.35, 0.72);

    // Binary search lightness for relative luminance ~0.32 (crisp on dark surfaces).
    let mut low = 0.0f64;
    let mut high = 1.0f64;
    for _ in 0..16 {
        let mid = (low + high) * 0.5;
        let rgb = hsl_to_rgb(hue, saturation, mid);
        if relative_luminance(rgb) < 0.32 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let [r, g, b] = hsl_to_rgb(hue, saturation, (low + high) * 0.5);
    let hex_str = format!("#{r:02X}{g:02X}{b:02X}");
    let packed = (u32::from(r) << 24) | (u32::from(g) << 16) | (u32::from(b) << 8) | 0xff;
    (Some(rgba(packed).into()), Some(hex_str))
}

fn hsl_to_rgb(hue: f64, sat: f64, light: f64) -> [u8; 3] {
    let chroma = (1.0 - (2.0 * light - 1.0).abs()) * sat;
    let x = chroma * (1.0 - (((hue / 60.0) % 2.0) - 1.0).abs());
    let m = light - chroma * 0.5;
    let (r, g, b) = match (hue / 60.0).floor() as i32 % 6 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    [
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

fn relative_luminance([r, g, b]: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let v = f64::from(c) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// Touch timestamp helper kept for tests.
#[allow(dead_code)]
fn _keep_system_time(_: SystemTime) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_dominant_hue_and_normalizes_luminance() {
        // Pure deep teal pixels (RGB 20, 120, 160)
        let mut pixels = Vec::with_capacity(48 * 48 * 4);
        for _ in 0..(48 * 48) {
            pixels.extend_from_slice(&[20, 120, 160, 255]);
        }
        let (accent, hex) = extract_accent_from_rgba(&pixels);
        assert!(accent.is_some());
        let hex = hex.expect("hex color");
        assert!(hex.starts_with('#') && hex.len() == 7, "got {hex}");
        let r = u8::from_str_radix(&hex[1..3], 16).unwrap();
        let g = u8::from_str_radix(&hex[3..5], 16).unwrap();
        let b = u8::from_str_radix(&hex[5..7], 16).unwrap();
        assert!(b > r && g > r, "expected teal/cyan accent, got {hex}");
        let lum = relative_luminance([r, g, b]);
        assert!((0.25..=0.40).contains(&lum), "luminance out of range: {lum}");
    }

    #[test]
    fn gray_image_falls_back_to_none() {
        let mut pixels = Vec::with_capacity(16 * 16 * 4);
        for _ in 0..(16 * 16) {
            pixels.extend_from_slice(&[80, 80, 80, 255]);
        }
        assert_eq!(extract_accent_from_rgba(&pixels), (None, None));
    }
}
