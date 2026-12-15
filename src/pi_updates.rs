//! [INPUT]: 当前 Pi 安装、离线偏好、官方版本服务及本机 CLI。
//! [OUTPUT]: 核验 Pi 版本，按用户选择独立更新内核、模型目录或包。
//! [POS]: 阻塞工作由主窗口派发到后台。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::pi::registry::{download_json, npm_name};
use crate::pi::{self, Installation, Version};

use crate::pi::capabilities::PACKAGE as PI_PACKAGE;
const PI_RELEASE: &str = "https://pi.dev/api/latest-version";
const NPM_RELEASE: &str = "https://registry.npmjs.org/@earendil-works%2Fpi-coding-agent/latest";
const UPDATE_TIMEOUT: Duration = Duration::from_secs(180);

#[derive(Clone, Debug, Default, PartialEq)]
pub enum CoreUpdate {
    #[default]
    Idle,
    Checking,
    Current,
    Ahead(Version),
    Available(Version),
    Failed(String),
}

impl CoreUpdate {
    pub fn status(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Checking => "checking",
            Self::Current => "upToDate",
            Self::Ahead(_) => "ahead",
            Self::Available(_) => "available",
            Self::Failed(_) => "failed",
        }
    }

    pub fn available(&self) -> Option<Version> {
        if let Self::Available(version) = self {
            Some(*version)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug)]
pub enum Target {
    Core(Version),
    Models,
    Package(String),
    Packages,
}

impl Target {
    fn args(&self) -> &[&str] {
        match self {
            Self::Core(_) => &["update", "--self"],
            Self::Models => &["update", "--models"],
            Self::Packages => &["update", "--extensions"],
            Self::Package(_) => &["update", "--extension"],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PackageUpdate {
    /// As configured in pi, e.g. `npm:pi-subagents`; what `pi update` takes.
    pub source: String,
    pub name: String,
    pub current: String,
    pub latest: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PiCompatibility {
    /// Within the tested range.
    Supported,
    /// Same major, newer minor than the app was tested with.
    Untested,
    /// A new major: the app needs an update that supports it first.
    NeedsAppUpdate,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Updates {
    pub pi: CoreUpdate,
    pub source: Option<&'static str>,
    pub packages: Vec<PackageUpdate>,
}

pub fn compatibility(version: Version) -> PiCompatibility {
    if !pi::supports(version) {
        PiCompatibility::NeedsAppUpdate
    } else if pi::is_untested(version) {
        PiCompatibility::Untested
    } else {
        PiCompatibility::Supported
    }
}

pub fn offline(installation: &Installation) -> bool {
    installation
        .launch
        .args
        .iter()
        .take_while(|s| *s != "--")
        .any(|s| s == "--offline")
        || installation
            .launch
            .variable("PI_OFFLINE")
            .is_some_and(|v| !v.is_empty())
}

pub fn automatic_check(installation: &Installation) -> bool {
    !offline(installation)
        && installation
            .launch
            .variable("PI_SKIP_VERSION_CHECK")
            .is_none_or(|v| v.is_empty())
}

/// 与 pi update 使用相同的发布源，拒绝模糊版本及意外的包名。
fn release_version(bytes: &[u8]) -> Option<Version> {
    let manifest: Value = serde_json::from_slice(bytes).ok()?;
    version_from(&manifest)
}

fn version_from(manifest: &Value) -> Option<Version> {
    if manifest.get("ok").is_some_and(|ok| ok != true) {
        return None;
    }
    if let Some(package) = manifest.get("packageName")
        && package.as_str() != Some(PI_PACKAGE)
    {
        return None;
    }
    let text = manifest["version"].as_str()?.trim();
    let version = Version::find_in(text)?;
    (version.to_string() == text).then_some(version)
}

/// 仅在主站传输失败时改查同一官方包。主站明确报错或内容不合规时停止。
fn latest_release(
    fetch: impl Fn(&str, &str) -> Result<Vec<u8>, String>,
) -> Result<(Version, &'static str), String> {
    match fetch(PI_RELEASE, "65536") {
        Ok(data) => release_version(&data).map(|version| (version, "pi.dev")),
        Err(error) => {
            let bytes = fetch(NPM_RELEASE, "65536").map_err(|_| error)?;
            serde_json::from_slice::<Value>(&bytes)
                .ok()
                .filter(|manifest| manifest["name"] == PI_PACKAGE)
                .and_then(|manifest| version_from(&manifest))
                .map(|version| (version, "npm"))
        }
    }
    .ok_or_else(|| t!("piup-invalid-response"))
}

pub fn check_core(installation: &Installation) -> Updates {
    if offline(installation) {
        return Updates {
            pi: CoreUpdate::Failed(t!("piup-offline")),
            ..Default::default()
        };
    }
    let (pi, source) = match latest_release(download_json) {
        Err(error) => (CoreUpdate::Failed(error), None),
        Ok((latest, source)) => {
            let status = match latest.cmp(&installation.version) {
                std::cmp::Ordering::Greater => CoreUpdate::Available(latest),
                std::cmp::Ordering::Less => CoreUpdate::Ahead(latest),
                std::cmp::Ordering::Equal => CoreUpdate::Current,
            };
            (status, Some(source))
        }
    };
    Updates {
        pi,
        source,
        ..Default::default()
    }
}

/// 只有显式请求完整检查才枚举扩展，常规检查只查询 Pi 版本。
pub fn check(installation: &Installation) -> Updates {
    let mut result = check_core(installation);
    if offline(installation) {
        return result;
    }
    result.packages = installed_packages(installation)
        .into_iter()
        .filter_map(|(source, path)| {
            let name = npm_name(&source)?;
            let current = package_version(&path)?;
            let latest = latest_version(&name)?;
            is_newer(&latest, &current).then_some(PackageUpdate {
                source,
                name,
                current,
                latest,
            })
        })
        .collect();
    result
}

fn validate_target(current: Version, expected: Version, live: CoreUpdate) -> Result<(), String> {
    if let CoreUpdate::Failed(error) = live {
        return Err(error);
    }
    if !pi::supports(expected) || expected <= current || live.available() != Some(expected) {
        return Err(t!("piup-release-changed"));
    }
    Ok(())
}

fn verify_version(actual: Version, expected: Version) -> Result<(), String> {
    if actual != expected || !pi::supports(actual) {
        return Err(t!(
            "piup-verify-failed",
            expected = expected,
            actual = actual
        ));
    }
    Ok(())
}

/// 更新前复核发布版本，命令退出后重新探测。仅返回验证通过的安装。
pub fn run(installation: &Installation, target: &Target) -> Result<Installation, String> {
    if offline(installation) {
        return Err(t!("piup-offline-mode"));
    }
    if let Target::Core(expected) = target {
        validate_target(installation.version, *expected, check_core(installation).pi)?;
        // 用户可能已在终端升级，或切换了 PATH 中的 Pi。
        let current = match pi::check_installation(&installation.launch) {
            Ok(current) => current,
            Err(pi::CheckError::Unsupported { installation }) => *installation,
            Err(_) => return Err(t!("piup-verify-unreadable")),
        };
        if current != *installation {
            return Err(t!("piup-release-changed"));
        }
    }
    let mut command = installation.command();
    command.args(target.args());
    if let Target::Package(source) = target {
        npm_name(source).ok_or_else(|| t!("pi-update-failed"))?;
        command.arg(source);
    }
    pi::run_with_timeout(&mut command, UPDATE_TIMEOUT).map_err(|_| t!("piup-command-failed"))?;
    let Target::Core(expected) = target else {
        return Ok(installation.clone());
    };
    let refreshed =
        pi::check_installation(&installation.launch).map_err(|_| t!("piup-verify-unreadable"))?;
    verify_version(refreshed.version, *expected)?;
    Ok(refreshed)
}

/// `(source, install path)` pairs from `pi list`.
fn installed_packages(installation: &Installation) -> Vec<(String, PathBuf)> {
    let Ok(output) =
        pi::run_with_timeout(installation.command().arg("list"), Duration::from_secs(15))
    else {
        return Vec::new();
    };
    parse_list(&output)
}

fn parse_list(text: &str) -> Vec<(String, PathBuf)> {
    let mut packages = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let source = line.trim();
        let is_source = line.starts_with("  ") && !line.starts_with("    ") && !source.is_empty();
        if !is_source {
            continue;
        }
        if let Some(next) = lines.peek()
            && next.starts_with("    ")
        {
            packages.push((source.to_string(), PathBuf::from(next.trim())));
            lines.next();
        }
    }
    packages
}

fn package_version(path: &Path) -> Option<String> {
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(path.join("package.json")).ok()?).ok()?;
    manifest["version"].as_str().map(str::to_string)
}

fn latest_version(name: &str) -> Option<String> {
    let url = format!("https://registry.npmjs.org/{name}/latest");
    let manifest: Value = serde_json::from_slice(&download_json(&url, "2097152").ok()?).ok()?;
    manifest["version"].as_str().map(str::to_string)
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (Version::find_in(latest), Version::find_in(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => latest != current,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_rejection_never_uses_fallback_and_fallback_checks_package_name() {
        use std::cell::Cell;
        let calls = Cell::new(0);
        let read = |_: &str, _: &str| {
            calls.set(calls.get() + 1);
            Ok(br#"{"ok":false,"version":"1.11.0"}"#.to_vec())
        };
        assert!(latest_release(read).is_err());
        assert_eq!(calls.get(), 1);
        let registry = |name: &str| {
            latest_release(|url, _| {
                if url == PI_RELEASE {
                    return Err("offline".into());
                }
                assert_eq!(url, NPM_RELEASE);
                Ok(serde_json::json!({"name":name,"version":"1.10.0"})
                    .to_string()
                    .into_bytes())
            })
        };
        let (version, source) = registry(PI_PACKAGE).unwrap();
        assert_eq!(version.to_string(), "1.10.0");
        assert_eq!(source, "npm");
        assert!(registry("wrong-package").is_err());
        assert_eq!(
            latest_release(|_, _| Err("offline".to_owned())),
            Err("offline".to_owned())
        );
    }

    #[test]
    fn accepts_only_an_unambiguous_stable_pi_release() {
        let version = Version::find_in("1.10.0").unwrap();
        assert_eq!(
            release_version(
                br#"{"packageName":"@earendil-works/pi-coding-agent","version":"1.10.0"}"#
            ),
            Some(version)
        );
        assert_eq!(release_version(br#"{"version":"1.10.0"}"#), Some(version));
        for bad in [
            "1.10.0-beta.1",
            "1.2",
            "v1.10.0",
            "1.10.0.1",
            "hello 1.10.0",
        ] {
            assert!(
                release_version(serde_json::json!({"version":bad}).to_string().as_bytes())
                    .is_none()
            );
        }
        assert!(release_version(br#"{"packageName":"different","version":"1.10.0"}"#).is_none());
        assert!(release_version(b"no connection").is_none());
        assert!(release_version(br#"{"ok":false,"version":"1.99.0"}"#).is_none());
    }

    #[test]
    fn core_update_never_includes_extensions_or_skips_version_checks() {
        let version = |s| Version::find_in(s).unwrap();
        let old = version("1.9.0");
        let next = version("1.10.0");
        let major = version("2.0.0");
        assert_eq!(Target::Core(next).args(), ["update", "--self"]);
        assert_eq!(Target::Models.args(), ["update", "--models"]);
        assert!(validate_target(old, next, CoreUpdate::Available(next)).is_ok());
        assert!(validate_target(old, next, CoreUpdate::Available(major)).is_err());
        assert!(validate_target(old, major, CoreUpdate::Available(major)).is_err());
        assert!(validate_target(next, old, CoreUpdate::Available(old)).is_err());
        assert!(validate_target(old, next, CoreUpdate::Failed("offline".to_string())).is_err());
        assert!(verify_version(old, next).is_err());
        assert!(verify_version(next, next).is_ok());
    }

    #[test]
    fn offline_mode_does_not_claim_pi_is_current() {
        let mut launch = pi::Launch::default();
        launch.env.push(("PI_OFFLINE".into(), "1".into()));
        let mut pi = Installation {
            executable: "pi".into(),
            version: pi::MIN_PI,
            launch,
            capabilities: Default::default(),
            stamp: Default::default(),
        };
        assert!(!automatic_check(&pi));
        assert!(matches!(check(&pi).pi, CoreUpdate::Failed(_)));
        pi.launch.env.clear();
        pi.launch.args.push("--offline".into());
        assert!(!automatic_check(&pi));
        assert!(matches!(check_core(&pi).pi, CoreUpdate::Failed(_)));
    }

    #[test]
    fn parses_pi_list_output() {
        let text = "User packages:\n  npm:pi-scraper\n    /home/u/.pi/agent/npm/node_modules/pi-scraper\n  npm:@gotgenes/pi-anthropic-auth\n    /home/u/.pi/agent/npm/node_modules/@gotgenes/pi-anthropic-auth\n";
        let packages = parse_list(text);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[1].0, "npm:@gotgenes/pi-anthropic-auth");
        assert!(packages[1].1.ends_with("@gotgenes/pi-anthropic-auth"));
    }

    #[test]
    fn only_unpinned_npm_sources_are_checked() {
        assert_eq!(
            npm_name("npm:pi-subagents").as_deref(),
            Some("pi-subagents")
        );
        assert_eq!(npm_name("npm:@scope/pkg").as_deref(), Some("@scope/pkg"));
        assert_eq!(npm_name("npm:pi-subagents@0.80.0"), None);
        assert_eq!(npm_name("npm:@scope/pkg@1.0.0"), None);
        assert_eq!(npm_name("git:github.com/a/b"), None);
        for invalid in [
            "npm:../pkg",
            "npm:@a/../pkg",
            "npm:a?b",
            "npm:--all",
            "npm:pkg[1-2]",
        ] {
            assert_eq!(npm_name(invalid), None);
        }
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(is_newer("0.85.0", "0.83.1"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        let version = |text| Version::find_in(text).unwrap();
        assert_eq!(compatibility(version("1.10.9")), PiCompatibility::Supported);
        assert_eq!(compatibility(version("1.11.0")), PiCompatibility::Untested);
        assert_eq!(
            compatibility(version("2.0.0")),
            PiCompatibility::NeedsAppUpdate
        );
    }
}
