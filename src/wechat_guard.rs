//! [INPUT]: Agent 目录下 wechat-assistant 的 session.lock、session.lock.mutex、handoff 文件与进程存活性探测。
//! [OUTPUT]: 提供 wechat_dir、HealReport、has_credentials、is_lock_free 与 heal_stale_locks，仅在持锁进程确认已死亡或崩溃滞留超时时清理僵尸锁，安全保护存活实例与登录凭证。
//! [POS]: iqpi 宿主层的微信通道前置守卫，避免断电/崩溃/异常强杀导致扩展锁永久死锁，同时不改写第三方扩展源码。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

const STALE_MUTEX_ORPHAN_MS: u64 = 15_000;
const STALE_MUTEX_MAX_MS: u64 = 60_000;
const CORRUPT_LOCK_AGE_MS: u64 = 15_000;
const STALE_HANDOFF_MS: u64 = 60_000;
const WINDOWS_TO_UNIX_EPOCH_MS: u64 = 11_644_473_600_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HealReport {
    pub removed_lock: bool,
    pub removed_mutex: bool,
    pub removed_handoffs: usize,
    pub owner_alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PidStatus {
    Alive,
    Dead,
    Unknown,
}

pub fn wechat_dir(agent_dir: &Path) -> PathBuf {
    agent_dir.join("wechat-assistant")
}

pub fn has_credentials(agent_dir: &Path) -> bool {
    let path = wechat_dir(agent_dir).join("credentials.json");
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() > 2)
}

pub fn is_lock_free(agent_dir: &Path) -> bool {
    !wechat_dir(agent_dir).join("session.lock").exists()
}

pub fn heal_stale_locks(agent_dir: &Path) -> HealReport {
    let dir = wechat_dir(agent_dir);
    heal_in_dir(&dir, now_ms(), live_pid_status)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

fn file_age_ms(path: &Path, now_ms: u64) -> Option<u64> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    let modified_ms = modified
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| u64::try_from(d.as_millis()).ok())?;
    Some(now_ms.saturating_sub(modified_ms))
}

fn heal_in_dir(
    dir: &Path,
    now_ms: u64,
    probe: impl Fn(u32, Option<u64>) -> PidStatus,
) -> HealReport {
    let mut report = HealReport::default();
    if !dir.is_dir() {
        return report;
    }

    let mutex_path = dir.join("session.lock.mutex");
    let fresh_mutex = mutex_path.exists()
        && file_age_ms(&mutex_path, now_ms).is_some_and(|age| age < STALE_MUTEX_ORPHAN_MS);
    if fresh_mutex {
        // 另一进程正处于抢锁或解锁临界区，严禁并发删除 session.lock / .mutex / handoff。
        report.owner_alive = true;
        return report;
    }

    let lock_path = dir.join("session.lock");
    match fs::read_to_string(&lock_path) {
        Ok(raw) => match serde_json::from_str::<Value>(&raw).ok() {
            Some(value) => {
                let pid = value["pid"]
                    .as_u64()
                    .filter(|&p| p > 0 && p <= u32::MAX as u64);
                let timestamp = value["timestamp"].as_u64();
                if let Some(pid) = pid {
                    match probe(pid as u32, timestamp) {
                        PidStatus::Dead => {
                            if fs::remove_file(&lock_path).is_ok() {
                                report.removed_lock = true;
                            }
                        }
                        PidStatus::Alive | PidStatus::Unknown => {
                            report.owner_alive = true;
                        }
                    }
                } else if file_age_ms(&lock_path, now_ms)
                    .is_some_and(|age| age >= CORRUPT_LOCK_AGE_MS)
                {
                    if fs::remove_file(&lock_path).is_ok() {
                        report.removed_lock = true;
                    }
                } else {
                    report.owner_alive = true;
                }
            }
            None => {
                if file_age_ms(&lock_path, now_ms).is_some_and(|age| age >= CORRUPT_LOCK_AGE_MS) {
                    if fs::remove_file(&lock_path).is_ok() {
                        report.removed_lock = true;
                    }
                } else {
                    report.owner_alive = true;
                }
            }
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => {
            // I/O 读取错误（如权限受限或共享占用）保持 Fail-Closed，视为可能仍有存活所有者。
            report.owner_alive = true;
        }
    }

    if mutex_path.exists()
        && let Some(age) = file_age_ms(&mutex_path, now_ms)
    {
        let stale =
            (!report.owner_alive && age >= STALE_MUTEX_ORPHAN_MS) || age >= STALE_MUTEX_MAX_MS;
        if stale && fs::remove_file(&mutex_path).is_ok() {
            report.removed_mutex = true;
        }
    }

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if !name_str.starts_with("session.lock.handoff-") {
                continue;
            }
            let path = entry.path();
            let expired = fs::read_to_string(&path)
                .ok()
                .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
                .and_then(|v| v["expiresAt"].as_u64())
                .is_some_and(|exp| exp < now_ms);
            let old = file_age_ms(&path, now_ms).is_some_and(|age| age >= STALE_HANDOFF_MS);
            if (!report.owner_alive || expired || old) && fs::remove_file(&path).is_ok() {
                report.removed_handoffs += 1;
            }
        }
    }

    report
}

#[cfg(any(target_os = "windows", test))]
fn filetime_to_unix_ms(high: u32, low: u32) -> u64 {
    let ticks = ((high as u64) << 32) | (low as u64);
    (ticks / 10_000).saturating_sub(WINDOWS_TO_UNIX_EPOCH_MS)
}

#[cfg(target_os = "windows")]
fn live_pid_status(pid: u32, lock_timestamp_ms: Option<u64>) -> PidStatus {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, FILETIME, HANDLE};
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::core::PWSTR;

    struct OwnedProcess(HANDLE);
    impl Drop for OwnedProcess {
        fn drop(&mut self) {
            // SAFETY: 持有 `OpenProcess` 返回的有效进程句柄，离开作用域即关闭。
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    const STILL_ACTIVE: u32 = 259;

    // SAFETY: 所有指针均为本栈/本地缓冲区且句柄由 `OwnedProcess` RAII 管理。
    unsafe {
        let handle = match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(h) => OwnedProcess(h),
            Err(err) => {
                return if err.code() == ERROR_ACCESS_DENIED.to_hresult() {
                    PidStatus::Unknown
                } else {
                    PidStatus::Dead
                };
            }
        };

        let mut exit_code = 0u32;
        if GetExitCodeProcess(handle.0, &mut exit_code).is_err() || exit_code != STILL_ACTIVE {
            return PidStatus::Dead;
        }

        if let Some(lock_ts) = lock_timestamp_ms {
            let mut creation = FILETIME::default();
            let mut exit = FILETIME::default();
            let mut kernel = FILETIME::default();
            let mut user = FILETIME::default();
            if GetProcessTimes(handle.0, &mut creation, &mut exit, &mut kernel, &mut user).is_ok() {
                let proc_start_ms =
                    filetime_to_unix_ms(creation.dwHighDateTime, creation.dwLowDateTime);
                if proc_start_ms > lock_ts.saturating_add(5_000) {
                    return PidStatus::Dead;
                }
            }
        }

        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        if QueryFullProcessImageNameW(
            handle.0,
            PROCESS_NAME_WIN32,
            PWSTR::from_raw(buf.as_mut_ptr()),
            &mut len,
        )
        .is_err()
        {
            let mut code = 0u32;
            if GetExitCodeProcess(handle.0, &mut code).is_err() || code != STILL_ACTIVE {
                return PidStatus::Dead;
            }
            return PidStatus::Unknown;
        }

        let path = OsString::from_wide(&buf[..len as usize]);
        let text = path.to_string_lossy();
        let base = text.rsplit(['\\', '/']).next().unwrap_or("");
        if base.eq_ignore_ascii_case("node.exe") || base.eq_ignore_ascii_case("pi.exe") {
            PidStatus::Alive
        } else {
            PidStatus::Dead
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn live_pid_status(pid: u32, _lock_timestamp_ms: Option<u64>) -> PidStatus {
    match std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(std::process::Stdio::null())
        .output()
    {
        Ok(out) if out.status.success() => PidStatus::Alive,
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr);
            if err.contains("Operation not permitted") || err.contains("EPERM") {
                PidStatus::Unknown
            } else {
                PidStatus::Dead
            }
        }
        Err(_) => PidStatus::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::Duration;

    fn test_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("iqpi-wechat-guard-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn future_now_from_mtime(path: &Path, age_ms: u64) -> u64 {
        let mtime = fs::metadata(path)
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        mtime.saturating_add(age_ms)
    }

    #[test]
    fn heals_dead_lock_stale_mutex_and_expired_handoff_while_preserving_credentials() {
        let dir = test_dir("dead");
        fs::write(dir.join("credentials.json"), br#"{"token":"x"}"#).unwrap();
        fs::write(dir.join("cursor.json"), br#"{"cursor":"c"}"#).unwrap();
        fs::write(
            dir.join("session.lock"),
            json!({"pid": 99999, "sessionId": "s1", "protocol": 1, "timestamp": 1000}).to_string(),
        )
        .unwrap();
        fs::write(dir.join("session.lock.mutex"), b"").unwrap();
        fs::write(
            dir.join("session.lock.handoff-abc"),
            json!({"requestId": "r1", "sessionId": "s1", "expiresAt": 10}).to_string(),
        )
        .unwrap();

        let now = future_now_from_mtime(&dir.join("session.lock.mutex"), 20_000);
        let report = heal_in_dir(&dir, now, |_, _| PidStatus::Dead);
        assert_eq!(
            report,
            HealReport {
                removed_lock: true,
                removed_mutex: true,
                removed_handoffs: 1,
                owner_alive: false,
            }
        );
        assert!(!dir.join("session.lock").exists());
        assert!(!dir.join("session.lock.mutex").exists());
        assert!(!dir.join("session.lock.handoff-abc").exists());
        assert!(dir.join("credentials.json").exists());
        assert!(dir.join("cursor.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn preserves_alive_lock_and_fresh_mutex_but_clears_long_orphan_mutex() {
        let dir = test_dir("alive");
        fs::write(
            dir.join("session.lock"),
            json!({"pid": 1234, "sessionId": "s1", "protocol": 1, "timestamp": 5000}).to_string(),
        )
        .unwrap();
        fs::write(dir.join("session.lock.mutex"), b"").unwrap();

        let fresh_now = future_now_from_mtime(&dir.join("session.lock.mutex"), 1_000);
        let r1 = heal_in_dir(&dir, fresh_now, |_, _| PidStatus::Alive);
        assert_eq!(
            r1,
            HealReport {
                removed_lock: false,
                removed_mutex: false,
                removed_handoffs: 0,
                owner_alive: true,
            }
        );
        assert!(dir.join("session.lock").exists());
        assert!(dir.join("session.lock.mutex").exists());

        let old_now = future_now_from_mtime(&dir.join("session.lock.mutex"), 90_000);
        let r2 = heal_in_dir(&dir, old_now, |_, _| PidStatus::Alive);
        assert!(!r2.removed_lock);
        assert!(r2.removed_mutex);
        assert!(r2.owner_alive);
        assert!(dir.join("session.lock").exists());
        assert!(!dir.join("session.lock.mutex").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_pid_fails_closed_and_corrupt_lock_waits_for_age_threshold() {
        let dir = test_dir("unknown-corrupt");
        fs::write(
            dir.join("session.lock"),
            json!({"pid": 4321, "sessionId": "s2"}).to_string(),
        )
        .unwrap();
        let now = future_now_from_mtime(&dir.join("session.lock"), 30_000);
        let r1 = heal_in_dir(&dir, now, |_, _| PidStatus::Unknown);
        assert!(!r1.removed_lock);
        assert!(r1.owner_alive);
        assert!(dir.join("session.lock").exists());

        fs::write(dir.join("session.lock"), b"{broken json").unwrap();
        let fresh = future_now_from_mtime(&dir.join("session.lock"), 1_000);
        let r2 = heal_in_dir(&dir, fresh, |_, _| PidStatus::Dead);
        assert!(!r2.removed_lock);
        assert!(dir.join("session.lock").exists());

        let aged = future_now_from_mtime(&dir.join("session.lock"), 20_000);
        let r3 = heal_in_dir(&dir, aged, |_, _| PidStatus::Dead);
        assert!(r3.removed_lock);
        assert!(!dir.join("session.lock").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn filetime_conversion_matches_unix_ms() {
        // 2026-01-01T00:00:00Z = 1767225600000 ms
        let expected_ms = 1_767_225_600_000u64;
        let ticks = (expected_ms + WINDOWS_TO_UNIX_EPOCH_MS) * 10_000;
        let high = (ticks >> 32) as u32;
        let low = (ticks & 0xffff_ffff) as u32;
        assert_eq!(filetime_to_unix_ms(high, low), expected_ms);
        assert!(Duration::from_millis(STALE_MUTEX_ORPHAN_MS) < Duration::from_secs(60));
    }

    #[test]
    fn credentials_and_lock_free_helpers_check_expected_files() {
        let root = test_dir("creds");
        assert!(!has_credentials(&root));
        assert!(is_lock_free(&root));

        let dir = wechat_dir(&root);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("credentials.json"), b"{}").unwrap();
        assert!(!has_credentials(&root));
        fs::write(dir.join("credentials.json"), br#"{"token":"ok"}"#).unwrap();
        assert!(has_credentials(&root));

        fs::write(dir.join("session.lock"), b"{}").unwrap();
        assert!(!is_lock_free(&root));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn fresh_mutex_prevents_removing_concurrently_updating_lock() {
        let dir = test_dir("fresh-mutex");
        fs::write(
            dir.join("session.lock"),
            json!({"pid": 99999, "sessionId": "s3"}).to_string(),
        )
        .unwrap();
        fs::write(dir.join("session.lock.mutex"), b"").unwrap();
        let fresh_now = future_now_from_mtime(&dir.join("session.lock.mutex"), 100);
        let report = heal_in_dir(&dir, fresh_now, |_, _| PidStatus::Dead);
        assert!(report.owner_alive);
        assert!(!report.removed_lock);
        assert!(!report.removed_mutex);
        assert!(dir.join("session.lock").exists());
        assert!(dir.join("session.lock.mutex").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_live_pid_probe_rejects_non_node_current_test_binary() {
        assert_eq!(live_pid_status(std::process::id(), None), PidStatus::Dead);
    }
}
