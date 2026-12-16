//! [INPUT]: GitHub Releases API 地址、当前外壳版本、已安装 Pi 版本与归档路径。
//! [OUTPUT]: 提供 esseener/iqpi 发布检索、平台资产匹配、pi-compat 校验与直连锚定 SHA-256 核验。
//! [POS]: 仅服务 src/updater.rs 与 install.rs；镜像仅搬运归档字节，校验值只取自直连 GitHub 源。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::pi::Version;

pub const REPOSITORY: &str = "esseener/iqpi";

/// 最多连续检查的新发布数量（按版本号从高到低），跳过与当前 Pi 不兼容的版本。
const RELEASES_TRIED: usize = 5;

/// GitHub Release 下载直连失败时的国内加速回退前缀；所有下载均受 SHA-256 严格校验。
const FALLBACK_MIRRORS: &[&str] = &["https://ghfast.top", "https://gh-proxy.com"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Release {
    pub version: Version,
    pub asset_name: String,
    pub url: String,
    /// `pi-compat.json`，用于确认该外壳版本兼容当前已安装的 Pi。
    pub compat_url: Option<String>,
    /// `SHA256SUMS.txt`，发布附带时必须通过 SHA-256 校验。
    pub sha256_url: Option<String>,
    /// GitHub Releases API `assets[].digest` 提供的直连 SHA-256 摘要。
    pub asset_digest: Option<String>,
}

/// 查询 `esseener/iqpi` 上比 `current` 更新且兼容 `pi` 的最新发布。
pub(super) fn latest_release(
    current: Version,
    pi: Option<Version>,
    mirror: Option<&str>,
) -> Result<Option<Release>, String> {
    let url = format!("https://api.github.com/repos/{REPOSITORY}/releases?per_page=30");
    latest_release_from(&url, current, pi, mirror)
}

pub(super) fn latest_release_from(
    releases_url: &str,
    current: Version,
    pi: Option<Version>,
    mirror: Option<&str>,
) -> Result<Option<Release>, String> {
    let releases: Value = serde_json::from_slice(&fetch(releases_url, current)?)
        .map_err(|error| t!("update-unexpected-answer", error = error))?;
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    for release in newer_releases(&releases, current, os, arch)
        .into_iter()
        .take(RELEASES_TRIED)
    {
        let (Some(pi), Some(compat_url)) = (pi, &release.compat_url) else {
            return Ok(Some(release));
        };
        let compat: Value = match fetch_with_fallback(compat_url, current, mirror)
            .and_then(|body| serde_json::from_slice(&body).map_err(|error| error.to_string()))
        {
            Ok(compat) => compat,
            Err(error) => {
                eprintln!("iqpi: skipping {} ({error})", release.version);
                continue;
            }
        };
        if release_supports(&compat, pi) {
            return Ok(Some(release));
        }
    }
    Ok(None)
}

/// 仅接受 HTTPS 下载地址；测试环境允许本机回环 HTTP。
pub(super) fn allowed_url(url: &str) -> bool {
    if url.starts_with("https://") {
        return true;
    }
    #[cfg(test)]
    if url.starts_with("http://127.0.0.1:") || url.starts_with("http://[::1]:") {
        return true;
    }
    false
}

pub(super) fn fetch(url: &str, current: Version) -> Result<Vec<u8>, String> {
    if !allowed_url(url) {
        return Err(t!("update-unexpected-answer", error = "unsupported url"));
    }
    let mut command = Command::new("curl");
    command
        .args(["-fsSL", "--max-time", "30"])
        .args(["-H", "Accept: application/vnd.github+json"])
        .args(["-H", &format!("User-Agent: iqpi/{current}")])
        .arg(url);
    crate::platform::hide_console(&mut command);
    let output = command
        .output()
        .map_err(|error| t!("update-could-not-run-curl", error = error))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(t!(
            "update-github-did-not-answer",
            error = String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// 构造发行附件下载候选链：
/// - 配置了合法 HTTPS `mirror` 时优先走该镜像，再回退官方直连；
/// - 未配置时优先官方直连，若为 `github.com` 发行链接则在失败时依次回退国内加速镜像。
pub(super) fn download_candidates(url: &str, mirror: Option<&str>) -> Vec<String> {
    let mut urls = Vec::new();
    let rewrite = |prefix: &str, target: &str| -> Option<String> {
        let trimmed = prefix.trim().trim_end_matches('/');
        if trimmed.is_empty() || !allowed_url(trimmed) {
            return None;
        }
        Some(format!("{trimmed}/{target}"))
    };
    if let Some(custom) = mirror
        && let Some(mirrored) = rewrite(custom, url)
    {
        urls.push(mirrored);
    }
    urls.push(url.to_string());
    if mirror.is_none() && url.starts_with("https://github.com/") {
        for fallback in FALLBACK_MIRRORS {
            if let Some(mirrored) = rewrite(fallback, url) {
                urls.push(mirrored);
            }
        }
    }
    urls
}

/// 按候选链依次抓取元数据（用于 `pi-compat.json` 和 `SHA256SUMS.txt`）。
pub(super) fn fetch_with_fallback(
    url: &str,
    current: Version,
    mirror: Option<&str>,
) -> Result<Vec<u8>, String> {
    let mut last_error = None;
    for candidate in download_candidates(url, mirror) {
        match fetch(&candidate, current) {
            Ok(bytes) => return Ok(bytes),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| t!("update-unexpected-answer", error = "empty candidates")))
}

/// 下载归档并强制核验 SHA-256：校验摘要只从直连 GitHub 源获取；无校验摘要时禁用镜像。
pub(super) fn download_and_verify(
    release: &Release,
    current: Version,
    destination: &Path,
    mirror: Option<&str>,
) -> Result<(), String> {
    let expected_sha = if let Some(digest) = &release.asset_digest {
        Some(digest.clone())
    } else if let Some(sha_url) = &release.sha256_url {
        let sums_bytes = fetch(sha_url, current)?;
        let sums = String::from_utf8_lossy(&sums_bytes);
        Some(
            parse_sha256sums(&sums, &release.asset_name)
                .ok_or_else(|| t!("update-checksum-missing", asset = release.asset_name))?,
        )
    } else {
        None
    };

    let candidates = if expected_sha.is_some() {
        download_candidates(&release.url, mirror)
    } else {
        vec![release.url.clone()]
    };

    let mut last_error = None;
    for candidate in candidates {
        let _ = std::fs::remove_file(destination);
        if let Err(error) = download_to(&candidate, current, destination) {
            last_error = Some(error);
            continue;
        }
        if let Some(expected) = &expected_sha {
            match sha256_file(destination) {
                Ok(actual) if actual == *expected => return Ok(()),
                Ok(_) => {
                    let _ = std::fs::remove_file(destination);
                    last_error = Some(t!("update-checksum-mismatch", asset = release.asset_name));
                    continue;
                }
                Err(error) => {
                    last_error = Some(error);
                    continue;
                }
            }
        }
        return Ok(());
    }
    Err(last_error.unwrap_or_else(|| t!("update-unexpected-answer", error = "download failed")))
}

pub(super) fn download_to(url: &str, current: Version, destination: &Path) -> Result<(), String> {
    if !allowed_url(url) {
        return Err(t!("update-unexpected-answer", error = "unsupported url"));
    }
    let mut command = Command::new("curl");
    command
        .args(["-fsSL", "--max-time", "900"])
        .args(["-H", &format!("User-Agent: iqpi/{current}")])
        .arg("-o")
        .arg(destination)
        .arg(url);
    crate::platform::hide_console(&mut command);
    let output = command
        .output()
        .map_err(|error| t!("update-could-not-run-curl", error = error))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(t!(
            "update-github-did-not-answer",
            error = String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// 仅匹配当前平台与架构的 `iqpi-*` 发行资产，绝不接收上游 `pi-gpui` 资产。
pub(super) fn asset_matches(os: &str, arch: &str, name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if !lower.starts_with("iqpi-") {
        return false;
    }
    lower.ends_with(&asset_suffix_for(os, arch))
}

/// `iqpi-1.2.3-aarch64.zip`（macOS）、`iqpi-1.2.3-linux-x86_64.tar.gz`（Linux）、
/// `iqpi-1.2.3-x86_64-windows.zip`（Windows）。各平台后缀互不包含。
pub(super) fn asset_suffix_for(os: &str, arch: &str) -> String {
    match os {
        "macos" => format!("-{arch}.zip"),
        "windows" => format!("-{arch}-windows.zip"),
        _ => format!("-linux-{arch}.tar.gz"),
    }
}

/// 筛选比 `current` 更新的正式发布，按版本号降序返回。
pub(super) fn newer_releases(
    releases: &Value,
    current: Version,
    os: &str,
    arch: &str,
) -> Vec<Release> {
    let mut found: Vec<Release> = releases
        .as_array()
        .into_iter()
        .flatten()
        .filter(|release| {
            release["draft"].as_bool() != Some(true)
                && release["prerelease"].as_bool() != Some(true)
        })
        .filter_map(|release| {
            let version = Version::find_in(release["tag_name"].as_str()?)?;
            if version <= current {
                return None;
            }
            let assets = release["assets"].as_array()?;
            let primary = assets.iter().find(|asset| {
                asset["name"]
                    .as_str()
                    .is_some_and(|name| asset_matches(os, arch, name))
            })?;
            let asset_name = primary["name"].as_str()?.to_string();
            let url = primary["browser_download_url"].as_str()?.to_string();
            let asset_url = |wanted: &str| {
                assets
                    .iter()
                    .find(|asset| asset["name"].as_str() == Some(wanted))
                    .and_then(|asset| asset["browser_download_url"].as_str())
                    .map(str::to_string)
            };
            Some(Release {
                version,
                asset_name,
                url,
                compat_url: asset_url("pi-compat.json"),
                sha256_url: asset_url("SHA256SUMS.txt"),
                asset_digest: primary["digest"].as_str().and_then(parse_api_digest),
            })
        })
        .collect();
    found.sort_by(|left, right| right.version.cmp(&left.version));
    found
}

/// 核验 `pi-compat.json` 是否覆盖已安装的 `pi` 版本（至少达到 `min` 且主版本相同）。
pub(super) fn release_supports(compat: &Value, pi: Version) -> bool {
    let min = compat["pi"]["min"].as_str().and_then(Version::find_in);
    let major = compat["pi"]["major"].as_u64();
    match (min, major) {
        (Some(min), Some(major)) => pi >= min && pi.major == major,
        _ => true,
    }
}

/// 解析 GitHub Releases API 的 `sha256:<64-hex>` 摘要字段。
pub(super) fn parse_api_digest(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let (algo, hex) = trimmed.split_once(':')?;
    if !algo.eq_ignore_ascii_case("sha256") {
        return None;
    }
    let hex = hex.trim();
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(hex.to_ascii_lowercase())
}

/// 从 `SHA256SUMS.txt` 提取目标资产的 64 位小写十六进制 SHA-256。
pub(super) fn parse_sha256sums(content: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.to_ascii_lowercase();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(2, char::is_whitespace);
        let digest = parts.next()?.trim();
        let file = parts.next()?.trim().trim_start_matches('*');
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
        if base.to_ascii_lowercase() == target {
            return Some(digest.to_ascii_lowercase());
        }
    }
    None
}

#[cfg(target_os = "windows")]
pub(super) fn sha256_file(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};

    let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).map_err(|error| error.to_string())?;
    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(not(target_os = "windows"))]
pub(super) fn sha256_file(path: &Path) -> Result<String, String> {
    let mut command = if cfg!(target_os = "macos") {
        let mut cmd = Command::new("shasum");
        cmd.args(["-a", "256"]);
        cmd
    } else {
        Command::new("sha256sum")
    };
    command.arg(path);
    let output = command.output().map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let digest = stdout
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(digest)
    } else {
        Err(t!(
            "update-unexpected-answer",
            error = "invalid sha256 output"
        ))
    }
}
