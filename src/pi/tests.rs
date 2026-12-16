//! [INPUT]: Pi 版本判定、Node 路径选择和启动环境。
//! [OUTPUT]: 验证兼容边界、目录参数、PATH 优先级和显式提示词优先级。
//! [POS]: 仅使用构造的环境数据，避免探测本机账号。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

#[test]
fn default_launch_leaves_the_terminal_profile_in_control() {
    let launch = Launch::default();
    assert!(
        !launch
            .environment(Path::new("pi"))
            .iter()
            .any(|(key, _)| key == "PI_CODING_AGENT_DIR")
    );
    let expected = std::env::var_os("PI_CODING_AGENT_DIR")
        .filter(|dir| !dir.is_empty())
        .map(|dir| crate::setups::expand(&dir.to_string_lossy()))
        .or_else(|| crate::sessions::home_directory().map(|p| p.join(".pi/agent")));
    assert_eq!(launch.agent_directory(), expected);
    let scope = crate::pi_config::PiScope::for_project(None, &launch, None);
    assert_eq!(scope.agent_dir(), expected);
    assert!(!scope.has_distinct_scopes());
}

#[test]
fn agent_directory_matches_process_precedence_and_honors_end_of_options() {
    let launch = Launch {
        agent_dir: Some("own".into()),
        args: ["--agent-dir", "profile", "--", "--agent-dir", "ignored"]
            .map(str::to_owned)
            .into(),
        env: vec![("PI_CODING_AGENT_DIR".into(), "env".into())],
        ..Default::default()
    };
    assert_eq!(
        launch.agent_directory().as_deref(),
        Some(Path::new("profile"))
    );
    let variables = launch.environment(Path::new("pi"));
    let dirs = variables
        .iter()
        .filter(|(k, _)| k == "PI_CODING_AGENT_DIR")
        .collect::<Vec<_>>();
    assert_eq!(dirs.len(), 1);
    assert_eq!(dirs[0].1, "profile");
}

#[test]
fn assistant_voice_is_one_argument_and_respects_explicit_prompts() {
    use crate::settings::VoiceMode;

    let flags = |mode, custom_prompt: &str, args: &[&str]| {
        let args: Vec<_> = args.iter().map(|s| s.to_string()).collect();
        let mut cmd = Command::new("pi");
        apply_voice(&mut cmd, mode, custom_prompt, &args);
        cmd.get_args().map(OsString::from).collect::<Vec<_>>()
    };
    assert_eq!(
        flags(VoiceMode::Personal, "", &["--no-skills"]),
        ["--append-system-prompt", ASSISTANT_VOICE]
    );
    assert!(flags(VoiceMode::Pi, "ignored", &[]).is_empty());
    assert_eq!(
        flags(VoiceMode::Custom, "  Reply in concise bullets.  ", &[]),
        ["--append-system-prompt", "Reply in concise bullets."]
    );
    assert!(flags(VoiceMode::Custom, "   ", &[]).is_empty());
    assert!(flags(VoiceMode::Personal, "", &["--system-prompt", "custom"]).is_empty());
    assert!(
        flags(
            VoiceMode::Custom,
            "mine",
            &["--append-system-prompt", "setup"]
        )
        .is_empty()
    );
    assert!(flags(VoiceMode::Personal, "", &["--system-prompt=custom"]).is_empty());
}

#[test]
fn supports_the_minimum_and_newer_minors_of_the_same_major() {
    let version = |text| Version::find_in(text).expect("version");
    assert!(!supports(version("1.3.9")));
    assert!(supports(version("1.4.0")));
    assert!(supports(version("1.4.7")));
    assert!(supports(version("1.9.0")));
    assert!(!supports(version("2.0.0")));
    assert!(!is_untested(version("1.4.7")));
    assert!(!is_untested(version("1.10.0")));
    assert!(is_untested(version("1.11.0")));
}

#[test]
fn version_is_found_inside_noise() {
    assert_eq!(
        Version::find_in("pi v1.4.0\n"),
        Some(Version {
            major: 1,
            minor: 4,
            patch: 0
        })
    );
    assert_eq!(Version::find_in("no version"), None);
}

fn node(directory: &str, before: Option<&str>) -> NodeDirectory {
    NodeDirectory {
        directory: PathBuf::from(directory),
        before: before.map(PathBuf::from),
    }
}

/// A PATH the way this system writes it, so the tests run everywhere.
fn joined(parts: &[&str]) -> OsString {
    std::env::join_paths(parts.iter().map(Path::new)).unwrap()
}

#[test]
fn node_directory_goes_before_the_node_it_must_beat() {
    // Finder's PATH has Homebrew's node; the shell picked mise's.
    let path = child_path(
        Path::new("/pi/bin/pi"),
        Some(&joined(&["/pyenv/shims", "/opt/homebrew/bin", "/usr/bin"])),
        Some(&node("/mise/node/bin", Some("/opt/homebrew/bin"))),
    );
    assert_eq!(
        path,
        joined(&[
            "/pi/bin",
            "/pyenv/shims",
            "/mise/node/bin",
            "/opt/homebrew/bin",
            "/usr/bin",
        ])
    );
}

#[test]
fn node_directory_behind_another_node_moves_before_it() {
    let path = child_path(
        Path::new("/pi/bin/pi"),
        Some(&joined(&[
            "/opt/homebrew/bin",
            "/usr/local/bin",
            "/usr/bin",
        ])),
        Some(&node("/usr/local/bin", Some("/opt/homebrew/bin"))),
    );
    assert_eq!(
        path,
        joined(&["/pi/bin", "/usr/local/bin", "/opt/homebrew/bin", "/usr/bin",])
    );
}

#[test]
fn node_directory_fills_a_gap_at_the_end() {
    let path = child_path(
        Path::new("/pi/bin/pi"),
        Some(&joined(&["/usr/bin", "/bin"])),
        Some(&node("/mise/node/bin", None)),
    );
    assert_eq!(
        path,
        joined(&["/pi/bin", "/usr/bin", "/bin", "/mise/node/bin"])
    );
}

#[test]
fn node_directory_that_already_wins_keeps_its_place() {
    let path = child_path(
        Path::new("/pi/bin/pi"),
        Some(&joined(&["/pyenv/shims", "/usr/bin"])),
        Some(&node("/usr/bin", None)),
    );
    assert_eq!(path, joined(&["/pi/bin", "/pyenv/shims", "/usr/bin"]));
}

#[test]
fn path_without_a_remembered_node_is_unchanged() {
    let path = child_path(Path::new("/pi/bin/pi"), Some(&joined(&["/usr/bin"])), None);
    assert_eq!(path, joined(&["/pi/bin", "/usr/bin"]));
}

#[test]
fn the_default_setup_sets_only_path_and_a_setup_adds_its_own() {
    let installation = |launch| Installation {
        executable: PathBuf::from("/opt/pi/bin/pi"),
        version: MIN_PI,
        launch,
        capabilities: Default::default(),
        stamp: Default::default(),
    };
    let variables = |installation: &Installation| -> Vec<OsString> {
        installation
            .command()
            .get_envs()
            .map(|(name, _)| name.to_os_string())
            .collect()
    };
    // As in 0.2.24: pi gets the app's environment with its PATH.
    let default = installation(Launch::default());
    assert_eq!(variables(&default), ["PATH"]);
    assert_eq!(default.environment().len(), 1);

    let setup = installation(Launch {
        agent_dir: Some(PathBuf::from("/home/me/.pi/work")),
        env: vec![("HTTPS_PROXY".into(), "http://proxy:3128".into())],
        args: vec!["--no-mcp".into()],
        ..Launch::default()
    });
    assert_eq!(
        setup.environment()[1..],
        [
            (
                "PI_CODING_AGENT_DIR".to_string(),
                "/home/me/.pi/work".into()
            ),
            ("HTTPS_PROXY".to_string(), "http://proxy:3128".into())
        ]
    );
    let mut names = variables(&setup);
    names.sort();
    assert_eq!(names, ["HTTPS_PROXY", "PATH", "PI_CODING_AGENT_DIR"]);
}
