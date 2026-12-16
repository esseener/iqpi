//! [INPUT]: 窗口激活、单调时钟、本机安装、官方版本状态和各会话忙闲。
//! [OUTPUT]: 发现终端升级，按配置切换空闲会话，保留上次确认的版本号。
//! [POS]: 本机探测与联网提醒相互独立。首次安装期间暂停重复探测。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::{ChatView, HubView, InstallationState, Settings, SetupKey};
use crate::pi::{self, Installation, Version, capabilities::Stamp};
use crate::pi_updates::{self, CoreUpdate};
use crate::ui::prelude::*;
use gpui::{App, Context, Entity};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_secs(5 * 60);
const REPROBE: Duration = Duration::from_secs(30 * 60);
const RELEASE_CHECK: Duration = Duration::from_secs(6 * 60 * 60);
const NETWORK_RETRY: Duration = Duration::from_secs(15 * 60);

pub(super) struct Monitor {
    last_release: Option<Instant>,
    last_probe: Instant,
    probing: bool,
}

impl Default for Monitor {
    fn default() -> Self {
        Self {
            last_release: None,
            last_probe: Instant::now(),
            probing: false,
        }
    }
}

impl Monitor {
    pub(super) fn checked(&mut self) {
        self.last_release = Some(Instant::now());
    }

    pub(super) fn elapsed(&self) -> Option<u64> {
        self.last_release.map(|t| t.elapsed().as_secs() / 60)
    }

    fn due(&self, status: &CoreUpdate, now: Instant) -> bool {
        let delay = match status {
            CoreUpdate::Idle => return true,
            CoreUpdate::Checking => return false,
            CoreUpdate::Failed(_) => NETWORK_RETRY,
            _ => RELEASE_CHECK,
        };
        self.last_release
            .is_none_or(|t| now.duration_since(t) >= delay)
    }
}

pub(super) fn versions_json(versions: &HashMap<SetupKey, Version>) -> Value {
    Value::Array(
        versions
            .iter()
            .map(|(key, v)| json!([key, v.to_string()]))
            .collect(),
    )
}

fn parse_versions(state: &Value) -> HashMap<SetupKey, Version> {
    state["piVersions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|pair| {
            let [key, value] = pair.as_array()?.as_slice() else {
                return None;
            };
            let name = if key.is_null() {
                None
            } else {
                Some(key.as_str()?.to_owned().into())
            };
            let text = value.as_str()?;
            let version = Version::find_in(text)?;
            (version.to_string() == text).then_some((name, version))
        })
        .collect()
}

pub(super) fn load_versions(path: Option<&Path>) -> HashMap<SetupKey, Version> {
    path.and_then(|p| std::fs::read(p).ok())
        .and_then(|data| serde_json::from_slice(&data).ok())
        .map(|state| parse_versions(&state))
        .unwrap_or_default()
}

// 版本探测无需用户操作，不能用一次自动保存覆盖损坏或更高版本的项目清单。
fn can_record_version(path: &Path) -> bool {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes).is_ok_and(|state| {
            state["version"] == 1
                && state["workspaces"]
                    .as_array()
                    .is_some_and(|items| items.iter().all(|item| item["path"].is_string()))
        }),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

impl HubView {
    pub(super) fn start_pi_monitor(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                if this.update(cx, |this, cx| this.poll_pi(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub(super) fn remember_version(
        &mut self,
        key: &SetupKey,
        version: Version,
        cx: &mut Context<Self>,
    ) {
        let previous = self.known_versions.insert(key.clone(), version);
        if previous == Some(version) {
            return;
        }
        self.known_versions
            .retain(|name, _| name.is_none() || self.setups.contains_key(name));
        if let Some(setup) = self.setups.get_mut(key) {
            setup.changed_from = previous;
        }
        if self.state_path.as_deref().is_some_and(can_record_version) {
            self.save(cx);
        }
    }

    /// 激活会话会清空短提示。版本变化留在各自的启动配置下，直到用户关闭。
    pub(super) fn version_notice(&self, cx: &App) -> Option<(String, Color)> {
        if !self
            .setups
            .values()
            .any(|state| state.changed_from.is_some())
        {
            return None;
        }
        let key = self.viewed_setup(cx);
        let setup = self.setups.get(&key)?;
        let from = setup.changed_from?;
        let InstallationState::Ready(installed) = &setup.installation else {
            return None;
        };
        let name = key
            .as_ref()
            .map_or_else(|| "Pi".to_owned(), |v| format!("Pi · {v}"));
        Some((
            t!(
                "piup-local-change",
                name = name,
                from = from,
                to = installed.version
            ),
            Color::Default,
        ))
    }

    pub(super) fn dismiss_notice(&mut self, cx: &App) {
        if self.notice.take().is_none() {
            let key = self.viewed_setup(cx);
            if let Some(setup) = self.setups.get_mut(&key) {
                setup.changed_from = None;
            }
        }
    }

    pub(super) fn poll_pi(&mut self, cx: &mut Context<Self>) {
        #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
        if self.installer.busy() {
            return;
        }
        if self.pi_updating.is_some() || self.package_job.is_some() || !self.reloading.is_empty() {
            return;
        }
        if Settings::get(cx).pi_update_reminders {
            crate::updater::AutoUpdater::global(cx)
                .update(cx, |updater, cx| updater.check_if_due(cx));
        }
        for key in self.setups.keys().cloned().collect::<Vec<_>>() {
            let Some(setup) = self.setups.get_mut(&key) else {
                continue;
            };
            if setup.monitor.probing || matches!(setup.updates.pi, CoreUpdate::Checking) {
                continue;
            }
            let current = match &setup.installation {
                InstallationState::Checking => continue,
                InstallationState::Failed(_) => {
                    self.check_setup(key, cx);
                    continue;
                }
                InstallationState::Ready(current) => current.clone(),
            };
            let force = setup.monitor.last_probe.elapsed() >= REPROBE;
            setup.monitor.probing = true;
            let probe = current.clone();
            let job = cx.background_spawn(async move {
                // npm 更新时启动脚本可能不变。目录的 package.json 也必须检查。
                let stamp = Stamp::read(&probe.executable, probe.capabilities.manifest.as_deref());
                (force || stamp != probe.stamp).then(|| pi::check_installation(&probe.launch))
            });
            setup._updates_task = cx.spawn(async move |this, cx| {
                let result = job.await;
                this.update(cx, |this, cx| {
                    let Some(setup) = this.setups.get_mut(&key) else {
                        return;
                    };
                    setup.monitor.probing = false;
                    if this.pi_updating.is_some()
                        || this.package_job.is_some()
                        || !this.reloading.is_empty()
                        || setup.installation.update_candidate() != Some(&current)
                    {
                        return;
                    }
                    if let Some(local) = result {
                        setup.monitor.last_probe = Instant::now();
                        this.apply_local_pi(&key, &current, local, cx);
                    }
                    this.check_pi_updates(&key, cx);
                })
                .ok();
            });
        }
    }

    pub(super) fn apply_local_pi(
        &mut self,
        key: &SetupKey,
        old: &Installation,
        result: Result<Installation, pi::CheckError>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(new) if new != *old => {
                self.set_installation(key, InstallationState::Ready(new.clone()), cx);
                self.activate_updated_pi(key, &new, cx);
            }
            Ok(_) => {}
            Err(error) => {
                self.notice = Some((error.to_string(), Color::Warning));
                self.set_installation(key, InstallationState::Failed(error), cx);
            }
        }
        cx.notify();
    }

    pub(super) fn check_pi_updates(&mut self, key: &SetupKey, cx: &mut Context<Self>) {
        let Some(setup) = self.setups.get(key) else {
            return;
        };
        if Settings::get(cx).pi_update_reminders
            && setup.monitor.due(&setup.updates.pi, Instant::now())
            && setup
                .installation
                .update_candidate()
                .is_some_and(pi_updates::automatic_check)
            && self.pi_updating.is_none()
            && self.package_job.is_none()
        {
            self.start_pi_check(key, false, cx);
        }
    }

    pub(super) fn start_pi_check(&mut self, key: &SetupKey, manual: bool, cx: &mut Context<Self>) {
        let Some(setup) = self.setups.get_mut(key) else {
            return;
        };
        if matches!(setup.updates.pi, CoreUpdate::Checking) || !self.reloading.is_empty() {
            return;
        }
        let Some(old) = setup.installation.update_candidate().cloned() else {
            return;
        };
        setup.monitor.probing = false;
        setup.updates.pi = CoreUpdate::Checking;
        setup.updates.source = None;
        let key = key.clone();
        let probe = old.clone();
        let job = cx.background_spawn(async move {
            let local = manual.then(|| pi::check_installation(&probe.launch));
            let candidate = match &local {
                Some(Ok(found)) => Some(found),
                Some(Err(pi::CheckError::Unsupported { installation }))
                    if installation.version < pi::MIN_PI
                        && installation.version.major == pi::MIN_PI.major =>
                {
                    Some(installation.as_ref())
                }
                Some(Err(_)) => None,
                None => Some(&probe),
            };
            let status = candidate
                .filter(|pi| !pi_updates::offline(pi))
                .map(pi_updates::check_core)
                .unwrap_or_default();
            (local, status)
        });
        setup._updates_task = cx.spawn(async move |this, cx| {
            let (local, status) = job.await;
            this.update(cx, |this, cx| {
                if this.installation_of(&key).update_candidate() != Some(&old)
                    || Settings::get(cx).launch(&key) != old.launch
                {
                    return;
                }
                if let Some(result) = local {
                    this.apply_local_pi(&key, &old, result, cx);
                }
                if let Some(setup) = this.setups.get_mut(&key) {
                    setup.monitor.checked();
                    setup.updates.pi = status.pi;
                    setup.updates.source = status.source;
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    pub(super) fn activate_updated_pi(
        &mut self,
        key: &SetupKey,
        new: &Installation,
        cx: &mut Context<Self>,
    ) -> super::reload::Outcome {
        if self.providers_setup == *key && self.providers.is_some() && !self.providers_busy() {
            self.refresh_providers(cx);
        }
        let mut counts = super::reload::Outcome::default();
        for chat in self.open_chats() {
            if self.setup_key(chat.read(cx).workspace(), cx) != *key || !chat.read(cx).needs_pi(new)
            {
                continue;
            }
            if chat.read(cx).allows_automatic_reload() {
                chat.update(cx, |view, cx| view.restart(new.clone(), cx));
                counts.reloaded += 1;
            } else {
                counts.skipped += 1;
            }
        }
        counts
    }

    pub(super) fn resume_updated_chat(&self, chat: &Entity<ChatView>, cx: &mut Context<Self>) {
        if self.pi_updating.is_some() || self.package_job.is_some() || !self.reloading.is_empty() {
            return;
        }
        let key = self.setup_key(chat.read(cx).workspace(), cx);
        if let InstallationState::Ready(installation) = self.installation_of(&key)
            && chat.read(cx).needs_pi(installation)
            && chat.read(cx).allows_automatic_reload()
        {
            chat.update(cx, |view, cx| view.restart(installation.clone(), cx));
        }
    }

    pub(super) fn pending_pi_count(
        &self,
        key: &SetupKey,
        current: &Installation,
        cx: &App,
    ) -> usize {
        self.workspaces
            .iter()
            .filter(|e| self.setup_key(&e.path, cx) == *key)
            .flat_map(|e| &e.chats)
            .filter(|chat| chat.view.read(cx).needs_pi(current))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_checks_must_not_replace_invalid_state() {
        let path =
            std::env::temp_dir().join(format!("iqpi-version-check-{}.json", std::process::id()));
        let mut file = std::fs::File::create_new(&path).unwrap();
        use std::io::Write;
        file.write_all(b"{").unwrap();
        drop(file);
        assert!(!can_record_version(&path));
        std::fs::write(&path, br#"{"version":2,"workspaces":[]}"#).unwrap();
        assert!(!can_record_version(&path));
        std::fs::write(&path, br#"{"version":1,"workspaces":[]}"#).unwrap();
        assert!(can_record_version(&path));
        std::fs::remove_file(&path).unwrap();
        assert!(can_record_version(&path));
    }

    #[test]
    fn local_version_history_is_per_setup_and_has_no_launch_data() {
        let data =
            json!({"piVersions":[[null,"1.9.0"],["A","1.10.0"],["B","oops 2.0.0"],["C",5],{}]});
        let seen = parse_versions(&data);
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[&None].minor, 9);
        assert_eq!(seen[&Some("A".into())].minor, 10);
        assert_eq!(
            parse_versions(&json!({"piVersions":versions_json(&seen)})),
            seen
        );
    }
    #[test]
    fn reminders_back_off_on_errors_and_never_overlap() {
        let mut monitor = Monitor::default();
        assert!(monitor.due(&CoreUpdate::Idle, Instant::now()));
        monitor.checked();
        // 从实际检查时刻向前推进，避免新开机的系统没有六小时历史。
        let checked = monitor.last_release.unwrap();
        let retry = checked + NETWORK_RETRY;
        let regular = checked + RELEASE_CHECK;
        let second = Duration::from_secs(1);
        let error = CoreUpdate::Failed("offline".into());
        assert!(!monitor.due(&error, retry - second));
        assert!(monitor.due(&error, retry));
        assert!(!monitor.due(&CoreUpdate::Current, retry));
        assert!(!monitor.due(&CoreUpdate::Current, regular - second));
        assert!(monitor.due(&CoreUpdate::Current, regular));
        assert!(!monitor.due(&CoreUpdate::Checking, regular));
    }
}
