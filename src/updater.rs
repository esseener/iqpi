//! [INPUT]: 外壳构建版本、已安装 Pi 版本、GitHub Releases（esseener/iqpi）与当前安装目标。
//! [OUTPUT]: 管理外壳检查、按需下载校验、便携版原子替换与重启，向外提供 UpdateStatus。
//! [POS]: 唯一负责 iqpi 外壳自身更新的状态机。Pi 内核更新仍由 pi_updates 独立处理。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

pub(crate) mod install;
mod release;

use std::time::{Duration, Instant};

use futures::channel::oneshot;
use gpui::{App, AppContext as _, Context, Entity, Global, Task};

use crate::pi::Version;

use install::InstallTarget;
use release::Release;

pub use release::REPOSITORY;
pub(crate) use release::configure_curl;

const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
const RETRY_INTERVAL: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    /// 检测到兼容的新版本，等待用户显式点击下载更新。
    Available(Version),
    Downloading(Version),
    /// 已校验并暂存到应用同卷，重启后完成原子替换。
    Ready(Version),
    UpToDate,
    Failed(String),
}

pub struct AutoUpdater {
    status: UpdateStatus,
    current: Version,
    /// 已安装 Pi 的版本；不兼容它的外壳发布会被跳过。
    pi: Option<Version>,
    /// 可更新的发行版目标（开发构建为 `None`）。
    target: Option<InstallTarget>,
    /// 最近一次检查发现、等待用户下载的发行元数据。
    pending: Option<Release>,
    /// 最近一次完成检查的时间，用于 6 小时定期提醒节流。
    last_check: Option<Instant>,
    /// 用户主动触发检查或下载的结果，由主窗口提示一次。
    manual_result: Option<UpdateStatus>,
    manual: bool,
    /// 若本次启动刚完成版本更新，记录更新前的版本号。
    updated_from: Option<String>,
    /// 等待 `app.checkUpdates` 结果的插件通道。
    waiters: Vec<oneshot::Sender<UpdateStatus>>,
    _task: Task<()>,
}

struct GlobalUpdater(Entity<AutoUpdater>);

impl Global for GlobalUpdater {}

impl AutoUpdater {
    pub fn init(cx: &mut App) {
        let updater = cx.new(|_cx| {
            let target = InstallTarget::detect();
            if let Some(target) = &target {
                target.cleanup_stale_backup();
            }
            Self {
                status: UpdateStatus::Idle,
                current: pretend_version().unwrap_or_else(Version::app),
                pi: None,
                target,
                pending: None,
                last_check: None,
                manual_result: None,
                manual: false,
                updated_from: remember_version(),
                waiters: Vec::new(),
                _task: Task::ready(()),
            }
        });
        cx.set_global(GlobalUpdater(updater));
    }

    pub fn global(cx: &App) -> Entity<AutoUpdater> {
        cx.global::<GlobalUpdater>().0.clone()
    }

    pub fn status(&self) -> &UpdateStatus {
        &self.status
    }

    pub fn can_update(&self) -> bool {
        self.target.is_some()
    }

    pub fn current_version(&self) -> Version {
        self.current
    }

    /// 供设置页判断是否存在可重试下载的待安装版本。
    pub fn pending_version(&self) -> Option<Version> {
        self.pending.as_ref().map(|release| release.version)
    }

    /// 取出一次用户主动检查或下载的结果。
    pub fn take_manual_result(&mut self) -> Option<UpdateStatus> {
        self.manual_result.take()
    }

    pub fn take_updated_from(&mut self) -> Option<String> {
        self.updated_from.take()
    }

    pub fn set_pi_version(&mut self, version: Version) {
        self.pi = Some(version);
    }

    /// 供插件 `app.checkUpdates` 调用并等待本次检查结束。
    pub fn check_and_wait(&mut self, cx: &mut Context<Self>) -> oneshot::Receiver<UpdateStatus> {
        let (sender, receiver) = oneshot::channel();
        self.waiters.push(sender);
        self.check(true, cx);
        receiver
    }

    fn report(&mut self, status: UpdateStatus, cx: &mut Context<Self>) {
        for waiter in self.waiters.drain(..) {
            waiter.send(status.clone()).ok();
        }
        self.manual_result = Some(status);
        cx.notify();
    }

    /// 开启定期提醒时由轮询触发：只检查新版本并提示，绝不静默下载。
    pub fn check_if_due(&mut self, cx: &mut Context<Self>) {
        if self.target.is_none() || env_disables_automatic_check() {
            return;
        }
        let delay = match &self.status {
            UpdateStatus::Checking
            | UpdateStatus::Available(_)
            | UpdateStatus::Downloading(_)
            | UpdateStatus::Ready(_) => return,
            UpdateStatus::Failed(_) => RETRY_INTERVAL,
            UpdateStatus::Idle | UpdateStatus::UpToDate => CHECK_INTERVAL,
        };
        if self
            .last_check
            .is_some_and(|checked| checked.elapsed() < delay)
        {
            return;
        }
        self.check(false, cx);
    }

    /// 查询 `esseener/iqpi` 的 GitHub Releases。发现新版后停在 `Available`，由用户确认下载。
    pub fn check(&mut self, manual: bool, cx: &mut Context<Self>) {
        if matches!(
            self.status,
            UpdateStatus::Checking | UpdateStatus::Downloading(_)
        ) {
            self.manual |= manual;
            return;
        }
        if let UpdateStatus::Ready(_) = self.status {
            if manual {
                self.report(self.status.clone(), cx);
            }
            return;
        }
        if self.target.is_none() {
            if manual {
                self.report(UpdateStatus::Failed(t!("update-not-in-dev-build")), cx);
            }
            return;
        }
        self.manual = manual;
        self.status = UpdateStatus::Checking;
        cx.notify();

        let current = self.current;
        let pi = self.pi;
        let mirror = crate::settings::Settings::get(cx).app_update_mirror.clone();
        let lookup =
            cx.background_spawn(
                async move { release::latest_release(current, pi, mirror.as_deref()) },
            );
        self._task = cx.spawn(async move |this, cx| {
            let found = lookup.await;
            this.update(cx, |this, cx| {
                this.last_check = Some(Instant::now());
                match found {
                    Ok(Some(found_release)) => {
                        let version = found_release.version;
                        this.pending = Some(found_release);
                        this.finish(UpdateStatus::Available(version), cx);
                    }
                    Ok(None) => {
                        this.pending = None;
                        this.finish(UpdateStatus::UpToDate, cx);
                    }
                    Err(error) => {
                        this.finish(UpdateStatus::Failed(error), cx);
                    }
                }
            })
            .ok();
        });
    }

    /// 用户点击「更新外壳」后，下载、核验 SHA-256 与自报版本并暂存到应用同卷。
    pub fn download_update(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.status,
            UpdateStatus::Checking | UpdateStatus::Downloading(_) | UpdateStatus::Ready(_)
        ) {
            return;
        }
        let Some(target) = self.target.clone() else {
            self.report(UpdateStatus::Failed(t!("update-not-in-dev-build")), cx);
            return;
        };
        let Some(found_release) = self.pending.clone() else {
            self.check(true, cx);
            return;
        };
        let version = found_release.version;
        let current = self.current;
        let mirror = crate::settings::Settings::get(cx).app_update_mirror.clone();
        self.manual = true;
        self.status = UpdateStatus::Downloading(version);
        cx.notify();

        let job = cx.background_spawn(async move {
            install::stage(&found_release, current, &target, mirror.as_deref())
        });
        self._task = cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| match result {
                Ok(()) => this.finish(UpdateStatus::Ready(version), cx),
                Err(error) => this.finish(UpdateStatus::Failed(error), cx),
            })
            .ok();
        });
    }

    fn finish(&mut self, status: UpdateStatus, cx: &mut Context<Self>) {
        if let UpdateStatus::Failed(error) = &status {
            eprintln!("iqpi: update check failed: {error}");
        }
        let was_manual = std::mem::take(&mut self.manual);
        if was_manual {
            self.report(status.clone(), cx);
        }
        self.status = match status {
            UpdateStatus::Failed(_) if !was_manual => UpdateStatus::Idle,
            status => status,
        };
        cx.notify();
    }

    /// 退出当前进程，由平台脚本原子替换旧版并启动新版。
    pub fn restart_to_update(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.target.clone() else {
            return;
        };
        if let Err(error) = install::apply_and_relaunch(&target) {
            self.status = UpdateStatus::Failed(error.clone());
            self.manual_result = Some(UpdateStatus::Failed(error));
            cx.notify();
            return;
        }
        cx.quit();
    }

    /// 重启应用；若已有暂存更新则顺便完成切换。
    pub fn restart(&mut self, cx: &mut Context<Self>) {
        if self.target.is_some() && matches!(self.status, UpdateStatus::Ready(_)) {
            self.restart_to_update(cx);
            return;
        }
        if let Err(error) = install::relaunch_only(self.target.as_ref()) {
            self.manual_result = Some(UpdateStatus::Failed(error));
            cx.notify();
            return;
        }
        cx.quit();
    }
}

fn env_disables_automatic_check() -> bool {
    ["PI_OFFLINE", "PI_SKIP_VERSION_CHECK"].iter().any(|key| {
        std::env::var(key)
            .ok()
            .is_some_and(|val| !val.is_empty() && val != "0" && !val.eq_ignore_ascii_case("false"))
    })
}

/// 测试辅助：`IQPI_PRETEND_VERSION=0.9.0` 让应用按该版本号比对远端发布。
fn pretend_version() -> Option<Version> {
    Version::find_in(&std::env::var("IQPI_PRETEND_VERSION").ok()?)
}

/// 记录本次启动的版本号；若与上次不同则返回旧版本号用于展示更新提示。
fn remember_version() -> Option<String> {
    let path = crate::sessions::app_data_directory()?.join("last-version");
    let current = env!("CARGO_PKG_VERSION");
    let previous = std::fs::read_to_string(&path).ok();
    if previous.as_deref().map(str::trim) != Some(current) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, current);
    }
    previous
        .map(|previous| previous.trim().to_string())
        .filter(|previous| previous != current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use install::{InstallTarget, is_dev_build_path, target_of};
    use release::{asset_matches, newer_releases, parse_sha256sums, release_supports};
    use serde_json::json;
    use std::path::Path;

    fn version(text: &str) -> Version {
        Version::find_in(text).unwrap()
    }

    fn sample_releases() -> serde_json::Value {
        let release = |tag: &str, prerelease: bool, prefix: &str| {
            json!({
                "tag_name": tag,
                "draft": false,
                "prerelease": prerelease,
                "assets": [
                    {
                        "name": format!("{prefix}-{}-x86_64-windows.zip", &tag[1..]),
                        "browser_download_url": format!("https://example.com/{prefix}-{tag}.zip"),
                    },
                    {
                        "name": "SHA256SUMS.txt",
                        "browser_download_url": format!("https://example.com/{tag}-SHA256SUMS.txt"),
                    },
                    {
                        "name": "pi-compat.json",
                        "browser_download_url": format!("https://example.com/{tag}.json"),
                    },
                ],
            })
        };
        json!([
            release("v1.3.0", true, "iqpi"),
            release("v1.2.1", false, "pi-gpui"),
            release("v1.2.0", false, "iqpi"),
            release("v1.0.0", false, "iqpi"),
            release("v1.1.0", false, "iqpi"),
        ])
    }

    /// 机械护栏：iqpi 外壳更新源必须固定为自有仓库，绝不回退到上游仓库。
    #[test]
    fn update_source_is_pinned_to_iqpi_repository() {
        assert_eq!(REPOSITORY, "esseener/iqpi");
        assert!(!REPOSITORY.contains("bytesbay"));
        assert!(!REPOSITORY.contains("pi-gpui"));
    }

    #[test]
    fn no_system_takes_another_systems_or_upstream_download() {
        let names = [
            ("macos", "iqpi-1.2.3-x86_64.zip"),
            ("linux", "iqpi-1.2.3-linux-x86_64.tar.gz"),
            ("windows", "iqpi-1.2.3-x86_64-windows.zip"),
        ];
        for (os, _) in names {
            let taken: Vec<&str> = names
                .iter()
                .filter(|(_, name)| asset_matches(os, "x86_64", name))
                .map(|(owner, _)| *owner)
                .collect();
            assert_eq!(taken, [os]);
            // 上游命名资产必须全部拒绝。
            assert!(!asset_matches(os, "x86_64", "Pi-GPUI-1.2.3-x86_64.zip"));
            assert!(!asset_matches(
                os,
                "x86_64",
                "pi-gpui-1.2.3-x86_64-windows.zip"
            ));
            assert!(!asset_matches(
                os,
                "x86_64",
                "pi-gpui-1.2.3-linux-x86_64.tar.gz"
            ));
        }
    }

    #[test]
    fn newer_published_releases_newest_first_and_only_iqpi_assets() {
        let found = newer_releases(&sample_releases(), version("1.0.0"), "windows", "x86_64");
        let versions: Vec<String> = found
            .iter()
            .map(|release| release.version.to_string())
            .collect();
        // v1.3.0 为预发布版，v1.2.1 为上游命名的资产，均被跳过。
        assert_eq!(versions, ["1.2.0", "1.1.0"]);
        assert_eq!(found[0].asset_name, "iqpi-1.2.0-x86_64-windows.zip");
        assert_eq!(
            found[0].sha256_url.as_deref(),
            Some("https://example.com/v1.2.0-SHA256SUMS.txt")
        );
        assert_eq!(
            found[0].compat_url.as_deref(),
            Some("https://example.com/v1.2.0.json")
        );
        assert!(newer_releases(&sample_releases(), version("1.0.0"), "macos", "x86_64").is_empty());
        assert!(
            newer_releases(&sample_releases(), version("1.2.0"), "windows", "x86_64").is_empty()
        );
    }

    #[test]
    fn compat_file_decides_whether_a_release_fits_pi() {
        let compat =
            json!({ "app": "1.1.0", "pi": { "min": "1.5.0", "major": 1, "tested": "1.10" } });
        assert!(release_supports(&compat, version("1.5.2")));
        assert!(release_supports(&compat, version("1.10.0")));
        assert!(!release_supports(&compat, version("1.4.9")));
        assert!(!release_supports(&compat, version("2.0.0")));
        assert!(release_supports(&json!({}), version("1.4.0")));
    }

    #[test]
    fn sha256sums_parser_matches_standard_and_path_prefixed_entries() {
        let hash = "d746c16a4d29887e3257e9511ef915c7f800bf4b4cf3d2eba08222694ab7e9cb";
        let upper = hash.to_ascii_uppercase();
        let text = format!(
            "# comment\n\
             {upper}  iqpi-1.0.1-x86_64-windows.zip\n\
             {hash} *target/release/iqpi-1.0.2-x86_64-windows.zip\n\
             not-a-hash  iqpi-1.0.3-x86_64-windows.zip\n"
        );
        assert_eq!(
            parse_sha256sums(&text, "iqpi-1.0.1-x86_64-windows.zip").as_deref(),
            Some(hash)
        );
        assert_eq!(
            parse_sha256sums(&text, "iqpi-1.0.2-x86_64-windows.zip").as_deref(),
            Some(hash)
        );
        assert_eq!(
            parse_sha256sums(&text, "iqpi-1.0.3-x86_64-windows.zip"),
            None
        );
        assert_eq!(
            parse_sha256sums(&text, "iqpi-9.9.9-x86_64-windows.zip"),
            None
        );
    }

    #[test]
    fn mirror_candidates_prioritize_custom_https_and_fallback_github_downloads() {
        let gh = "https://github.com/esseener/iqpi/releases/download/v1.0.1/iqpi-1.0.1-x86_64-windows.zip";
        let default_chain = release::download_candidates(gh, None);
        assert_eq!(default_chain[0], gh);
        assert!(default_chain.len() >= 2);
        assert!(default_chain[1].ends_with(gh));

        let custom_chain = release::download_candidates(gh, Some("https://mirror.example.com/"));
        assert_eq!(
            custom_chain,
            vec![format!("https://mirror.example.com/{gh}"), gh.to_string()]
        );

        // 非 HTTPS 镜像会被直接忽略，仍保持官方直连。
        let insecure = release::download_candidates(gh, Some("http://evil.example.com"));
        assert_eq!(insecure[0], gh);
    }

    #[test]
    fn tampered_mirror_fails_checksum_and_falls_back_to_direct_source() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};

        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("iqpi-mirror-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let good_payload = b"GOOD-PORTABLE-ARCHIVE-BYTES";
        let good_file = root.join("good.zip");
        std::fs::write(&good_file, good_payload).unwrap();
        let expected_sha = release::sha256_file(&good_file).unwrap();

        let tampered_payload = b"TAMPERED-MIRROR-HTML";
        let tampered_file = root.join("tampered.zip");
        std::fs::write(&tampered_file, tampered_payload).unwrap();
        let forged_sha = release::sha256_file(&tampered_file).unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let sums = format!("{expected_sha}  iqpi-1.0.1-x86_64-windows.zip\n");
        let forged_sums = format!("{forged_sha}  iqpi-1.0.1-x86_64-windows.zip\n");
        let stop = Arc::new(AtomicBool::new(false));
        let stop_server = Arc::clone(&stop);
        let visited = Arc::new(Mutex::new(Vec::<String>::new()));
        let visited_server = Arc::clone(&visited);

        let server = std::thread::spawn(move || {
            while !stop_server.load(Ordering::SeqCst) {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                if stop_server.load(Ordering::SeqCst) {
                    break;
                }
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                visited_server.lock().unwrap().push(path.to_string());
                let body: Vec<u8> =
                    if path.starts_with("/mirror/") && path.ends_with("SHA256SUMS.txt") {
                        forged_sums.as_bytes().to_vec()
                    } else if path.starts_with("/mirror/") {
                        tampered_payload.to_vec()
                    } else if path == "/asset.zip" {
                        good_payload.to_vec()
                    } else if path == "/SHA256SUMS.txt" {
                        sums.as_bytes().to_vec()
                    } else {
                        b"404".to_vec()
                    };
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&body);
            }
        });

        let rel = release::Release {
            version: version("1.0.1"),
            asset_name: "iqpi-1.0.1-x86_64-windows.zip".into(),
            url: format!("http://{addr}/asset.zip"),
            compat_url: None,
            sha256_url: Some(format!("http://{addr}/SHA256SUMS.txt")),
            asset_digest: None,
        };
        let dest = root.join("downloaded.zip");
        let outcome = release::download_and_verify(
            &rel,
            version("1.0.0"),
            &dest,
            Some(&format!("http://{addr}/mirror")),
        );
        stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(addr);
        let _ = server.join();

        outcome.expect("corrupted mirror must fall back to valid primary");
        assert_eq!(std::fs::read(&dest).unwrap(), good_payload);
        let paths = visited.lock().unwrap();
        assert!(
            !paths
                .iter()
                .any(|p| p.starts_with("/mirror/") && p.ends_with("SHA256SUMS.txt")),
            "checksum file must only be fetched directly: {paths:?}"
        );
        assert!(paths.iter().any(|p| p == "/SHA256SUMS.txt"));
        assert!(
            paths
                .iter()
                .any(|p| p.starts_with("/mirror/") && p.ends_with("/asset.zip"))
        );
        assert!(paths.iter().any(|p| p == "/asset.zip"));
        drop(paths);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn unverified_release_never_uses_mirrors() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};

        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("iqpi-nomirror-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_server = Arc::clone(&stop);
        let visited = Arc::new(Mutex::new(Vec::<String>::new()));
        let visited_server = Arc::clone(&visited);

        let server = std::thread::spawn(move || {
            while !stop_server.load(Ordering::SeqCst) {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                if stop_server.load(Ordering::SeqCst) {
                    break;
                }
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                visited_server.lock().unwrap().push(path.to_string());
                let body = if path == "/asset.zip" {
                    b"DIRECT-ONLY-BYTES".as_slice()
                } else {
                    b"FORBIDDEN-MIRROR".as_slice()
                };
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(body);
            }
        });

        let rel = release::Release {
            version: version("1.0.1"),
            asset_name: "iqpi-1.0.1-x86_64-windows.zip".into(),
            url: format!("http://{addr}/asset.zip"),
            compat_url: None,
            sha256_url: None,
            asset_digest: None,
        };
        let dest = root.join("downloaded.zip");
        let outcome = release::download_and_verify(
            &rel,
            version("1.0.0"),
            &dest,
            Some(&format!("http://{addr}/mirror")),
        );
        stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(addr);
        let _ = server.join();

        outcome.expect("direct download without checksum should succeed");
        assert_eq!(std::fs::read(&dest).unwrap(), b"DIRECT-ONLY-BYTES");
        let paths = visited.lock().unwrap();
        assert_eq!(paths.as_slice(), ["/asset.zip"]);
        drop(paths);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn newer_releases_extracts_api_sha256_digest() {
        let hex = "A".repeat(64);
        let payload = json!([
            {
                "tag_name": "v1.2.0",
                "draft": false,
                "prerelease": false,
                "assets": [
                    {
                        "name": "iqpi-1.2.0-x86_64-windows.zip",
                        "browser_download_url": "https://example.com/iqpi-1.2.0.zip",
                        "digest": format!("SHA256:{hex}"),
                    }
                ],
            },
            {
                "tag_name": "v1.1.0",
                "draft": false,
                "prerelease": false,
                "assets": [
                    {
                        "name": "iqpi-1.1.0-x86_64-windows.zip",
                        "browser_download_url": "https://example.com/iqpi-1.1.0.zip",
                        "digest": "sha256:not-valid-hex",
                    }
                ],
            }
        ]);
        let found = newer_releases(&payload, version("1.0.0"), "windows", "x86_64");
        assert_eq!(found.len(), 2);
        assert_eq!(
            found[0].asset_digest.as_deref(),
            Some(hex.to_ascii_lowercase().as_str())
        );
        assert_eq!(found[1].asset_digest, None);
    }

    #[test]
    fn dev_build_paths_are_excluded_from_self_update() {
        assert!(is_dev_build_path(Path::new(
            "D:/iqpi/src-repo/target/debug/iqpi.exe"
        )));
        assert!(is_dev_build_path(Path::new(
            "D:/iqpi/src-repo/target/release/iqpi.exe"
        )));
        assert!(is_dev_build_path(Path::new(
            "D:/iqpi/src-repo/target/x86_64-pc-windows-msvc/release/iqpi.exe"
        )));
        assert!(!is_dev_build_path(Path::new("D:/iqpi/iqpi.exe")));
        assert!(!is_dev_build_path(Path::new(
            "C:/Users/Alice/AppData/Local/iqpi/iqpi.exe"
        )));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_portable_install_target_accepts_portable_and_rejects_dev() {
        let portable = Path::new(r"D:\iqpi\iqpi.exe");
        assert_eq!(
            target_of(portable),
            Some(InstallTarget::PortableWindows {
                dir: Path::new(r"D:\iqpi").to_path_buf(),
                exe: portable.to_path_buf(),
            })
        );
        assert_eq!(
            target_of(Path::new(r"D:\iqpi\src-repo\target\debug\iqpi.exe")),
            None
        );
        assert_eq!(
            target_of(Path::new(r"D:\iqpi\src-repo\target\release\iqpi.exe")),
            None
        );
        assert_eq!(target_of(Path::new(r"D:\iqpi\pi-gpui.exe")), None);
    }

    /// Windows 端到端实测：本地 HTTP 模拟 Release → SHA-256 校验 → 暂存 →
    /// 运行真实 PowerShell 便携版替换脚本 → 验证旧 exe 被替换、data 与用户目录毫发无伤。
    #[cfg(target_os = "windows")]
    #[test]
    fn windows_portable_self_update_swaps_exe_and_preserves_user_data() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::process::Command;

        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("iqpi-upd-e2e-{}-{nonce}", std::process::id()));
        let portable_dir = root.join("portable");
        let build_dir = root.join("pkg");
        std::fs::create_dir_all(portable_dir.join("data")).unwrap();
        std::fs::create_dir_all(portable_dir.join("日常助理")).unwrap();
        std::fs::create_dir_all(build_dir.join("iqpi").join("data")).unwrap();

        // 模拟老便携版与用户私有数据。
        std::fs::write(portable_dir.join("iqpi.exe"), b"OLD-IQPI-BINARY").unwrap();
        std::fs::write(portable_dir.join("LICENSE"), b"OLD-LICENSE").unwrap();
        std::fs::write(
            portable_dir.join("data").join("settings.json"),
            br#"{"wallpaper":"gold-leaf.png"}"#,
        )
        .unwrap();
        std::fs::write(
            portable_dir.join("日常助理").join("note.txt"),
            "请勿覆盖我的个人笔记",
        )
        .unwrap();

        // 编译一个极小的模拟新版 iqpi.exe（仅响应 --version 输出 "iqpi 9.9.9"）。
        let stub_rs = build_dir.join("stub.rs");
        let new_exe = build_dir.join("iqpi").join("iqpi.exe");
        std::fs::write(&stub_rs, r#"fn main() { println!("iqpi 9.9.9"); }"#).unwrap();
        let compile = Command::new("rustc")
            .arg(&stub_rs)
            .arg("-o")
            .arg(&new_exe)
            .output()
            .expect("rustc must be available for test");
        assert!(
            compile.status.success(),
            "rustc failed: {}",
            String::from_utf8_lossy(&compile.stderr)
        );
        let expected_new_bytes = std::fs::read(&new_exe).unwrap();
        std::fs::write(build_dir.join("iqpi").join("LICENSE"), b"NEW-MIT-LICENSE").unwrap();
        // 压缩包中的 data/ 含一个探针文件，验证更新逻辑绝不触碰或覆盖用户 data/。
        std::fs::write(
            build_dir
                .join("iqpi")
                .join("data")
                .join("should-not-copy.txt"),
            b"poison",
        )
        .unwrap();

        let asset_name = "iqpi-9.9.9-x86_64-windows.zip";
        let zip_path = build_dir.join(asset_name);
        let pack = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &format!(
                    "Compress-Archive -Path '{}' -DestinationPath '{}'",
                    build_dir.join("iqpi").display(),
                    zip_path.display()
                ),
            ])
            .output()
            .unwrap();
        assert!(pack.status.success(), "Compress-Archive failed");

        let zip_bytes = std::fs::read(&zip_path).unwrap();
        let zip_sha = release::sha256_file(&zip_path).unwrap();
        let sums_body = format!("{zip_sha}  {asset_name}\n");
        let compat_body = r#"{"app":"9.9.9","pi":{"min":"1.4.0","major":1,"tested":"1.10"}}"#;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let releases_body = json!([{
            "tag_name": "v9.9.9",
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": asset_name,
                    "browser_download_url": format!("http://{addr}/asset.zip"),
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": format!("http://{addr}/SHA256SUMS.txt"),
                },
                {
                    "name": "pi-compat.json",
                    "browser_download_url": format!("http://{addr}/pi-compat.json"),
                },
            ]
        }])
        .to_string();

        let server = std::thread::spawn(move || {
            for _ in 0..4 {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                let (content_type, body): (&str, Vec<u8>) = match path {
                    "/releases" => ("application/json", releases_body.as_bytes().to_vec()),
                    "/pi-compat.json" => ("application/json", compat_body.as_bytes().to_vec()),
                    "/SHA256SUMS.txt" => ("text/plain", sums_body.as_bytes().to_vec()),
                    "/asset.zip" => ("application/zip", zip_bytes.clone()),
                    _ => ("text/plain", b"not found".to_vec()),
                };
                let status = if path == "/" {
                    "404 Not Found"
                } else {
                    "200 OK"
                };
                let header = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&body);
            }
        });

        let current = version("1.0.0");
        let found = release::latest_release_from(
            &format!("http://{addr}/releases"),
            current,
            Some(version("1.10.0")),
            None,
        )
        .unwrap()
        .expect("must discover v9.9.9");
        assert_eq!(found.version, version("9.9.9"));

        let target = InstallTarget::PortableWindows {
            dir: portable_dir.clone(),
            exe: portable_dir.join("iqpi.exe"),
        };
        install::stage(&found, current, &target, None).unwrap();
        let _ = server.join();

        let staged_dir = portable_dir.join(install::STAGED_DIR_NAME);
        assert!(staged_dir.join("iqpi.exe").is_file());
        assert!(!staged_dir.join("data").exists());

        // 运行真实的便携版替换脚本（测试中跳过 relaunch，只验证文件替换与清理）。
        let script = install::build_windows_swap_script(
            999_999,
            &portable_dir,
            &portable_dir.join("iqpi.exe"),
            &staged_dir,
            &portable_dir.join(install::BACKUP_EXE_NAME),
            false,
        );
        let swap = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .current_dir(std::env::temp_dir())
            .output()
            .unwrap();
        assert!(
            swap.status.success(),
            "swap script failed: {}",
            String::from_utf8_lossy(&swap.stderr)
        );

        // 验证结果：新 exe 到位、许可更新、临时目录与旧备份清空、用户 data 与同级目录毫发无伤。
        assert_eq!(
            std::fs::read(portable_dir.join("iqpi.exe")).unwrap(),
            expected_new_bytes
        );
        assert_eq!(
            std::fs::read(portable_dir.join("LICENSE")).unwrap(),
            b"NEW-MIT-LICENSE"
        );
        assert!(!staged_dir.exists());
        assert!(!portable_dir.join(install::BACKUP_EXE_NAME).exists());
        assert_eq!(
            std::fs::read(portable_dir.join("data").join("settings.json")).unwrap(),
            br#"{"wallpaper":"gold-leaf.png"}"#
        );
        assert!(
            !portable_dir
                .join("data")
                .join("should-not-copy.txt")
                .exists()
        );
        assert_eq!(
            std::fs::read_to_string(portable_dir.join("日常助理").join("note.txt")).unwrap(),
            "请勿覆盖我的个人笔记"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn windows_proxy_and_redirect_fallbacks_parse_cleanly() {
        assert_eq!(
            release::parse_windows_proxy_server("127.0.0.1:7897").as_deref(),
            Some("http://127.0.0.1:7897")
        );
        assert_eq!(
            release::parse_windows_proxy_server("http=127.0.0.1:8080;https=127.0.0.1:8443")
                .as_deref(),
            Some("http://127.0.0.1:8443")
        );
        assert_eq!(
            release::parse_windows_proxy_server("socks=127.0.0.1:1080").as_deref(),
            Some("socks5h://127.0.0.1:1080")
        );
        assert_eq!(release::parse_windows_proxy_server("   "), None);

        let headers = "HTTP/1.1 302 Found\r\nLocation: https://github.com/esseener/iqpi/releases/tag/v1.2.3\r\n";
        assert_eq!(
            release::parse_latest_redirect_version(headers),
            Some(version("1.2.3"))
        );

        let newer = json!({"app": "1.1.0", "pi": {"min": "1.4.0", "major": 1}});
        let found = release::parse_compat_release(
            &newer,
            version("1.0.0"),
            Some(version("1.10.0")),
            "windows",
            "x86_64",
        )
        .expect("newer compatible release");
        assert_eq!(found.version, version("1.1.0"));
        assert_eq!(
            found.sha256_url.as_deref(),
            Some("https://github.com/esseener/iqpi/releases/download/v1.1.0/SHA256SUMS.txt")
        );
        assert!(
            release::parse_compat_release(
                &newer,
                version("1.1.0"),
                Some(version("1.10.0")),
                "windows",
                "x86_64"
            )
            .is_none()
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn only_the_release_bundle_is_updated() {
        let root = std::env::temp_dir().join(format!("iqpi-bundles-{}", std::process::id()));
        let bundle = |name: &str, identifier: Option<&str>| {
            let contents = root.join(name).join("Contents");
            std::fs::create_dir_all(contents.join("MacOS")).unwrap();
            if let Some(identifier) = identifier {
                std::fs::write(
                    contents.join("Info.plist"),
                    format!(
                        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\
                         <key>CFBundleIdentifier</key><string>{identifier}</string></dict></plist>"
                    ),
                )
                .unwrap();
            }
            contents.join("MacOS/iqpi")
        };
        assert_eq!(
            target_of(&bundle("IQPI.app", Some(install::BUNDLE_ID))),
            Some(InstallTarget::Bundle(root.join("IQPI.app")))
        );
        assert_eq!(
            target_of(&bundle("IQPI Dev.app", Some("dev.iqpi.dev"))),
            None
        );
        assert_eq!(target_of(&bundle("Broken.app", None)), None);
        assert_eq!(target_of(&root.join("target/release/iqpi")), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    #[test]
    fn linux_only_updates_app_bundle() {
        assert_eq!(
            target_of(Path::new("/opt/iqpi.app/bin/iqpi")),
            Some(InstallTarget::Bundle(
                Path::new("/opt/iqpi.app").to_path_buf()
            ))
        );
        assert_eq!(target_of(Path::new("/usr/bin/iqpi")), None);
    }
}
