//! [INPUT]: 已确认的 Pi 进程路径、配置环境、当前项目和会话文件。
//! [OUTPUT]: 校验会话交接参数。为原生会话和资源选择器构造独立终端。
//! [POS]: 只接收结构化启动参数。聊天内容和动态命令名绝不进入命令行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::path::Path;
use std::process::Command;

use super::Installation;

pub fn supported(installation: &Installation) -> bool {
    supports_handoff(&installation.launch.args)
}

pub(crate) fn supports_handoff(args: &[String]) -> bool {
    // 不能将启动配置中的会话选择器或批处理模式带入第二个写入者。
    !args.iter().any(|arg| {
        let flag = arg.split('=').next().unwrap_or("");
        matches!(
            flag,
            "--mode"
                | "--print"
                | "-p"
                | "--continue"
                | "-c"
                | "--resume"
                | "-r"
                | "--export"
                | "--session"
                | "--session-id"
                | "--fork"
                | "--no-session"
                | "--list-models"
                | "--help"
                | "-h"
                | "--version"
                | "-v"
                | "--"
        )
    })
}

fn console(installation: &Installation) -> std::io::Result<Command> {
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x10;
        let mut cmd = Command::new(&installation.executable);
        cmd.creation_flags(CREATE_NEW_CONSOLE);
        cmd
    };
    #[cfg(not(windows))]
    let mut command = {
        // 只有在终端进程与其子命令同时结束时，才能把文件交还给 RPC。
        let mut cmd =
            Command::new(super::find_on_path("xterm").ok_or(std::io::ErrorKind::NotFound)?);
        cmd.arg("-e").arg(&installation.executable);
        cmd
    };
    command.envs(installation.environment());
    Ok(command)
}

pub fn resources(
    installation: &Installation,
    agent: &Path,
    project: Option<&Path>,
) -> std::io::Result<Command> {
    let mut command = console(installation)?;
    if let Some(project) = project {
        command.current_dir(project);
    }
    command.env("PI_CODING_AGENT_DIR", agent).arg("config");
    Ok(command)
}

pub fn interactive(
    installation: &Installation,
    workspace: &Path,
    session: &Path,
) -> std::io::Result<Command> {
    if !supported(installation) || !session.is_absolute() || !workspace.is_absolute() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let mut command = console(installation)?;
    command.current_dir(workspace);
    command
        .args(&installation.launch.args)
        .arg("--session")
        .arg(session);
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pi::{Launch, TESTED_PI};

    fn setup() -> Installation {
        Installation {
            executable: "pi.cmd".into(),
            version: TESTED_PI,
            launch: Launch::default(),
            capabilities: Default::default(),
            stamp: Default::default(),
        }
    }

    #[test]
    fn terminal_rejects_other_session_selectors_and_batch_mode() {
        let mut pi = setup();
        for flag in [
            "--session=other",
            "--no-session",
            "-p",
            "--mode",
            "--resume",
            "--",
        ] {
            pi.launch.args = vec![flag.into()];
            assert!(!supported(&pi));
        }
        pi.launch.args = vec![
            "--model".into(),
            "provider/one".into(),
            "--no-approve".into(),
        ];
        assert!(supported(&pi));
    }

    #[cfg(windows)]
    #[test]
    fn resources_only_passes_config_and_uses_the_selected_scope() {
        let mut pi = setup();
        pi.launch.agent_dir = Some(r"D:\old".into());
        pi.launch.args = vec!["--session".into(), "old-session".into()];
        let selected = Path::new(r"D:\项目 & 配置");
        let cwd = Path::new(r"D:\工作");
        let cmd = resources(&pi, selected, Some(cwd)).unwrap();
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["config"]);
        assert_eq!(cmd.get_current_dir(), Some(cwd));
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == "PI_CODING_AGENT_DIR" && v == Some(selected.as_os_str()))
        );
    }

    #[cfg(windows)]
    #[test]
    fn original_agent_and_session_remain_individual_arguments() {
        let mut pi = setup();
        pi.launch.agent_dir = Some(r"D:\工作\agent".into());
        let workspace = Path::new(r"D:\R&D");
        let file = Path::new(r"D:\R&D\会话 1.jsonl");
        let cmd = interactive(&pi, workspace, file).unwrap();
        assert_eq!(cmd.get_current_dir(), Some(workspace));
        assert_eq!(
            cmd.get_args().collect::<Vec<_>>(),
            ["--session", file.to_str().unwrap()]
        );
        assert!(cmd.get_envs().any(|(k, v)| k == "PI_CODING_AGENT_DIR"
            && v == Some(pi.launch.agent_dir.as_ref().unwrap().as_os_str())));
    }
}
