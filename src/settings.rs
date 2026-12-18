//! [INPUT]: JSONC 文件、Pi 更新提醒偏好、主题、语言、微信保活开关、微信桥接模式、电脑同步手机开关与上次工作区和壁纸覆盖状态。
//! [OUTPUT]: 更新全局设置（含 `wechat_auto_connect`、`wechat_workspace`、`wechat_bridge_mode` 与 `wechat_sync_pc_to_phone`）。回复口吻在下一次启动会话时生效。
//! [POS]: 转换配置文件与 GPUI 应用状态。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! App settings, as in Zed: a JSON file (comments and trailing commas
//! allowed) is the source of truth. The app watches it and applies changes
//! as soon as it is saved, so a person, the Settings page or a pi agent can
//! all edit it. The Settings page rewrites only the value it changes and
//! keeps everything else, comments included.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use gpui::{App, Global, SharedString, Task};
use serde_json::Value;

use crate::pi::Launch;
use crate::platform;
use crate::setups::{PiSetup, SetupKey};
use crate::ui::Theme;
use crate::ui::pi_gui_theme;
use crate::ui::user_theme::{self, UserTheme};

const THEME_SYSTEM: &str = "system";
const THEME_DARK: &str = "Ayu Dark";
const THEME_LIGHT: &str = "Ayu Light";
const DEFAULT_BUFFER_FONT: &str = "JetBrains Mono NL";
/// Used when the configured code font is missing.
#[cfg(target_os = "windows")]
const FALLBACK_BUFFER_FONT: &str = "Consolas";
#[cfg(not(target_os = "windows"))]
const FALLBACK_BUFFER_FONT: &str = "Menlo";
const POLL_INTERVAL: Duration = Duration::from_secs(1);
/// `content_max_width` when it is not set.
pub const DEFAULT_CONTENT_WIDTH: f32 = 820.;
/// The value of `content_max_width` that removes the limit.
pub const CONTENT_WIDTH_FULL: &str = "full";

const DEFAULT_FILE: &str = r#"// iqpi settings.
//
// This file is the source of truth: the app applies changes as soon as it is
// saved, and the Settings page (⌘, or Ctrl+,) writes here too.
// Comments and trailing commas are allowed.
{
  // "system" follows the system light or dark mode with Ayu. Use the name of a
  // built-in palette ("Nord" for its dark variant), "system:nord", "light:nord",
  // "Ayu Dark", "Ayu Light", or the name of a theme in the themes folder.
  "theme": "system",

  // Language of the interface: "system" follows the languages of your system,
  // or a code: "en", "pl", "ru", "uk", "zh-CN", or that of a file in the
  // languages folder.
  "language": "system",

  // 只对本应用中新建或重载的会话追加个人助理口吻。已有自定义提示参数优先。
  "assistant_voice": true,
  "pi_update_reminders": true,
  // Windows 任务栏右下角托盘图标；close_behavior 可选 "ask"（每次询问）/"tray"（直接最小化到托盘）/"quit"（直接退出）。
  "tray_icon": true,
  "close_behavior": "ask",
  // 后台运行任务完成、出错或需要确认时，通过 Windows 系统通知与任务栏闪烁提醒。
  "background_notifications": true,
  // 可选：Windows 全局唤醒/隐藏窗口快捷键（如 "F3"、"Ctrl+X"、"Alt+Space"）。
  // "wake_hotkey": "Alt+Space",
  // 可选：iqpi 外壳下载加速镜像前缀（仅 HTTPS，如 "https://ghfast.top"）；留空时优先直连并在失败时自动回退。
  // "app_update_mirror": "https://ghfast.top",
  // 后台非活跃会话空闲 N 分钟后自动释放 Pi 子进程以节省内存（0 为关闭，默认 10 分钟）。
  "idle_hibernate_minutes": 10,
  // 随 iqpi 自动恢复并保持已登录微信在线（启动清理僵死锁、免休眠保护、异常重连并在退出时同步关闭）。
  "wechat_auto_connect": true,
  // 原生 pi-weixin-bridge 运行模式："independent"（独立管理）或 "follow_iqpi"（随 iqpi 启停）。
  "wechat_bridge_mode": "independent",
  // 电脑端在微信专用标签收到的助手回复是否同步推送到手机微信。
  "wechat_sync_pc_to_phone": true,

  // pi setups: a pi of its own for some projects, for example one agent
  // folder (accounts, settings, extensions) per Claude subscription. A
  // project that is in no setup runs on the default pi. Settings edits the
  // name, the agent folder and the pi; "env" and "args" are set here.
  // "pi_setups": [
  //   { "name": "Work", "agent_dir": "~/.pi/work", "projects": ["~/code/acme"] },
  //   {
  //     "name": "Personal",
  //     "agent_dir": "~/.pi/personal",
  //     "executable": "/opt/pi/bin/pi",
  //     "env": { "HTTPS_PROXY": "http://proxy:3128" },
  //     "args": ["--no-mcp"],
  //     "projects": ["~/code/blog"]
  //   }
  // ],

  // Font of the interface. ".SystemUIFont" is the system font.
  "ui_font_family": ".SystemUIFont",

  // Text size of messages and answers, in pixels.
  "agent_font_size": 14,

  // Widest the messages and the message field get, in pixels, or "full" to
  // use the whole width of the window.
  "content_max_width": 820,

  // Font and size of code blocks, tool output and inline code. JetBrains
  // Mono NL comes with the app; another font that is not installed falls
  // back to Menlo.
  "buffer_font_family": "JetBrains Mono NL",
  "buffer_font_size": 12,
}
"#;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoiceMode {
    #[default]
    Personal,
    Pi,
    Custom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CloseBehavior {
    #[default]
    Ask,
    Tray,
    Quit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WechatBridgeMode {
    #[default]
    Independent,
    FollowIqpi,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WakeHotkeyStatus {
    pub registered: Option<String>,
    pub error: Option<String>,
}

impl Global for WakeHotkeyStatus {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptSnippet {
    pub name: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub theme: String,
    /// `"system"` or a language code such as `"uk"` (see `i18n`).
    pub language: String,
    pub assistant_voice: VoiceMode,
    /// Custom prompt text appended when `assistant_voice == VoiceMode::Custom`.
    pub assistant_prompt: String,
    pub pi_update_reminders: bool,
    /// Windows 任务栏系统托盘小图标开关（默认开启）。
    pub tray_icon: bool,
    /// 应用位于后台时，任务完成/失败/等待确认是否触发系统通知提醒（默认开启）。
    pub background_notifications: bool,
    /// Windows 点击窗口关闭按钮时的行为：每次询问、最小化到托盘或直接退出。
    pub close_behavior: CloseBehavior,
    /// Windows 全局唤醒/隐藏快捷键（如 `"F3"`、`"Ctrl+Alt+P"`）。
    pub wake_hotkey: Option<String>,
    /// 可选的 iqpi 外壳更新镜像前缀（仅接受 HTTPS URL）。
    pub app_update_mirror: Option<String>,
    /// 后台空闲会话自动休眠分钟数（0 表示关闭，上限 240 分钟）。
    pub idle_hibernate_minutes: u64,
    /// 启动 iqpi 时自动清理陈旧锁并恢复已登录的微信桥接，保持免休眠与崩溃重连。
    pub wechat_auto_connect: bool,
    /// 上次承载微信桥接的工作区路径，用于重启后自动续接其最新会话。
    pub wechat_workspace: Option<String>,
    /// 原生 pi-weixin-bridge 的生命周期由 iqpi 跟随还是独立管理。
    pub wechat_bridge_mode: WechatBridgeMode,
    /// 电脑端发送的微信直连提问与回复是否同步推送到手机微信。
    pub wechat_sync_pc_to_phone: bool,
    pub ui_font_family: SharedString,
    pub agent_font_size: f32,
    /// Widest the transcript column gets; `None` is the whole window.
    pub content_max_width: Option<f32>,
    pub buffer_font_family: SharedString,
    pub buffer_font_size: f32,
    /// Plugin settings: top-level `"<plugin id>.<key>"` values, checked
    /// against each plugin's declarations where they are used.
    pub plugin_values: serde_json::Map<String, Value>,
    /// How pi runs for the projects that do not use the default pi.
    pub pi_setups: Vec<PiSetup>,
    /// What is wrong with entries of `pi_setups`.
    pub pi_setup_problems: Vec<String>,
    /// 用户保存的可复用提示词片段（便携保存在应用 settings JSONC）。
    pub prompt_snippets: Vec<PromptSnippet>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: THEME_SYSTEM.to_string(),
            language: crate::i18n::SYSTEM.to_string(),
            assistant_voice: VoiceMode::Personal,
            assistant_prompt: String::new(),
            pi_update_reminders: true,
            tray_icon: true,
            background_notifications: true,
            close_behavior: CloseBehavior::Ask,
            wake_hotkey: None,
            app_update_mirror: None,
            idle_hibernate_minutes: 10,
            wechat_auto_connect: true,
            wechat_workspace: None,
            wechat_bridge_mode: WechatBridgeMode::Independent,
            wechat_sync_pc_to_phone: true,
            ui_font_family: ".SystemUIFont".into(),
            agent_font_size: 14.,
            content_max_width: Some(DEFAULT_CONTENT_WIDTH),
            buffer_font_family: DEFAULT_BUFFER_FONT.into(),
            buffer_font_size: 12.,
            plugin_values: serde_json::Map::new(),
            pi_setups: Vec::new(),
            pi_setup_problems: Vec::new(),
            prompt_snippets: Vec::new(),
        }
    }
}

impl Global for Settings {}

impl Settings {
    pub fn get(cx: &App) -> &Settings {
        cx.global::<Settings>()
    }

    /// Unknown or invalid values fall back to defaults one by one, so a typo
    /// in one setting does not reset the others.
    fn from_json(value: &Value) -> Self {
        let defaults = Self::default();
        let (pi_setups, pi_setup_problems) = crate::setups::parse(&value["pi_setups"]);
        let text = |key: &str, fallback: SharedString| {
            value[key]
                .as_str()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map_or(fallback, |text| SharedString::from(text.to_string()))
        };
        let size = |key: &str, fallback: f32| {
            value[key]
                .as_f64()
                .map(|size| (size as f32).clamp(8., 32.))
                .unwrap_or(fallback)
        };
        Self {
            // Any name: custom themes are looked up when the theme is applied.
            theme: value["theme"]
                .as_str()
                .map(str::trim)
                .filter(|theme| !theme.is_empty())
                .map_or(defaults.theme, str::to_string),
            // Any code: the languages are looked up when it is applied.
            language: text("language", defaults.language.into()).to_string(),
            assistant_voice: match &value["assistant_voice"] {
                Value::Bool(true) => VoiceMode::Personal,
                Value::Bool(false) => VoiceMode::Pi,
                Value::String(text) if text.trim().eq_ignore_ascii_case("custom") => {
                    VoiceMode::Custom
                }
                Value::String(text)
                    if text.trim().eq_ignore_ascii_case("pi")
                        || text.trim().eq_ignore_ascii_case("original") =>
                {
                    VoiceMode::Pi
                }
                Value::String(text) if text.trim().eq_ignore_ascii_case("personal") => {
                    VoiceMode::Personal
                }
                _ => defaults.assistant_voice,
            },
            assistant_prompt: value["assistant_prompt"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_default(),
            pi_update_reminders: value["pi_update_reminders"]
                .as_bool()
                .unwrap_or(defaults.pi_update_reminders),
            tray_icon: value["tray_icon"].as_bool().unwrap_or(defaults.tray_icon),
            background_notifications: value["background_notifications"]
                .as_bool()
                .unwrap_or(defaults.background_notifications),
            close_behavior: match value["close_behavior"].as_str().map(str::trim) {
                Some(s) if s.eq_ignore_ascii_case("tray") => CloseBehavior::Tray,
                Some(s) if s.eq_ignore_ascii_case("quit") => CloseBehavior::Quit,
                Some(s) if s.eq_ignore_ascii_case("ask") => CloseBehavior::Ask,
                _ if value["close_to_tray"].as_bool() == Some(true) => CloseBehavior::Tray,
                _ => defaults.close_behavior,
            },
            wake_hotkey: value["wake_hotkey"]
                .as_str()
                .map(str::trim)
                .filter(|key| !key.is_empty())
                .map(str::to_string),
            app_update_mirror: value["app_update_mirror"]
                .as_str()
                .map(str::trim)
                .filter(|mirror| !mirror.is_empty())
                .map(str::to_string),
            idle_hibernate_minutes: value["idle_hibernate_minutes"]
                .as_u64()
                .map(|minutes| minutes.min(240))
                .unwrap_or(defaults.idle_hibernate_minutes),
            wechat_auto_connect: value["wechat_auto_connect"]
                .as_bool()
                .unwrap_or(defaults.wechat_auto_connect),
            wechat_workspace: value["wechat_workspace"]
                .as_str()
                .map(str::trim)
                .filter(|path| !path.is_empty())
                .map(str::to_string),
            wechat_bridge_mode: match value["wechat_bridge_mode"].as_str().map(str::trim) {
                Some(text) if text.eq_ignore_ascii_case("follow_iqpi") => {
                    WechatBridgeMode::FollowIqpi
                }
                _ => WechatBridgeMode::Independent,
            },
            wechat_sync_pc_to_phone: value["wechat_sync_pc_to_phone"]
                .as_bool()
                .unwrap_or(defaults.wechat_sync_pc_to_phone),
            ui_font_family: text("ui_font_family", defaults.ui_font_family),
            agent_font_size: size("agent_font_size", defaults.agent_font_size),
            content_max_width: match &value["content_max_width"] {
                Value::String(text) if text.trim().eq_ignore_ascii_case(CONTENT_WIDTH_FULL) => None,
                // Narrower than this the composer's controls no longer fit.
                Value::Number(width) => width
                    .as_f64()
                    .map(|width| (width as f32).clamp(400., 10_000.))
                    .or(defaults.content_max_width),
                _ => defaults.content_max_width,
            },
            buffer_font_family: text("buffer_font_family", defaults.buffer_font_family),
            buffer_font_size: size("buffer_font_size", defaults.buffer_font_size),
            plugin_values: value
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(key, _)| key.contains('.'))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
            pi_setups,
            pi_setup_problems,
            prompt_snippets: value["prompt_snippets"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| {
                    let name = item["name"].as_str()?.trim().to_string();
                    let content = item["content"].as_str()?.trim().to_string();
                    (!name.is_empty() && !content.is_empty())
                        .then_some(PromptSnippet { name, content })
                })
                .collect(),
        }
    }

    /// The setup `project` runs on: its name, or `None` for the default one.
    pub fn setup_key(&self, project: &Path) -> SetupKey {
        crate::setups::of_project(&self.pi_setups, project).map(|setup| setup.name.clone())
    }

    /// How the setup `key` runs pi. A setup that is gone from the file runs
    /// as the default one.
    pub fn launch(&self, key: &SetupKey) -> Launch {
        crate::setups::named(&self.pi_setups, key)
            .map(|setup| setup.launch.clone())
            .unwrap_or_default()
    }

    /// Line height for transcript text.
    pub fn agent_line_height(&self) -> f32 {
        (self.agent_font_size * 1.5).round()
    }

    pub fn buffer_line_height(&self) -> f32 {
        (self.buffer_font_size * 1.618).round()
    }
}

/// The settings file and its watcher.
pub struct SettingsFile {
    pub path: PathBuf,
    /// Why the last saved version could not be read; the previous settings
    /// stay in effect meanwhile.
    pub error: Option<String>,
    modified: Option<SystemTime>,
    _watch: Task<()>,
}

impl Global for SettingsFile {}

/// Custom themes from the themes folder, read again when a file in it changes.
pub struct UserThemes {
    pub directory: PathBuf,
    pub themes: Vec<UserTheme>,
    /// Files that could not be read as themes.
    pub errors: Vec<String>,
    /// Why the theme in the settings is not shown (e.g. no such theme).
    pub theme_error: Option<String>,
    /// File names and modification times at the last read.
    stamp: Vec<(PathBuf, Option<SystemTime>)>,
}

impl Global for UserThemes {}

impl UserThemes {
    fn stamp(directory: &std::path::Path) -> Vec<(PathBuf, Option<SystemTime>)> {
        let mut stamp: Vec<_> = std::fs::read_dir(directory)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| {
                let modified = entry.metadata().and_then(|meta| meta.modified()).ok();
                (entry.path(), modified)
            })
            .collect();
        stamp.sort();
        stamp
    }

    /// Reads the folder again if anything in it changed; true when it did.
    fn refresh(&mut self) -> bool {
        let stamp = Self::stamp(&self.directory);
        if stamp == self.stamp {
            return false;
        }
        self.stamp = stamp;
        (self.themes, self.errors) = user_theme::load_dir(&self.directory);
        for error in &self.errors {
            eprintln!("iqpi: theme not loaded: {error}");
        }
        true
    }
}

pub fn themes_directory() -> PathBuf {
    crate::sessions::app_data_directory()
        .unwrap_or_default()
        .join("themes")
}

/// Where the user's own languages are: `<code>.ftl` files (see `i18n`).
pub fn languages_directory() -> Option<PathBuf> {
    Some(crate::sessions::app_data_directory()?.join("languages"))
}

/// Writes a new theme file from the template; returns its path and name.
pub fn create_theme_file() -> Result<(PathBuf, String), String> {
    let directory = themes_directory();
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = (1..)
        .map(|number| {
            directory.join(if number == 1 {
                "my-theme.json".to_string()
            } else {
                format!("my-theme-{number}.json")
            })
        })
        .find(|path| !path.exists())
        .unwrap_or_default();
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .replace("my-theme", "My Theme")
        .replace('-', " ");
    let text = user_theme::TEMPLATE.replace("\"My Theme\"", &format!("\"{name}\""));
    std::fs::write(&path, text).map_err(|error| error.to_string())?;
    Ok((path, name))
}

pub fn path() -> PathBuf {
    crate::sessions::app_data_directory()
        .unwrap_or_default()
        .join("settings.json")
}

/// JetBrains Mono NL ships inside the app (SIL Open Font License 1.1, see
/// `assets/fonts/OFL.txt`), so the default code font works on every Mac.
fn load_bundled_fonts(cx: &mut App) {
    let fonts = vec![
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/JetBrainsMonoNL-Regular.ttf").as_slice(),
        ),
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/JetBrainsMonoNL-Bold.ttf").as_slice(),
        ),
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/JetBrainsMonoNL-Italic.ttf").as_slice(),
        ),
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/JetBrainsMonoNL-BoldItalic.ttf").as_slice(),
        ),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("iqpi: could not load the bundled fonts: {error}");
    }
}

/// Loads (or creates) the settings file, applies it and starts watching it.
pub fn init(cx: &mut App) {
    load_bundled_fonts(cx);
    let path = path();
    if !path.exists() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(error) = std::fs::write(&path, DEFAULT_FILE) {
            eprintln!("iqpi: could not create {}: {error}", path.display());
        }
    }
    cx.set_global(Settings::default());
    let watch = cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(POLL_INTERVAL).await;
            if cx.update(reload_if_changed).is_err() {
                return;
            }
        }
    });
    cx.set_global(SettingsFile {
        path,
        error: None,
        modified: None,
        _watch: watch,
    });
    let mut themes = UserThemes {
        directory: themes_directory(),
        themes: Vec::new(),
        errors: Vec::new(),
        theme_error: None,
        stamp: Vec::new(),
    };
    themes.refresh();
    cx.set_global(themes);
    let mut languages = crate::i18n::UserLanguages::new(languages_directory());
    languages.apply(&Settings::default().language);
    cx.set_global(languages);
    reload_if_changed(cx);
    apply_theme(cx);
}

fn reload_if_changed(cx: &mut App) {
    // A changed theme file shows at once when it is the theme in use.
    if cx.global_mut::<UserThemes>().refresh() {
        apply_theme(cx);
    }
    // A language file that was saved shows at once too.
    if cx.global::<crate::i18n::UserLanguages>().changed() {
        let language = Settings::get(cx).language.clone();
        cx.global_mut::<crate::i18n::UserLanguages>()
            .apply(&language);
        cx.refresh_windows();
    }
    let file = cx.global::<SettingsFile>();
    let modified = std::fs::metadata(&file.path)
        .and_then(|metadata| metadata.modified())
        .ok();
    if modified.is_some() && modified == file.modified {
        return;
    }
    let path = file.path.clone();
    let parsed = std::fs::read_to_string(&path)
        .map_err(|error| error.to_string())
        .and_then(|text| parse(&text));
    let file = cx.global_mut::<SettingsFile>();
    file.modified = modified;
    match parsed {
        Ok(mut settings) => {
            file.error = None;
            // A code font that is not installed would fall back to a
            // proportional font; use Menlo instead.
            let installed = cx
                .text_system()
                .all_font_names()
                .iter()
                .any(|name| *name == settings.buffer_font_family.as_ref());
            if !installed {
                eprintln!(
                    "iqpi: code font \"{}\" is not installed; using {FALLBACK_BUFFER_FONT}",
                    settings.buffer_font_family
                );
                settings.buffer_font_family = FALLBACK_BUFFER_FONT.into();
            }
            let theme_changed = Settings::get(cx).theme != settings.theme;
            let language_changed = Settings::get(cx).language != settings.language;
            if *Settings::get(cx) != settings {
                if language_changed {
                    cx.global_mut::<crate::i18n::UserLanguages>()
                        .apply(&settings.language);
                }
                // Sessions are also looked for where each setup keeps them.
                crate::sessions::set_setup_launches(
                    settings
                        .pi_setups
                        .iter()
                        .map(|setup| setup.launch.clone())
                        .collect(),
                );
                cx.set_global(settings);
                if theme_changed {
                    apply_theme(cx);
                }
            }
        }
        Err(error) => {
            if file.error.as_deref() != Some(error.as_str()) {
                eprintln!("iqpi: {}: {error}", path.display());
            }
            file.error = Some(error);
        }
    }
    cx.refresh_windows();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub const OPTIONS: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn label(self) -> String {
        match self {
            Self::System => t!("settings-mode-system"),
            Self::Light => t!("settings-mode-light"),
            Self::Dark => t!("settings-mode-dark"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuiltinTheme {
    pub preset: &'static str,
    pub mode: ThemeMode,
}

impl Default for BuiltinTheme {
    fn default() -> Self {
        Self {
            preset: "ayu",
            mode: ThemeMode::System,
        }
    }
}

impl BuiltinTheme {
    pub fn setting(self) -> String {
        match (self.preset, self.mode) {
            ("ayu", ThemeMode::System) => THEME_SYSTEM.into(),
            ("ayu", ThemeMode::Light) => THEME_LIGHT.into(),
            ("ayu", ThemeMode::Dark) => THEME_DARK.into(),
            (preset, ThemeMode::System) => format!("system:{preset}"),
            (preset, ThemeMode::Light) => format!("light:{preset}"),
            (preset, ThemeMode::Dark) => format!("dark:{preset}"),
        }
    }

    fn theme(self, system_is_dark: bool) -> Theme {
        let dark = match self.mode {
            ThemeMode::System => system_is_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        };
        if self.preset == "ayu" {
            Theme::ayu(dark)
        } else {
            pi_gui_theme::theme(self.preset, dark)
        }
    }
}

pub enum ThemeChoice<'a> {
    Builtin(BuiltinTheme),
    Custom(&'a UserTheme),
    Missing,
}

impl<'a> ThemeChoice<'a> {
    pub fn from_setting(name: &str, user_themes: &'a [UserTheme]) -> Self {
        let legacy_mode = match name {
            THEME_SYSTEM => Some(ThemeMode::System),
            THEME_LIGHT => Some(ThemeMode::Light),
            THEME_DARK => Some(ThemeMode::Dark),
            _ => None,
        };
        if let Some(mode) = legacy_mode {
            return Self::Builtin(BuiltinTheme {
                preset: "ayu",
                mode,
            });
        }

        if let Some((mode, preset)) = name.split_once(':') {
            let mode = match mode {
                "system" => Some(ThemeMode::System),
                "light" => Some(ThemeMode::Light),
                "dark" => Some(ThemeMode::Dark),
                _ => None,
            };
            if let (Some(mode), Some(preset)) = (mode, pi_gui_theme::preset_id(preset)) {
                return Self::Builtin(BuiltinTheme { preset, mode });
            }
        }

        if let Some(theme) = user_themes
            .iter()
            .find(|theme| theme.name.eq_ignore_ascii_case(name))
        {
            return Self::Custom(theme);
        }
        match pi_gui_theme::preset_id(name) {
            Some(preset) => Self::Builtin(BuiltinTheme {
                preset,
                mode: ThemeMode::Dark,
            }),
            None => Self::Missing,
        }
    }
}

/// Sets the theme global from the setting and the system appearance.
pub fn apply_theme(cx: &mut App) {
    apply_theme_for(cx.window_appearance(), cx);
}

/// Inside `observe_window_appearance` pass `window.appearance()`: asking the
/// platform again from that callback panics on X11 (its client is borrowed).
pub fn apply_theme_for(appearance: gpui::WindowAppearance, cx: &mut App) {
    let system_is_dark = matches!(
        appearance,
        gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
    );
    let name = Settings::get(cx).theme.clone();
    let (mut theme, theme_error) =
        match ThemeChoice::from_setting(&name, &cx.global::<UserThemes>().themes) {
            ThemeChoice::Builtin(theme) => (theme.theme(system_is_dark), None),
            ThemeChoice::Custom(theme) => (theme.theme(), None),
            ThemeChoice::Missing => (
                Theme::ayu(system_is_dark),
                Some(t!("settings-no-such-theme", name = name)),
            ),
        };
    if let Some(wp) = cx
        .try_global::<crate::wallpaper::WallpaperThemeOverride>()
        .copied()
    {
        if wp.wallpaper_active {
            theme = theme.apply_wallpaper(wp.accent);
        } else if wp.solid_black {
            theme = theme.apply_solid_black();
        }
    }
    cx.global_mut::<UserThemes>().theme_error = theme_error;
    platform::set_app_appearance(theme.is_dark());
    cx.set_global(theme);
    cx.refresh_windows();
}

/// Writes one setting into the file, keeping the rest of it as it is, and
/// applies it right away.
pub fn set(cx: &mut App, key: &str, value: Value) {
    let path = cx.global::<SettingsFile>().path.clone();
    if let Err(error) = write_setting(&path, key, &value) {
        cx.global_mut::<SettingsFile>().error = Some(t!("settings-could-not-save", error = error));
        cx.refresh_windows();
        return;
    }
    cx.global_mut::<SettingsFile>().modified = None;
    reload_if_changed(cx);
}

pub fn set_prompt_snippets(snippets: &[PromptSnippet], cx: &mut App) {
    let json = Value::Array(
        snippets
            .iter()
            .filter(|s| !s.name.trim().is_empty() && !s.content.trim().is_empty())
            .map(|s| serde_json::json!({ "name": s.name.trim(), "content": s.content }))
            .collect(),
    );
    set(cx, "prompt_snippets", json);
}

fn write_setting(path: &Path, key: &str, value: &Value) -> Result<(), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => DEFAULT_FILE.to_string(),
        Err(e) => return Err(e.to_string()),
    };
    parse(&text)?;
    let updated = set_top_level_value(&text, key, value);
    parse(&updated)?;
    if updated != text {
        crate::storage::write(path, updated.as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn parse(text: &str) -> Result<Settings, String> {
    let value: Value =
        serde_json::from_str(&strip_jsonc(text)).map_err(|error| error.to_string())?;
    if !value.is_object() {
        return Err(t!("settings-not-an-object"));
    }
    Ok(Settings::from_json(&value))
}

/// JSON with comments and trailing commas → plain JSON. Positions of the
/// remaining characters are kept (comments become spaces), so parse errors
/// point at the right line.
pub fn strip_jsonc(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    let mut in_string = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            out.push(byte);
            if byte == b'\\' && index + 1 < bytes.len() {
                out.push(bytes[index + 1]);
                index += 2;
                continue;
            }
            in_string = byte != b'"';
            index += 1;
            continue;
        }
        match (byte, bytes.get(index + 1)) {
            (b'"', _) => {
                in_string = true;
                out.push(byte);
                index += 1;
            }
            (b'/', Some(b'/')) => {
                while index < bytes.len() && bytes[index] != b'\n' {
                    out.push(b' ');
                    index += 1;
                }
            }
            (b'/', Some(b'*')) => {
                out.extend_from_slice(b"  ");
                index += 2;
                while index < bytes.len()
                    && !(bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/'))
                {
                    out.push(if bytes[index] == b'\n' { b'\n' } else { b' ' });
                    index += 1;
                }
                out.extend_from_slice(b"  ");
                index += 2;
            }
            (b',', _) => {
                // A trailing comma: the next meaningful character closes.
                let closes = matches!(next_meaningful(bytes, index + 1), Some(b'}' | b']'));
                out.push(if closes { b' ' } else { b',' });
                index += 1;
            }
            _ => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

/// The first character from `index` on that is neither white space nor in a
/// comment, so a trailing comma before a comment is still seen as trailing.
fn next_meaningful(bytes: &[u8], mut index: usize) -> Option<u8> {
    loop {
        match (bytes.get(index)?, bytes.get(index + 1)) {
            (byte, _) if byte.is_ascii_whitespace() => index += 1,
            (b'/', Some(b'/')) => {
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
            }
            (b'/', Some(b'*')) => {
                index += 2;
                while index < bytes.len()
                    && !(bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/'))
                {
                    index += 1;
                }
                index += 2;
            }
            (byte, _) => return Some(*byte),
        }
    }
}

/// Replaces the value of a top-level `key` in a JSONC document, or adds the
/// key before the closing brace. Everything else stays byte for byte.
fn set_top_level_value(text: &str, key: &str, value: &Value) -> String {
    let rendered = value.to_string();
    if let Some(span) = top_level_value_span(text, key) {
        return format!("{}{rendered}{}", &text[..span.start], &text[span.end..]);
    }
    // Not present: insert before the last closing brace.
    let stripped = strip_jsonc(text);
    let Some(close) = stripped.rfind('}') else {
        return format!("{{\n  \"{key}\": {rendered}\n}}\n");
    };
    let mut insert_at = stripped[..close].trim_end().len();
    // The stripped copy has a trailing comma as a space; it stays.
    if text.as_bytes().get(insert_at) == Some(&b',') {
        insert_at += 1;
    }
    let needs_comma = !text[..insert_at].ends_with(['{', ',']);
    // Right after the last value, so comments before the closing brace
    // stay. No trailing comma: versions up to 0.2.24 cannot read one that
    // is followed by a comment.
    format!(
        "{}{}\n  \"{key}\": {rendered}{}",
        &text[..insert_at],
        if needs_comma { "," } else { "" },
        &text[insert_at..]
    )
}

/// Byte range of the value of a top-level key, found on the comment-free
/// copy (same positions as the original).
fn top_level_value_span(text: &str, key: &str) -> Option<std::ops::Range<usize>> {
    let stripped = strip_jsonc(text);
    let bytes = stripped.as_bytes();
    let mut depth = 0usize;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            b'"' => {
                let start = index + 1;
                let end = string_end(bytes, start)?;
                let is_key = depth == 1 && {
                    let mut after = end + 1;
                    while after < bytes.len() && bytes[after].is_ascii_whitespace() {
                        after += 1;
                    }
                    bytes.get(after) == Some(&b':')
                };
                if is_key && &stripped[start..end] == key {
                    let mut value_start = end + 1;
                    while bytes[value_start] != b':' {
                        value_start += 1;
                    }
                    value_start += 1;
                    while value_start < bytes.len() && bytes[value_start].is_ascii_whitespace() {
                        value_start += 1;
                    }
                    return Some(value_start..value_end(bytes, value_start)?);
                }
                index = end;
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn string_end(bytes: &[u8], mut index: usize) -> Option<usize> {
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'"' => return Some(index),
            _ => index += 1,
        }
    }
    None
}

/// End of a JSON value starting at `start` (string, number, literal, or a
/// nested object or array).
fn value_end(bytes: &[u8], start: usize) -> Option<usize> {
    match bytes.get(start)? {
        b'"' => string_end(bytes, start + 1).map(|end| end + 1),
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut index = start;
            while index < bytes.len() {
                match bytes[index] {
                    b'"' => index = string_end(bytes, index + 1)?,
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(index + 1);
                        }
                    }
                    _ => {}
                }
                index += 1;
            }
            None
        }
        _ => {
            let mut index = start;
            while index < bytes.len()
                && !matches!(
                    bytes[index],
                    b',' | b'}' | b']' | b'\n' | b' ' | b'\t' | b'\r'
                )
            {
                index += 1;
            }
            Some(index)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn assistant_voice_can_be_disabled_or_customized_without_changing_launch_args() {
        let original = r#"{"pi_setups":[],"custom":"keep"}"#;
        assert_eq!(
            parse(original).unwrap().assistant_voice,
            VoiceMode::Personal
        );
        let off = set_top_level_value(original, "assistant_voice", &json!(false));
        assert_eq!(parse(&off).unwrap().assistant_voice, VoiceMode::Pi);
        let custom = set_top_level_value(&off, "assistant_voice", &json!("custom"));
        let with_prompt = set_top_level_value(&custom, "assistant_prompt", &json!("Be terse."));
        let parsed = parse(&with_prompt).unwrap();
        assert_eq!(parsed.assistant_voice, VoiceMode::Custom);
        assert_eq!(parsed.assistant_prompt, "Be terse.");
        assert_eq!(
            serde_json::from_str::<Value>(&with_prompt).unwrap()["custom"],
            "keep"
        );
    }

    #[test]
    fn close_behavior_and_wake_hotkey_round_trip() {
        assert_eq!(parse("{}").unwrap().close_behavior, CloseBehavior::Ask);
        assert_eq!(
            parse(r#"{"close_to_tray": true}"#).unwrap().close_behavior,
            CloseBehavior::Tray
        );
        assert_eq!(
            parse(r#"{"close_behavior": "quit", "wake_hotkey": " F3 "}"#)
                .unwrap()
                .close_behavior,
            CloseBehavior::Quit
        );
        assert_eq!(
            parse(r#"{"wake_hotkey": " F3 "}"#)
                .unwrap()
                .wake_hotkey
                .as_deref(),
            Some("F3")
        );
    }

    #[test]
    fn update_reminders_default_on_and_can_be_disabled() {
        assert!(parse("{}").unwrap().pi_update_reminders);
        let off = set_top_level_value(DEFAULT_FILE, "pi_update_reminders", &json!(false));
        assert!(!parse(&off).unwrap().pi_update_reminders);

        assert!(parse("{}").unwrap().background_notifications);
        let bg_off = set_top_level_value(DEFAULT_FILE, "background_notifications", &json!(false));
        assert!(!parse(&bg_off).unwrap().background_notifications);
    }

    #[test]
    fn invalid_settings_are_not_replaced_by_defaults() {
        let path = std::env::temp_dir().join(format!("iqpi-jsonc-{}.json", std::process::id()));
        for bytes in [b"{ broken".as_slice(), b"[]", &[0xff, 0xff]] {
            std::fs::write(&path, bytes).unwrap();
            assert!(write_setting(&path, "language", &json!("en")).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn default_file_parses_to_defaults() {
        assert_eq!(parse(DEFAULT_FILE), Ok(Settings::default()));
    }

    #[test]
    fn builtin_palettes_round_trip_with_each_mode() {
        for (preset, _) in pi_gui_theme::presets() {
            for mode in ThemeMode::OPTIONS {
                let choice = BuiltinTheme { preset, mode };
                let ThemeChoice::Builtin(parsed) =
                    ThemeChoice::from_setting(&choice.setting(), &[])
                else {
                    panic!("could not read the setting for {choice:?}");
                };
                assert_eq!(parsed, choice);
                for system_is_dark in [false, true] {
                    let expected_dark =
                        mode == ThemeMode::Dark || mode == ThemeMode::System && system_is_dark;
                    assert_eq!(parsed.theme(system_is_dark).is_dark(), expected_dark);
                }
            }
        }
    }

    #[test]
    fn builtin_themes_accept_old_ayu_settings_and_named_presets() {
        for (value, preset, mode) in [
            ("system", "ayu", ThemeMode::System),
            ("Ayu Light", "ayu", ThemeMode::Light),
            ("Ayu Dark", "ayu", ThemeMode::Dark),
            ("Nord", "nord", ThemeMode::Dark),
            ("system:nord", "nord", ThemeMode::System),
            ("light:Tokyo Night", "tokyo-night", ThemeMode::Light),
        ] {
            let ThemeChoice::Builtin(choice) = ThemeChoice::from_setting(value, &[]) else {
                panic!("could not read theme {value}");
            };
            assert_eq!(choice, BuiltinTheme { preset, mode });
        }
        assert!(matches!(
            ThemeChoice::from_setting("system:missing", &[]),
            ThemeChoice::Missing
        ));
    }

    #[test]
    fn invalid_values_fall_back_one_by_one() {
        let settings =
            parse(r#"{ "theme": 7, "agent_font_size": 16, "buffer_font_size": "big" }"#).unwrap();
        assert_eq!(settings.theme, THEME_SYSTEM);
        assert_eq!(settings.agent_font_size, 16.);
        assert_eq!(settings.buffer_font_size, 12.);
        assert!(parse("{ broken").is_err());
    }

    #[test]
    fn content_width_is_pixels_or_full() {
        let width = |text: &str| parse(text).unwrap().content_max_width;
        assert_eq!(width("{}"), Some(DEFAULT_CONTENT_WIDTH));
        assert_eq!(width(r#"{ "content_max_width": 1200 }"#), Some(1200.));
        assert_eq!(width(r#"{ "content_max_width": "full" }"#), None);
        assert_eq!(width(r#"{ "content_max_width": 10 }"#), Some(400.));
        assert_eq!(
            width(r#"{ "content_max_width": "wide" }"#),
            Some(DEFAULT_CONTENT_WIDTH)
        );
    }

    #[test]
    fn setting_a_value_keeps_comments_and_other_keys() {
        let updated = set_top_level_value(DEFAULT_FILE, "theme", &json!("Ayu Light"));
        assert!(updated.contains(r#""theme": "Ayu Light""#));
        assert!(updated.contains("// \"system\" follows the system"));
        assert_eq!(parse(&updated).unwrap().theme, THEME_LIGHT);

        let sized = set_top_level_value(&updated, "agent_font_size", &json!(16));
        assert_eq!(parse(&sized).unwrap().agent_font_size, 16.);
        assert_eq!(sized.len(), updated.len());
    }

    #[test]
    fn without_pi_setups_every_project_runs_on_the_default_pi() {
        let settings = parse(DEFAULT_FILE).unwrap();
        assert!(settings.pi_setups.is_empty() && settings.pi_setup_problems.is_empty());
        for project in ["/code/acme", "/", "relative/path"] {
            assert_eq!(settings.setup_key(Path::new(project)), None);
        }
        assert_eq!(settings.launch(&None), Launch::default());
    }

    #[test]
    fn a_project_whose_setup_is_gone_runs_on_the_default_pi() {
        let with = parse(r#"{ "pi_setups": [ { "name": "Work", "agent_dir": "/a", "projects": ["/code/acme"] } ] }"#)
            .unwrap();
        let key = with.setup_key(Path::new("/code/acme"));
        assert_eq!(key, Some("Work".into()));
        assert_eq!(
            with.launch(&key).agent_dir.as_deref(),
            Some(Path::new("/a"))
        );
        // The setup was deleted from the file; the app may still hold its name.
        let without = parse("{}").unwrap();
        assert_eq!(without.setup_key(Path::new("/code/acme")), None);
        assert_eq!(without.launch(&key), Launch::default());
    }

    /// Whether versions up to 0.2.24 can read `text`: they took a comma for
    /// a trailing one only when nothing but white space came before the
    /// closing bracket, so the app must not write one before a comment.
    fn readable_by_0_2_24(text: &str) -> bool {
        let stripped = strip_jsonc(text);
        // Commas that the parser drops, and not those inside line comments.
        let dropped = |index: usize| {
            let line = text[..index].rfind('\n').map_or(0, |end| end + 1);
            let in_comment = text[line..index]
                .match_indices("//")
                .any(|(start, _)| stripped.as_bytes()[line + start] == b' ');
            stripped.as_bytes()[index] == b' ' && !in_comment
        };
        (0..text.len())
            .filter(|index| text.as_bytes()[*index] == b',' && dropped(*index))
            .all(|index| {
                matches!(
                    text[index + 1..].trim_start().as_bytes().first(),
                    Some(b'}' | b']')
                )
            })
    }

    #[test]
    fn a_trailing_comma_before_a_comment_is_read() {
        let text = "{\n  \"theme\": \"Nord\",\n  // more later\n  /* or not */\n}\n";
        assert_eq!(parse(text).unwrap().theme, "Nord");
        assert!(!readable_by_0_2_24(text));
    }

    #[test]
    fn other_settings_and_pi_setups_are_written_without_touching_each_other() {
        let setups =
            json!([{ "name": "Work", "agent_dir": "~/.pi/work", "projects": ["/code/acme"] }]);
        // Added to the default file: the comments, the commented-out example
        // and the other values stay.
        let added = set_top_level_value(DEFAULT_FILE, "pi_setups", &setups);
        assert!(added.contains("// \"system\" follows the system"));
        assert!(added.contains("//   { \"name\": \"Work\", \"agent_dir\": \"~/.pi/work\""));
        assert!(readable_by_0_2_24(DEFAULT_FILE) && readable_by_0_2_24(&added));
        let parsed = parse(&added).unwrap();
        assert_eq!(parsed.pi_setups.len(), 1);
        assert_eq!(
            Settings {
                pi_setups: Vec::new(),
                ..parsed
            },
            Settings::default()
        );

        // Changing the theme or the language leaves pi_setups byte for byte.
        let value_of =
            |text: &str| text[top_level_value_span(text, "pi_setups").unwrap()].to_string();
        let themed = set_top_level_value(&added, "theme", &json!("Ayu Light"));
        let translated = set_top_level_value(&themed, "language", &json!("uk"));
        assert_eq!(value_of(&translated), value_of(&added));
        assert_eq!(parse(&translated).unwrap().pi_setups, parsed.pi_setups);

        // Changing pi_setups changes nothing outside its value.
        let span = top_level_value_span(&translated, "pi_setups").unwrap();
        let moved = set_top_level_value(&translated, "pi_setups", &json!([]));
        let new_span = top_level_value_span(&moved, "pi_setups").unwrap();
        assert_eq!(&moved[..new_span.start], &translated[..span.start]);
        assert_eq!(&moved[new_span.end..], &translated[span.end..]);
        assert_eq!(&moved[new_span], "[]");
        assert!(readable_by_0_2_24(&translated) && readable_by_0_2_24(&moved));

        // A file written by hand keeps its own comments too.
        let text = "{\n  // mine\n  \"pi_setups\": [ /* none yet */ ],\n  \"theme\": \"Nord\" // dark\n}\n";
        let themed = set_top_level_value(text, "theme", &json!("Ayu Dark"));
        assert!(themed.contains("[ /* none yet */ ]") && themed.contains("// dark"));
        let replaced = set_top_level_value(text, "pi_setups", &setups);
        assert!(readable_by_0_2_24(&replaced));
        assert!(replaced.contains("// mine") && replaced.contains("\"Nord\" // dark"));
        assert_eq!(parse(&replaced).unwrap().pi_setups.len(), 1);
    }

    #[test]
    fn adding_a_key_keeps_the_comments_before_the_closing_brace() {
        for text in [
            "{\n  \"theme\": \"Nord\"\n  // my note\n}\n",
            "{\n  \"theme\": \"Nord\",\n  // my note\n}\n",
        ] {
            let added = set_top_level_value(text, "language", &json!("uk"));
            assert!(added.contains("// my note"), "{added}");
            assert!(readable_by_0_2_24(&added), "{added}");
            let settings = parse(&added).unwrap();
            assert_eq!(
                (settings.theme.as_str(), settings.language.as_str()),
                ("Nord", "uk")
            );
        }
    }

    #[test]
    fn missing_keys_are_added_and_nested_keys_ignored() {
        let text = "{\n  // note\n  \"nested\": { \"theme\": \"x\" }\n}\n";
        let updated = set_top_level_value(text, "theme", &json!("Ayu Dark"));
        let value: Value = serde_json::from_str(&strip_jsonc(&updated)).unwrap();
        assert_eq!(value["theme"], "Ayu Dark");
        assert_eq!(value["nested"]["theme"], "x");
        assert!(updated.contains("// note"));
    }

    #[test]
    fn idle_hibernate_minutes_defaults_zero_and_clamps() {
        assert_eq!(Settings::default().idle_hibernate_minutes, 10);
        assert_eq!(parse("{}").unwrap().idle_hibernate_minutes, 10);
        assert_eq!(
            parse(r#"{"idle_hibernate_minutes": 0}"#)
                .unwrap()
                .idle_hibernate_minutes,
            0
        );
        assert_eq!(
            parse(r#"{"idle_hibernate_minutes": 999}"#)
                .unwrap()
                .idle_hibernate_minutes,
            240
        );
    }

    #[test]
    fn prompt_snippets_round_trip_and_skip_incomplete_entries() {
        let raw = r#"{
            "prompt_snippets": [
                { "name": "Code Review", "content": "Review for bugs and edge cases." },
                { "name": "   ", "content": "ignored" },
                { "name": "EmptyBody", "content": "" }
            ]
        }"#;
        let settings = parse(raw).unwrap();
        assert_eq!(
            settings.prompt_snippets,
            vec![PromptSnippet {
                name: "Code Review".into(),
                content: "Review for bugs and edge cases.".into(),
            }]
        );
    }

    #[test]
    fn wechat_bridge_mode_defaults_independent_and_parses_follow_iqpi() {
        assert_eq!(
            Settings::default().wechat_bridge_mode,
            WechatBridgeMode::Independent
        );
        assert_eq!(
            parse("{}").unwrap().wechat_bridge_mode,
            WechatBridgeMode::Independent
        );
        assert_eq!(
            parse(r#"{"wechat_bridge_mode": "independent"}"#)
                .unwrap()
                .wechat_bridge_mode,
            WechatBridgeMode::Independent
        );
        assert_eq!(
            parse(r#"{"wechat_bridge_mode": " Follow_Iqpi "}"#)
                .unwrap()
                .wechat_bridge_mode,
            WechatBridgeMode::FollowIqpi
        );
        for fallback in [
            r#"{"wechat_bridge_mode": "unknown"}"#,
            r#"{"wechat_bridge_mode": 7}"#,
            r#"{"wechat_bridge_mode": null}"#,
        ] {
            assert_eq!(
                parse(fallback).unwrap().wechat_bridge_mode,
                WechatBridgeMode::Independent,
                "{fallback}"
            );
        }
    }

    #[test]
    fn wechat_settings_default_enabled_and_trim_workspace() {
        assert!(Settings::default().wechat_auto_connect);
        assert_eq!(Settings::default().wechat_workspace, None);
        let parsed = parse(r#"{"wechat_auto_connect": false, "wechat_workspace": "  "}"#).unwrap();
        assert!(!parsed.wechat_auto_connect);
        assert_eq!(parsed.wechat_workspace, None);
        let with_ws = parse(r#"{"wechat_workspace": " D:\\iqpi\\日常助理 "}"#).unwrap();
        assert!(with_ws.wechat_auto_connect);
        assert_eq!(
            with_ws.wechat_workspace.as_deref(),
            Some(r"D:\iqpi\日常助理")
        );
    }

    #[test]
    fn wechat_sync_pc_to_phone_defaults_true_and_parses_booleans() {
        assert!(Settings::default().wechat_sync_pc_to_phone);
        assert!(parse("{}").unwrap().wechat_sync_pc_to_phone);
        assert!(
            !parse(r#"{"wechat_sync_pc_to_phone": false}"#)
                .unwrap()
                .wechat_sync_pc_to_phone
        );
        assert!(
            parse(r#"{"wechat_sync_pc_to_phone": true}"#)
                .unwrap()
                .wechat_sync_pc_to_phone
        );
        for fallback in [
            r#"{"wechat_sync_pc_to_phone": "no"}"#,
            r#"{"wechat_sync_pc_to_phone": null}"#,
            r#"{"wechat_sync_pc_to_phone": 0}"#,
        ] {
            assert!(
                parse(fallback).unwrap().wechat_sync_pc_to_phone,
                "{fallback}"
            );
        }
    }
}
