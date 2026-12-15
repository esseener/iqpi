//! [INPUT]: config 保存的压暗值、图库路径和当前已解码的图片。
//! [OUTPUT]: 提供默认值、统一开关、单图开关和渲染用压暗值。
//! [POS]: 按完整路径绑定单图偏好。只重绘遮罩，复用壁纸和玻璃纹理。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::{collections::HashSet, path::Path};

use gpui::Context;

use super::config::{ImageDim, PersistedConfig};
use super::{DisplayMode, MAX_DIM, MAX_IMAGES, WallpaperStore};

impl PersistedConfig {
    /// 仅在用户移除来源后清理。磁盘暂时离线或刷新图库时保留偏好。
    pub(super) fn retain_source_dims(&mut self) {
        if self.dims.is_empty() {
            return;
        }
        let direct: HashSet<_> = self.direct_files.iter().collect();
        self.dims.retain(|path, _| {
            direct.contains(path)
                || path
                    .parent()
                    .is_some_and(|dir| self.folders.iter().any(|p| p == dir))
        });
    }

    fn dim_for(&self, path: &Path) -> u8 {
        if !self.uniform_dim
            && let Some(dim) = self.dims.get(path)
            && dim.enabled
        {
            return dim.percent;
        }
        self.dim
    }
}

impl WallpaperStore {
    pub(crate) fn default_dim(&self) -> u8 {
        self.config.dim
    }

    pub(crate) fn uniform_dim(&self) -> bool {
        self.config.uniform_dim
    }

    /// 统一开关不改变单张图片的开关和数值。
    pub(crate) fn image_dim(&self, path: &Path) -> Option<u8> {
        self.config
            .dims
            .get(path)
            .filter(|dim| dim.enabled)
            .map(|dim| dim.percent)
    }

    /// 选图到解码完成之间仍显示旧图。玻璃和背景都读取同一张已上屏的图片。
    pub(crate) fn current_dim(&self) -> u8 {
        self.current
            .as_ref()
            .map_or(self.default_dim(), |(path, _)| self.config.dim_for(path))
    }

    fn dim_changed(&mut self, previous: u8, cx: &mut Context<Self>) {
        if self.current.is_some() && previous != self.current_dim() {
            cx.refresh_windows();
        }
        self.defer_save(cx);
        cx.notify();
    }

    pub(crate) fn set_dim(&mut self, value: u8, cx: &mut Context<Self>) {
        let value = value.min(MAX_DIM);
        if self.config.dim != value {
            let previous = self.current_dim();
            self.config.dim = value;
            self.dim_changed(previous, cx);
        }
    }

    pub(crate) fn set_uniform_dim(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.config.uniform_dim != enabled {
            let previous = self.current_dim();
            self.config.uniform_dim = enabled;
            self.dim_changed(previous, cx);
        }
    }

    fn can_edit_dim(&self, path: &Path) -> bool {
        !self.uniform_dim()
            && self.mode() == DisplayMode::Wallpaper
            && self.selected_path() == Some(path)
            && !self.failed.contains(path)
    }

    fn toggle_dim(&mut self, path: &Path) -> bool {
        if !self.can_edit_dim(path) || self.library.find(path).is_none() {
            return false;
        }
        if let Some(dim) = self.config.dims.get_mut(path) {
            dim.enabled = !dim.enabled;
            return true;
        }
        // 文件夹内容长期变化时，只在达到图库上限后回收已离开图库的记录。
        if self.config.dims.len() >= MAX_IMAGES {
            let visible: HashSet<_> = self.library.items.iter().map(|item| &item.path).collect();
            self.config.dims.retain(|key, _| visible.contains(key));
        }
        self.config.dims.insert(
            path.to_owned(),
            ImageDim {
                percent: self.default_dim(),
                enabled: true,
            },
        );
        true
    }

    pub(crate) fn toggle_image_dim(&mut self, path: &Path, cx: &mut Context<Self>) {
        let previous = self.current_dim();
        if self.toggle_dim(path) {
            self.dim_changed(previous, cx);
        }
    }

    /// 拖动始终绑定按下时的路径。快速切图或解码回退后丢弃过期事件。
    fn adjust_image(&mut self, path: &Path, percent: u8) -> bool {
        let percent = percent.min(MAX_DIM);
        if self.can_edit_dim(path)
            && let Some(dim) = self.config.dims.get_mut(path)
            && dim.enabled
            && dim.percent != percent
        {
            dim.percent = percent;
            return true;
        }
        false
    }

    pub(crate) fn set_image_dim(&mut self, path: &Path, value: u8, cx: &mut Context<Self>) {
        let previous = self.current_dim();
        if self.adjust_image(path, value) {
            self.dim_changed(previous, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wallpaper::{GlassSettings, Library, decoder};

    #[test]
    fn same_filename_in_different_sources_keeps_independent_values() {
        let first = Path::new("相册/海边.jpg");
        let second = Path::new("风景/海边.jpg");
        let mut config = PersistedConfig {
            dim: 60,
            folders: vec!["相册".into(), "风景".into()],
            direct_files: vec![first.to_owned()],
            ..Default::default()
        };
        for (path, percent) in [(first, 0), (second, 88)] {
            config.dims.insert(
                path.to_owned(),
                ImageDim {
                    percent,
                    enabled: true,
                },
            );
        }
        assert_eq!(config.dim_for(first), 0);
        assert_eq!(config.dim_for(second), 88);
        assert_eq!(config.dim_for(Path::new("其他/海边.jpg")), 60);
        config.uniform_dim = true;
        config.dim = 28;
        assert_eq!(config.dim_for(first), 28);
        assert_eq!(config.dim_for(second), 28);
        config.uniform_dim = false;
        config.folders.clear();
        config.retain_source_dims();
        assert_eq!(config.dim_for(first), 0);
        assert_eq!(config.dim_for(second), 28);
        config.direct_files.clear();
        config.retain_source_dims();
        assert!(config.dims.is_empty());
    }

    #[test]
    fn first_toggle_inherits_default_and_later_toggles_restore_the_setting() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/iqpi.png");
        let mut store = WallpaperStore::default();
        store.config.dim = 47;
        store.config.mode = DisplayMode::Wallpaper;
        store.config.selected = Some(path.clone());
        store.library = Library::scan(std::slice::from_ref(&path), &[]);
        assert!(!store.adjust_image(&path, 34));
        assert!(store.toggle_dim(&path));
        assert_eq!(store.image_dim(&path), Some(47));
        assert!(store.adjust_image(&path, 255));
        assert_eq!(store.image_dim(&path), Some(MAX_DIM));
        assert!(!store.adjust_image(&path, MAX_DIM));
        assert!(store.toggle_dim(&path));
        store.config.dim = 23;
        assert_eq!(store.image_dim(&path), None);
        assert_eq!(store.config.dim_for(&path), 23);
        assert!(!store.adjust_image(&path, 10));
        assert!(store.toggle_dim(&path));
        assert_eq!(store.config.dim_for(&path), MAX_DIM);
        store.config.uniform_dim = true;
        assert!(!store.toggle_dim(&path));
        assert!(!store.adjust_image(&path, 8));
        assert_eq!(store.config.dim_for(&path), 23);
        store.config.uniform_dim = false;
        assert_eq!(store.config.dim_for(&path), MAX_DIM);
    }

    #[test]
    fn switching_during_decode_keeps_old_dim_and_rejects_stale_drag() {
        let path = std::env::temp_dir().join(format!("iqpi-dim-{}.png", std::process::id()));
        image::RgbaImage::new(12, 8).save(&path).unwrap();
        let image = decoder::wallpaper(&path, (12, 8), GlassSettings::default()).unwrap();
        std::fs::remove_file(&path).unwrap();
        let next = Path::new("next.png");
        let mut store = WallpaperStore::default();
        store.config.mode = DisplayMode::Wallpaper;
        store.config.selected = Some(next.to_owned());
        store.config.dims.insert(
            path.clone(),
            ImageDim {
                percent: 11,
                enabled: true,
            },
        );
        store.config.dims.insert(
            next.to_owned(),
            ImageDim {
                percent: 73,
                enabled: true,
            },
        );
        store.current = Some((path.clone(), image));
        assert_eq!(store.current_dim(), 11);
        assert!(!store.adjust_image(&path, 34));
        assert!(store.adjust_image(next, 85));
        assert_eq!(store.current_dim(), 11);
        store.current.as_mut().unwrap().0 = next.to_owned();
        assert_eq!(store.current_dim(), 85);
        store.failed.insert(next.to_owned());
        assert!(!store.adjust_image(next, 30));
    }
}
