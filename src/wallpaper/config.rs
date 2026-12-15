//! [INPUT]: 壁纸来源、玻璃参数、全局和逐图压暗配置。
//! [OUTPUT]: 读写版本 3。保留旧版逐图值和版本 2 的默认值。
//! [POS]: 只保存路径和显示偏好。dimming 按当前图片取值。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use gpui::ObjectFit;
use serde_json::{Value, json};
use std::{collections::HashMap, fs, path::PathBuf};

use super::{DEFAULT_DIM, DEFAULT_ROTATION_MINUTES, MAX_DIM, MAX_FOLDERS, MAX_IMAGES};

/// 两个百分比按窗口生效。旧配置的中点对应原来的磨砂外观。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlassSettings {
    pub(crate) transparency: u8,
    pub(crate) blur: u8,
}

impl Default for GlassSettings {
    fn default() -> Self {
        Self {
            transparency: 50,
            blur: 50,
        }
    }
}

impl GlassSettings {
    fn parse(value: &Value) -> Self {
        let defaults = Self::default();
        let percent = |key: &str, fallback: u8| {
            value[key]
                .as_u64()
                .map(|v| v.min(100) as u8)
                .unwrap_or(fallback)
        };
        Self {
            transparency: percent("transparency", defaults.transparency),
            blur: percent("blur", defaults.blur),
        }
    }

    pub(super) fn clamped(self) -> Self {
        Self {
            transparency: self.transparency.min(100),
            blur: self.blur.min(100),
        }
    }
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ImageDim {
    pub(super) percent: u8,
    pub(super) enabled: bool,
}

fn dim_percent(value: &Value) -> Option<u8> {
    value.as_u64().map(|n| n.min(u64::from(MAX_DIM)) as u8)
}

#[derive(Clone, Debug)]
pub(super) struct PersistedConfig {
    pub(super) mode: DisplayMode,
    pub(super) folders: Vec<PathBuf>,
    pub(super) direct_files: Vec<PathBuf>,
    pub(super) selected: Option<PathBuf>,
    /// 新壁纸沿用默认值。统一模式只暂停逐图设置。
    pub(super) dim: u8,
    pub(super) uniform_dim: bool,
    pub(super) dims: HashMap<PathBuf, ImageDim>,
    pub(super) glass: GlassSettings,
    pub(super) fit: WallpaperFit,
    pub(super) rotation_enabled: bool,
    pub(super) rotation_minutes: u32,
    pub(super) accent_mode: AccentMode,
}

impl Default for PersistedConfig {
    fn default() -> Self {
        Self {
            mode: DisplayMode::Normal,
            folders: Vec::new(),
            direct_files: Vec::new(),
            selected: None,
            dim: DEFAULT_DIM,
            uniform_dim: false,
            dims: HashMap::new(),
            glass: GlassSettings::default(),
            fit: WallpaperFit::Cover,
            rotation_enabled: false,
            rotation_minutes: DEFAULT_ROTATION_MINUTES,
            accent_mode: AccentMode::Wallpaper,
        }
    }
}

pub(super) fn config_path() -> Option<PathBuf> {
    Some(crate::sessions::app_data_directory()?.join("wallpaper.json"))
}

impl PersistedConfig {
    pub(super) fn load() -> Self {
        let Some(path) = config_path() else {
            return Self::default();
        };
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };
        serde_json::from_slice::<Value>(&bytes)
            .map(|value| Self::parse(&value))
            .unwrap_or_default()
    }

    pub(super) fn to_json(&self) -> Value {
        let dims: serde_json::Map<_, _> = self
            .dims
            .iter()
            .map(|(path, dim)| {
                (
                    path.to_string_lossy().into_owned(),
                    json!({
                        "percent": dim.percent.min(MAX_DIM),
                        "enabled": dim.enabled,
                    }),
                )
            })
            .collect();
        json!({
            "version": 3,
            "mode": self.mode.key(),
            "folders": self.folders.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>(),
            "directFiles": self.direct_files.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>(),
            "selected": self.selected.as_ref().map(|p| p.to_string_lossy().into_owned()),
            "dim": self.dim.min(MAX_DIM),
            "uniformDim": self.uniform_dim,
            "dims": dims,
            "glass": {
                "transparency": self.glass.transparency,
                "blur": self.glass.blur,
            },
            "fit": self.fit.key(),
            "rotation": {
                "enabled": self.rotation_enabled,
                "minutes": self.rotation_minutes,
            },
            "accentMode": self.accent_mode.key(),
        })
    }

    fn parse(value: &Value) -> Self {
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
        config.uniform_dim = value["uniformDim"].as_bool().unwrap_or(false);
        let default_dim = dim_percent(&value["dim"]);
        if let Some(dim) = default_dim {
            config.dim = dim;
        }
        if let Some(dims) = value["dims"].as_object() {
            // 版本 1 用路径对应数字，不含全局值。沿用旧迁移规则，同时保留其他图片。
            if default_dim.is_none() {
                config.dim = config
                    .selected
                    .as_ref()
                    .and_then(|p| dims.get(p.to_string_lossy().as_ref()))
                    .and_then(dim_percent)
                    .or_else(|| dims.values().find_map(dim_percent))
                    .unwrap_or(DEFAULT_DIM);
            }
            config.dims = dims
                .iter()
                .filter_map(|(key, raw)| {
                    if key.is_empty() {
                        return None;
                    }
                    let dim = if let Some(percent) = dim_percent(raw) {
                        ImageDim {
                            percent,
                            enabled: true,
                        }
                    } else {
                        ImageDim {
                            percent: dim_percent(&raw["percent"])?,
                            enabled: raw["enabled"].as_bool()?,
                        }
                    };
                    Some((PathBuf::from(key), dim))
                })
                .take(MAX_IMAGES)
                .collect();
            config.retain_source_dims();
        }
        config.glass = GlassSettings::parse(&value["glass"]);
        if let Some(fit) = value["fit"].as_str() {
            config.fit = WallpaperFit::from_key(fit);
        }
        config.rotation_enabled = value["rotation"]["enabled"].as_bool().unwrap_or(false);
        config.rotation_minutes = value["rotation"]["minutes"]
            .as_u64()
            .map(|m| m.clamp(1, 1440) as u32)
            .unwrap_or(DEFAULT_ROTATION_MINUTES);
        if let Some(accent) = value["accentMode"].as_str() {
            config.accent_mode = AccentMode::from_key(accent);
        }
        config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_values_round_trip_independently_of_legacy_dimming() {
        let mut config = PersistedConfig::parse(&json!({"version": 2, "dim": 75}));
        assert_eq!(
            config.glass,
            GlassSettings {
                transparency: 50,
                blur: 50
            }
        );
        for (transparency, blur) in [(0, 100), (100, 0), (71, 22)] {
            config.glass = GlassSettings { transparency, blur };
            let loaded = PersistedConfig::parse(&config.to_json());
            assert_eq!(loaded.glass, config.glass);
            assert_eq!(loaded.dim, 75);
        }
        assert_eq!(
            GlassSettings::parse(&json!({"transparency": 256, "blur": "bad"})),
            GlassSettings {
                transparency: 100,
                blur: 50
            }
        );
        assert_eq!(
            GlassSettings::parse(&json!({"blur": 4294967296u64})),
            GlassSettings {
                transparency: 50,
                blur: 100
            }
        );
    }

    #[test]
    fn extreme_values_clamp_before_integer_conversion() {
        let config =
            PersistedConfig::parse(&json!({"dim":256,"rotation":{"minutes":4294967296u64}}));
        assert_eq!(config.dim, MAX_DIM);
        assert_eq!(config.rotation_minutes, 1440);
        assert_eq!(
            PersistedConfig::parse(&json!({"rotation":{"minutes":0}})).rotation_minutes,
            1
        );
    }

    #[test]
    fn global_only_upgrades_without_overriding_existing_images() {
        let config = PersistedConfig::parse(&json!({
            "version": 2, "dim": 64, "directFiles": ["one.jpg","two.jpg"],
            "selected": "one.jpg", "glass": {"transparency": 84, "blur": 9}
        }));
        assert_eq!(config.dim, 64);
        assert!(!config.uniform_dim);
        assert!(config.dims.is_empty());
        let restored = PersistedConfig::parse(&config.to_json());
        assert_eq!(restored.dim, 64);
        assert_eq!(restored.glass, config.glass);
        assert_eq!(restored.selected, config.selected);
        assert!(restored.dims.is_empty());
    }

    #[test]
    fn individual_and_uniform_switches_round_trip_and_reject_invalid_values() {
        let config = PersistedConfig::parse(&json!({
            "version": 3, "dim": 57, "uniformDim": true, "folders": ["相册"],
            "directFiles": ["单图.png"],
            "dims": {
                "相册/a.png":{"percent":0,"enabled":true},
                "相册/b.png":{"percent":4294967296u64,"enabled":false},
                "单图.png":{"percent":33,"enabled":false},
                "相册/c.png":{"percent":-1,"enabled":true},
                "相册/d.png":{"percent":"30","enabled":true},
                "相册/e.png":{"percent":30,"enabled":"true"},
                "相册/f.png":null, "无关路径.png":22
            }
        }));
        let saved = config.to_json();
        assert_eq!(saved["dim"], 57);
        assert_eq!(saved["uniformDim"], true);
        assert_eq!(
            saved["dims"],
            json!({
                "相册/a.png":{"percent":0,"enabled":true},
                "相册/b.png":{"percent":95,"enabled":false},
                "单图.png":{"percent":33,"enabled":false}
            })
        );
        assert_eq!(PersistedConfig::parse(&saved).to_json(), saved);
    }

    #[test]
    fn older_config_keeps_explicit_default_and_bounds_per_image_state() {
        let dims: serde_json::Map<_, _> = (0..MAX_IMAGES + 20)
            .map(|i| (format!("photos/{i}.png"), json!(13)))
            .collect();
        let config = PersistedConfig::parse(&json!({
            "folders": ["photos"], "dims": dims, "dim": 0
        }));
        assert_eq!(config.dim, 0);
        assert_eq!(config.dims.len(), MAX_IMAGES);
    }

    #[test]
    fn migrates_selected_wallpaper_and_preserves_all_modes() {
        let legacy = json!({"mode":"wallpaper","directFiles":["a.png","b.png"],"selected":"b.png",
            "fit":"contain","dims":{"a.png":2,"b.png":38},"accentMode":"theme",
            "rotation":{"enabled":true,"minutes":20}});
        let config = PersistedConfig::parse(&legacy);
        assert_eq!(config.dim, 38);
        assert_eq!(config.fit, WallpaperFit::Contain);
        assert_eq!(config.accent_mode, AccentMode::Theme);
        let saved = config.to_json();
        assert_eq!(saved["version"], 3);
        assert_eq!(saved["dim"], 38);
        assert_eq!(
            saved["dims"]["a.png"],
            json!({"percent": 2, "enabled": true})
        );
        assert_eq!(
            saved["dims"]["b.png"],
            json!({"percent": 38, "enabled": true})
        );
        assert_eq!(saved["rotation"], legacy["rotation"]);
        assert_eq!(saved["directFiles"], legacy["directFiles"]);
        assert_eq!(PersistedConfig::parse(&saved).to_json(), saved);
    }
}
