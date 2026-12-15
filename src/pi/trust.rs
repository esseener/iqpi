//! [INPUT]: 本次会话的真实工作目录、Pi 配置目录和用户确认的信任范围。
//! [OUTPUT]: 返回最近的继承决定，按 Pi 的路径规则更新项目或父目录。
//! [POS]: 只修改当前配置下的 trust.json。与 Pi 共用写锁，不改全局默认策略。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::settings_file;
use crate::platform;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Allow,
    Parent,
    Deny,
    Inherit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trust {
    pub project: PathBuf,
    pub saved: Option<(PathBuf, bool)>,
    inherited: Option<(PathBuf, bool)>,
    file: PathBuf,
}

fn same(key: &str, path: &Path) -> bool {
    #[cfg(windows)]
    {
        key.replace('/', "\\").to_lowercase() == path.to_string_lossy().to_lowercase()
    }
    #[cfg(not(windows))]
    {
        Path::new(key) == path
    }
}

fn nearest(data: &Value, dir: &Path) -> Result<Option<(PathBuf, bool)>, String> {
    let entries = data.as_object().ok_or_else(|| t!("trust-invalid"))?;
    if entries.values().any(|v| !v.is_null() && !v.is_boolean()) {
        return Err(t!("trust-invalid"));
    }
    for ancestor in dir.ancestors() {
        let mut decision = None;
        for (key, value) in entries {
            if same(key, ancestor)
                && let Some(flag) = value.as_bool()
            {
                if decision.is_some_and(|previous| previous != flag) {
                    return Err(t!("trust-invalid"));
                }
                decision = Some(flag);
            }
        }
        if let Some(flag) = decision {
            return Ok(Some((ancestor.to_owned(), flag)));
        }
    }
    Ok(None)
}

fn set(entries: &mut Map<String, Value>, dir: &Path, flag: Option<bool>) -> Result<(), String> {
    let path = dir.to_str().ok_or_else(|| t!("trust-invalid"))?;
    entries.retain(|key, _| !same(key, dir));
    if let Some(flag) = flag {
        entries.insert(path.to_owned(), Value::Bool(flag));
    }
    Ok(())
}

impl Trust {
    fn inherited(data: &Value, project: &Path) -> Result<Option<(PathBuf, bool)>, String> {
        project
            .parent()
            .map(|parent| nearest(data, parent))
            .transpose()
            .map(Option::flatten)
    }

    pub fn override_flag(args: &[String]) -> Option<&str> {
        args.iter()
            .map(String::as_str)
            .take_while(|arg| *arg != "--")
            .filter(|arg| matches!(*arg, "--approve" | "-a" | "--no-approve" | "-na"))
            .last()
    }

    pub fn load(agent: &Path, workspace: &Path) -> Result<Self, String> {
        let project = platform::canonical(workspace).map_err(|_| t!("trust-invalid"))?;
        let file = agent.join("trust.json");
        let data = settings_file::read(&file)?;
        let saved = nearest(&data, &project)?;
        Ok(Self {
            inherited: Self::inherited(&data, &project)?,
            project,
            saved,
            file,
        })
    }

    pub fn apply(&self, choice: Choice) -> Result<Self, String> {
        let target = if choice == Choice::Parent {
            self.project.parent().ok_or_else(|| t!("trust-invalid"))?
        } else {
            &self.project
        };
        if platform::canonical(&self.project).as_ref().ok() != Some(&self.project) {
            return Err(t!("chat-command-changed"));
        }
        let data = settings_file::edit(&self.file, |data| {
            if nearest(data, &self.project)? != self.saved
                || (matches!(choice, Choice::Parent | Choice::Inherit)
                    && Self::inherited(data, &self.project)? != self.inherited)
            {
                return Err(t!("chat-command-changed"));
            }
            let entries = data.as_object_mut().ok_or_else(|| t!("trust-invalid"))?;
            if choice == Choice::Parent {
                set(entries, &self.project, None)?;
            }
            let flag = match choice {
                Choice::Allow | Choice::Parent => Some(true),
                Choice::Deny => Some(false),
                Choice::Inherit => None,
            };
            set(entries, target, flag)?;
            Ok(true)
        })?;
        Ok(Self {
            saved: nearest(&data, &self.project)?,
            inherited: Self::inherited(&data, &self.project)?,
            ..self.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn command_line_trust_stops_at_the_argument_separator() {
        let options = ["--approve", "-na", "--", "-a"].map(str::to_string);
        assert_eq!(Trust::override_flag(&options), Some("-na"));
        assert_eq!(Trust::override_flag(&options[2..]), None);
    }

    #[test]
    fn decisions_are_inherited_by_path_and_stale_choices_do_not_overwrite() {
        let agent = std::env::temp_dir().join(format!("iqpi-trust-{}", std::process::id()));
        fs::create_dir(&agent).unwrap();
        let folder = agent.join("project");
        fs::create_dir(&folder).unwrap();
        let original = Trust::load(&agent, &folder).unwrap();
        assert_eq!(original.saved, None);
        assert!(!original.file.exists());
        let denied = original.apply(Choice::Deny).unwrap();
        assert!(original.apply(Choice::Allow).is_err());
        assert_eq!(denied.saved, Some((denied.project.clone(), false)));
        // 子目录已经单独拒绝时，父目录的并发修改仍须重新核对。
        Trust::load(&agent, &agent)
            .unwrap()
            .apply(Choice::Deny)
            .unwrap();
        assert!(denied.apply(Choice::Parent).is_err());
        assert!(denied.apply(Choice::Inherit).is_err());
        let parent = Trust::load(&agent, &folder)
            .unwrap()
            .apply(Choice::Parent)
            .unwrap();
        assert_eq!(
            parent.saved,
            Some((platform::canonical(&agent).unwrap(), true))
        );
        let restored = parent
            .apply(Choice::Deny)
            .unwrap()
            .apply(Choice::Inherit)
            .unwrap();
        assert_eq!(parent, restored);
        let raw = r#"{"future":{"rule":"value"}}"#;
        fs::write(&parent.file, raw).unwrap();
        assert!(parent.apply(Choice::Deny).is_err());
        assert_eq!(fs::read_to_string(&parent.file).unwrap(), raw);
        fs::remove_file(parent.file).unwrap();
        fs::remove_dir(folder).unwrap();
        fs::remove_dir(agent).unwrap();
    }
}
