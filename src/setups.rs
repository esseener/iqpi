//! [INPUT]: settings.json 的 pi_setups 配置、用户主目录及规范化路径工具。
//! [OUTPUT]: 解析与序列化 PiSetup 列表，提供项目归属切换及结构化 CLI 启动参数读写。
//! [POS]: 项目启动配置底层模型，设置页与会话启动共用。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! pi setups: named ways to run pi, so each project can have its own.
//!
//! A setup is an entry of `pi_setups` in `settings.json`: which pi to run,
//! which agent directory it uses (its accounts, settings and extensions),
//! extra environment and arguments, and the projects that use it. A project
//! that no setup lists runs on the default one: the pi found on the system
//! with its own agent directory, as before setups existed.

use std::path::{Path, PathBuf};

use gpui::SharedString;
use serde_json::Value;

use crate::pi::Launch;

/// Which setup: its name, or `None` for the default one.
pub type SetupKey = Option<SharedString>;

pub const BOOL_FLAGS: [&str; 4] = [
    "--no-mcp",
    "--no-skills",
    "--no-extensions",
    "--no-context-files",
];

pub fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|arg| arg == flag)
}

pub fn set_flag(args: &mut Vec<String>, flag: &str, enabled: bool) {
    args.retain(|arg| arg != flag);
    if enabled {
        args.push(flag.to_owned());
    }
}

pub fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let prefix = format!("{flag}=");
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(rest) = arg.strip_prefix(&prefix) {
            return Some(rest.to_owned());
        }
        if arg == flag {
            return args.get(i + 1).cloned();
        }
        i += 1;
    }
    None
}

pub fn set_flag_value(args: &mut Vec<String>, flag: &str, value: Option<&str>) {
    let prefix = format!("{flag}=");
    let mut cleaned = Vec::with_capacity(args.len() + 2);
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            i += 2;
            continue;
        }
        if args[i].starts_with(&prefix) {
            i += 1;
            continue;
        }
        cleaned.push(args[i].clone());
        i += 1;
    }
    if let Some(raw) = value.map(str::trim).filter(|s| !s.is_empty()) {
        cleaned.push(flag.to_owned());
        cleaned.push(raw.to_owned());
    }
    *args = cleaned;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PiSetup {
    pub name: SharedString,
    pub launch: Launch,
    /// The project folders that run on this setup.
    pub projects: Vec<PathBuf>,
}

/// The setups of a settings file, and what is wrong with the entries that
/// were left out.
pub fn parse(value: &Value) -> (Vec<PiSetup>, Vec<String>) {
    let mut setups: Vec<PiSetup> = Vec::new();
    let mut problems = Vec::new();
    let entries = match value {
        Value::Null => return (setups, problems),
        Value::Array(entries) => entries,
        _ => {
            problems.push(t!("setups-not-a-list"));
            return (setups, problems);
        }
    };
    for (index, entry) in entries.iter().enumerate() {
        let name = entry["name"].as_str().map(str::trim).unwrap_or_default();
        if !entry.is_object() || name.is_empty() {
            problems.push(t!("setups-no-name", number = index + 1));
            continue;
        }
        if setups
            .iter()
            .any(|setup| setup.name.eq_ignore_ascii_case(name))
        {
            problems.push(t!("setups-duplicate", name = name));
            continue;
        }
        let path = |key: &str| {
            entry[key]
                .as_str()
                .map(str::trim)
                .filter(|path| !path.is_empty())
                .map(expand)
        };
        let env = entry["env"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(key, value)| {
                let value = match value {
                    Value::String(text) => text.clone(),
                    Value::Number(_) | Value::Bool(_) => value.to_string(),
                    _ => return None,
                };
                Some((key.clone(), value))
            })
            .collect();
        let args = entry["args"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|argument| argument.as_str().map(str::to_string))
            .collect();
        let mut projects: Vec<PathBuf> = Vec::new();
        for project in entry["projects"].as_array().into_iter().flatten() {
            let Some(project) = project
                .as_str()
                .map(str::trim)
                .filter(|path| !path.is_empty())
            else {
                continue;
            };
            let project = same_folder(&expand(project));
            // The first setup that lists a project has it.
            match setups
                .iter()
                .find(|setup| setup.projects.contains(&project))
            {
                Some(other) => problems.push(t!(
                    "setups-project-twice",
                    project = project.display(),
                    first = other.name,
                    second = name
                )),
                None if !projects.contains(&project) => projects.push(project),
                None => {}
            }
        }
        setups.push(PiSetup {
            name: name.to_string().into(),
            launch: Launch {
                executable: path("executable"),
                agent_dir: path("agent_dir"),
                env,
                args,
            },
            projects,
        });
    }
    (setups, problems)
}

/// `pi_setups` as it goes back into the file.
pub fn to_json(setups: &[PiSetup]) -> Value {
    Value::Array(
        setups
            .iter()
            .map(|setup| {
                let mut entry = serde_json::Map::new();
                entry.insert("name".into(), setup.name.to_string().into());
                if let Some(executable) = &setup.launch.executable {
                    entry.insert("executable".into(), shorten(executable).into());
                }
                if let Some(agent_dir) = &setup.launch.agent_dir {
                    entry.insert("agent_dir".into(), shorten(agent_dir).into());
                }
                if !setup.launch.env.is_empty() {
                    entry.insert(
                        "env".into(),
                        Value::Object(
                            setup
                                .launch
                                .env
                                .iter()
                                .map(|(key, value)| (key.clone(), value.clone().into()))
                                .collect(),
                        ),
                    );
                }
                if !setup.launch.args.is_empty() {
                    entry.insert("args".into(), setup.launch.args.clone().into());
                }
                entry.insert(
                    "projects".into(),
                    setup
                        .projects
                        .iter()
                        .map(|project| shorten(project))
                        .collect::<Vec<_>>()
                        .into(),
                );
                Value::Object(entry)
            })
            .collect(),
    )
}

/// The setup a project runs on, if any lists it.
pub fn of_project<'a>(setups: &'a [PiSetup], project: &Path) -> Option<&'a PiSetup> {
    let project = same_folder(project);
    setups
        .iter()
        .find(|setup| setup.projects.contains(&project))
}

pub fn named<'a>(setups: &'a [PiSetup], key: &SetupKey) -> Option<&'a PiSetup> {
    let name = key.as_ref()?;
    setups.iter().find(|setup| setup.name == *name)
}

/// `setups` with `project` moved to the setup `key` (out of every setup for
/// the default one).
pub fn assign(setups: &[PiSetup], project: &Path, key: &SetupKey) -> Vec<PiSetup> {
    let project = same_folder(project);
    let mut setups = setups.to_vec();
    for setup in &mut setups {
        setup.projects.retain(|listed| *listed != project);
        if Some(&setup.name) == key.as_ref() {
            setup.projects.push(project.clone());
        }
    }
    setups
}

/// `~/code` as a full path.
pub fn expand(path: &str) -> PathBuf {
    let home = crate::sessions::home_directory();
    match (
        path,
        path.strip_prefix("~/").or(path.strip_prefix("~\\")),
        home,
    ) {
        ("~", _, Some(home)) => home,
        (_, Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    }
}

/// A path under the home folder as `~/…`, the way it reads best in the file.
fn shorten(path: &Path) -> String {
    let text = crate::sessions::display_path(path);
    // Forward slashes also work on Windows and need no escaping in JSON.
    if cfg!(target_os = "windows") {
        text.replace('\\', "/")
    } else {
        text
    }
}

/// One spelling for a folder, so a project matches however it was typed.
fn same_folder(path: &Path) -> PathBuf {
    crate::platform::canonical(path).unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn no_setups_means_only_the_default_one() {
        assert_eq!(parse(&Value::Null), (Vec::new(), Vec::new()));
        let (setups, problems) = parse(&json!([]));
        assert!(setups.is_empty() && problems.is_empty());
        assert!(of_project(&setups, Path::new("/code/acme")).is_none());
    }

    #[test]
    fn a_setup_reads_its_fields_and_owns_its_projects() {
        let (setups, problems) = parse(&json!([
            {
                "name": "Work",
                "executable": "/opt/pi/bin/pi",
                "agent_dir": "/home/me/.pi/work",
                "env": { "HTTPS_PROXY": "http://proxy:3128", "PI_OFFLINE": 1 },
                "args": ["--no-mcp"],
                "projects": ["/code/acme", "/code/acme-api"]
            },
            { "name": "Personal", "projects": ["/code/blog"] }
        ]));
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(setups.len(), 2);
        let work = &setups[0];
        assert_eq!(
            work.launch.executable.as_deref(),
            Some(Path::new("/opt/pi/bin/pi"))
        );
        assert_eq!(
            work.launch.agent_dir.as_deref(),
            Some(Path::new("/home/me/.pi/work"))
        );
        assert_eq!(
            work.launch.env,
            [
                ("HTTPS_PROXY".to_string(), "http://proxy:3128".to_string()),
                ("PI_OFFLINE".to_string(), "1".to_string())
            ]
        );
        assert_eq!(work.launch.args, ["--no-mcp"]);
        assert_eq!(
            of_project(&setups, Path::new("/code/acme-api"))
                .unwrap()
                .name,
            "Work"
        );
        assert_eq!(
            of_project(&setups, Path::new("/code/blog")).unwrap().name,
            "Personal"
        );
        assert!(of_project(&setups, Path::new("/code/other")).is_none());
        // A setup with nothing but a name is the default pi under that name.
        assert_eq!(setups[1].launch, Launch::default());
    }

    #[test]
    fn broken_entries_are_reported_and_the_rest_still_load() {
        let (setups, problems) = parse(&json!([
            { "agent_dir": "/a" },
            "Work",
            { "name": "Work", "projects": ["/code/acme"] },
            { "name": "work" },
            { "name": "Other", "projects": ["/code/acme", "/code/blog"] }
        ]));
        let names: Vec<&str> = setups.iter().map(|setup| setup.name.as_ref()).collect();
        assert_eq!(names, ["Work", "Other"]);
        // Two without a name, one duplicate, one project listed twice.
        assert_eq!(problems.len(), 4, "{problems:?}");
        // The first setup keeps the project.
        assert_eq!(
            of_project(&setups, Path::new("/code/acme")).unwrap().name,
            "Work"
        );
        assert_eq!(
            of_project(&setups, Path::new("/code/blog")).unwrap().name,
            "Other"
        );

        let (setups, problems) = parse(&json!({ "name": "Work" }));
        assert!(setups.is_empty());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn assigning_moves_a_project_between_setups() {
        let (setups, _) = parse(&json!([
            { "name": "Work", "projects": ["/code/acme"] },
            { "name": "Personal", "projects": [] }
        ]));
        let moved = assign(&setups, Path::new("/code/acme"), &Some("Personal".into()));
        assert!(moved[0].projects.is_empty());
        assert_eq!(moved[1].projects, [PathBuf::from("/code/acme")]);
        // Back to the default one: no setup lists it.
        let cleared = assign(&moved, Path::new("/code/acme"), &None);
        assert!(cleared.iter().all(|setup| setup.projects.is_empty()));
        // What is written reads back the same.
        assert_eq!(parse(&to_json(&moved)).0, moved);
    }

    #[test]
    fn cli_flag_helpers_preserve_unrelated_arguments() {
        let mut args = vec![
            "--verbose".to_string(),
            "--tools=read,bash".to_string(),
            "--provider".to_string(),
            "anthropic".to_string(),
        ];
        assert!(!has_flag(&args, "--no-mcp"));
        set_flag(&mut args, "--no-mcp", true);
        assert!(has_flag(&args, "--no-mcp"));
        set_flag(&mut args, "--no-mcp", false);
        assert!(!has_flag(&args, "--no-mcp"));

        assert_eq!(flag_value(&args, "--tools").as_deref(), Some("read,bash"));
        set_flag_value(&mut args, "--tools", Some("read,edit"));
        assert_eq!(flag_value(&args, "--tools").as_deref(), Some("read,edit"));
        assert!(args.contains(&"--verbose".to_string()));
        assert!(args.windows(2).any(|w| w == ["--provider", "anthropic"]));

        set_flag_value(&mut args, "--tools", None);
        assert_eq!(flag_value(&args, "--tools"), None);
        assert_eq!(args, vec!["--verbose", "--provider", "anthropic"]);
    }
}
