//! [INPUT]: 内置动作、Pi 的 get_commands 响应及同版本命令说明。
//! [OUTPUT]: 合并壳内命令、六个操作面板和终端入口，解析输入并展开技能。
//! [POS]: 真实的动态命令优先于终端占位。终端专用命令不会变成模型消息。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md
//!
//! pi's own commands (extension commands, prompt templates, skills) come from
//! RPC `get_commands` and run by sending the text as a prompt. pi's built-in
//! terminal commands do not exist in RPC mode, so the app implements the
//! useful ones itself on top of RPC commands.
//!
//! pi loads a skill only when a message starts with `/skill:name`. Here a
//! skill can be named anywhere in the message, and several at once: the app
//! then does what pi does for the one at the start, and puts each skill's
//! instructions before the message.

use std::path::{Path, PathBuf};

use gpui::SharedString;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Source {
    /// Implemented by the app.
    App,
    Terminal,
    Extension,
    Prompt,
    Skill,
}

impl Source {
    pub(super) fn label(self) -> String {
        match self {
            Source::App => t!("slash-source-app"),
            Source::Terminal => t!("slash-source-terminal"),
            Source::Extension => t!("slash-source-extension"),
            Source::Prompt => t!("slash-source-prompt"),
            Source::Skill => t!("slash-source-skill"),
        }
    }
}

/// What a command takes after its name, as the menu hints it.
#[derive(Clone, Debug)]
pub(super) struct Arguments {
    pub hint: SharedString,
    /// The command also runs without them.
    pub optional: bool,
}

#[derive(Clone, Debug)]
pub(super) struct SlashCommand {
    /// Without the leading slash.
    pub name: SharedString,
    pub description: SharedString,
    pub source: Source,
    /// Shown as a hint after the name, e.g. `[instructions]`.
    pub arguments: Option<Arguments>,
    /// Keyboard shortcut for the same action, if any.
    pub keys: Option<&'static str>,
    /// The file behind one of pi's commands; for a skill, its `SKILL.md`.
    pub path: Option<PathBuf>,
    name_lower: String,
    desc_lower: String,
}

impl SlashCommand {
    pub(super) fn new(
        name: impl Into<SharedString>,
        description: impl Into<SharedString>,
        source: Source,
        arguments: Option<Arguments>,
        keys: Option<&'static str>,
        path: Option<PathBuf>,
    ) -> Self {
        let name = name.into();
        let description = description.into();
        let name_lower = name.to_lowercase();
        let desc_lower = description.to_lowercase();
        Self {
            name,
            description,
            source,
            arguments,
            keys,
            path,
            name_lower,
            desc_lower,
        }
    }

    pub(super) fn set_description(&mut self, description: impl Into<SharedString>) {
        let description = description.into();
        self.desc_lower = description.to_lowercase();
        self.description = description;
    }
}

/// The app's commands. Names follow pi's terminal UI.
pub(super) fn builtin() -> Vec<SlashCommand> {
    let command = |name: &'static str,
                   description: String,
                   arguments: Option<Arguments>,
                   keys: Option<&'static str>| {
        SlashCommand::new(name, description, Source::App, arguments, keys, None)
    };
    let optional = |hint: String| {
        Some(Arguments {
            hint: hint.into(),
            optional: true,
        })
    };
    let required = |hint: String| {
        Some(Arguments {
            hint: hint.into(),
            optional: false,
        })
    };
    vec![
        command(
            "compact",
            t!("slash-compact"),
            optional(t!("slash-arguments-instructions")),
            None,
        ),
        command("tree", t!("slash-tree"), None, Some("⌘⇧T")),
        command("fork", t!("slash-fork"), None, None),
        command("clone", t!("slash-clone"), None, None),
        command(
            "model",
            t!("slash-model"),
            optional("[provider/model]".into()),
            Some("⌘⇧M"),
        ),
        command(
            "thinking",
            t!("slash-thinking"),
            optional(t!("slash-level")),
            None,
        ),
        command("settings", t!("settings-sec-pi-engine"), None, Some("⌘,")),
        command("mcp", t!("slash-mcp"), None, None),
        command("llama", t!("slash-llama"), None, None),
        command("scoped-models", t!("cmd-scope"), None, None),
        command(
            "import",
            t!("cmd-import"),
            optional(t!("cmd-import-path")),
            None,
        ),
        command("share", t!("cmd-share"), None, None),
        command("bug", t!("cmd-bug"), optional(t!("cmd-bug-hint")), None),
        command("trust", t!("cmd-trust"), None, None),
        command("hotkeys", t!("cmd-keys"), None, None),
        command("resume", t!("slash-resume"), None, Some("⌘⇧F")),
        command("reload", t!("slash-reload"), None, Some("⌘⇧R")),
        command("changelog", t!("piup-changelog"), None, None),
        command("terminal", t!("piup-terminal"), None, None),
        command("clear-queue", t!("slash-clear-queue"), None, None),
        command("next-model", t!("slash-next-model"), None, None),
        command("next-thinking", t!("slash-next-thinking"), None, None),
        command(
            "bash",
            t!("slash-bash"),
            required(t!("slash-command")),
            None,
        ),
        command("quit", t!("slash-quit"), None, Some("⌘W")),
        command(
            "login",
            t!("slash-login"),
            optional(t!("slash-arguments-provider")),
            None,
        ),
        command("logout", t!("slash-logout"), None, None),
        command("new", t!("slash-new"), None, Some("⌘N")),
        command(
            "name",
            t!("slash-name"),
            optional(t!("slash-arguments-name")),
            None,
        ),
        command("session", t!("slash-session"), None, None),
        command("copy", t!("slash-copy"), None, None),
        command("export", t!("slash-export"), None, None),
    ]
}

/// 会话有效资源优先。剩余的原生命令只能跳转终端，永远不以 prompt 提交。
pub(super) fn catalog(
    data: &Value,
    caps: &crate::pi::capabilities::Capabilities,
) -> (Vec<SlashCommand>, Option<usize>) {
    let mut commands = builtin();
    let mut names = commands
        .iter()
        .map(|c| c.name.clone())
        .collect::<std::collections::HashSet<_>>();
    let before = commands.len();
    commands.extend(
        from_pi(data)
            .into_iter()
            .filter(|entry| names.insert(entry.name.clone())),
    );
    let count = data["commands"]
        .is_array()
        .then_some(commands.len() - before);
    for name in crate::pi::capabilities::TERMINAL
        .split_whitespace()
        .chain(caps.terminal.iter().map(String::as_str))
    {
        if !names.insert(name.to_owned().into()) {
            continue;
        }
        commands.push(SlashCommand::new(
            name.to_owned(),
            t!("slash-terminal-guide"),
            Source::Terminal,
            None,
            None,
            None,
        ));
    }
    (commands, count)
}

pub(super) fn terminal_only(commands: &[SlashCommand], name: &str) -> bool {
    commands
        .iter()
        .any(|cmd| cmd.name.as_ref() == name && cmd.source == Source::Terminal)
}

/// 失效的扩展命令可能带有只应留在本机的参数。保留原文，路径仍可当作消息。
pub(super) fn unavailable(commands: &[SlashCommand], name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 256
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_:".contains(&c))
        && !commands.iter().any(|command| command.name.as_ref() == name)
}

/// Pi 扩展、模板和技能。
pub(super) fn from_pi(data: &Value) -> Vec<SlashCommand> {
    data["commands"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|command| {
            let name = command["name"].as_str()?;
            if name == crate::pi::NAVIGATE_COMMAND
                || name.trim().is_empty()
                || name.len() > 256
                || name.chars().any(|ch| ch.is_control() || ch.is_whitespace())
            {
                return None;
            }
            // Pi 1.10 内置的 mcp / llama 已全部由壳内面板接管；仅保留真正外部扩展作为扩展命令。
            let _ = &command["sourceInfo"];
            let source = match command["source"].as_str() {
                Some("prompt") => Source::Prompt,
                Some("skill") => Source::Skill,
                _ => Source::Extension,
            };
            Some(SlashCommand::new(
                name.to_string(),
                command["description"]
                    .as_str()
                    .map(|text| crate::sessions::one_line(text, 120))
                    .unwrap_or_default(),
                source,
                None,
                None,
                command["sourceInfo"]["path"].as_str().map(PathBuf::from),
            ))
        })
        .collect()
}

/// The command name being typed at the cursor: a word that starts with `/`
/// and ends at the cursor. Returns where the word starts and the name so far.
pub(super) fn typed_token(text: &str, cursor: usize) -> Option<(usize, &str)> {
    let before = text.get(..cursor)?;
    let after = text.get(cursor..)?;
    if after
        .chars()
        .next()
        .is_some_and(|next| !next.is_whitespace())
    {
        return None;
    }
    let start = before
        .char_indices()
        .rev()
        .find(|(_, character)| character.is_whitespace())
        .map_or(0, |(index, character)| index + character.len_utf8());
    let query = before[start..].strip_prefix('/')?;
    Some((start, query))
}

/// Commands for a name typed at `start`. A message can only start with a
/// command, so later in the text only skills are offered, and only those
/// whose name starts with what was typed: paths start with a slash too, and
/// a looser match would open the menu over them.
pub(super) fn matching_at(commands: &[SlashCommand], start: usize, query: &str) -> Vec<usize> {
    if start == 0 {
        return matching(commands, query);
    }
    let query = query.to_lowercase();
    commands
        .iter()
        .enumerate()
        .filter(|(_, command)| {
            let name = command.name_lower.as_str();
            command.source == Source::Skill
                && (name.starts_with(&query)
                    || name
                        .strip_prefix("skill:")
                        .is_some_and(|short| short.starts_with(&query)))
        })
        .map(|(index, _)| index)
        .collect()
}

/// Indices of commands matching `query`: name prefixes first, then names
/// containing it, then descriptions containing it. Skills also match without
/// their `skill:` prefix.
pub(super) fn matching(commands: &[SlashCommand], query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    let mut ranked: Vec<(u8, usize)> = commands
        .iter()
        .enumerate()
        .filter_map(|(index, command)| {
            let name = command.name_lower.as_str();
            let short = name.strip_prefix("skill:").unwrap_or(name);
            let rank = if name.starts_with(&query) || short.starts_with(&query) {
                0
            } else if name.contains(&query) {
                1
            } else if command.desc_lower.contains(&query) {
                2
            } else {
                return None;
            };
            Some((rank, index))
        })
        .collect();
    ranked.sort_by_key(|(rank, index)| (*rank, *index));
    ranked.into_iter().map(|(_, index)| index).collect()
}

/// Skills named in `message` as `/skill:name`, in order and each once.
fn mentioned_skills<'a>(message: &str, commands: &'a [SlashCommand]) -> Vec<&'a SlashCommand> {
    let mut mentioned: Vec<&SlashCommand> = Vec::new();
    for word in message.split_whitespace() {
        let Some(rest) = word.strip_prefix("/skill:") else {
            continue;
        };
        // A name is letters, digits and hyphens; a comma or a bracket after
        // it belongs to the sentence.
        let name: String = rest
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || "-_".contains(*character))
            .collect();
        let skill = commands.iter().find(|command| {
            command.source == Source::Skill
                && command.name.strip_prefix("skill:") == Some(name.as_str())
        });
        if let Some(skill) = skill
            && !mentioned.iter().any(|known| known.name == skill.name)
        {
            mentioned.push(skill);
        }
    }
    mentioned
}

/// A skill's instructions the way pi puts them into a message.
fn skill_block(skill: &SlashCommand) -> Option<String> {
    let path = skill.path.as_deref()?;
    let name = skill.name.strip_prefix("skill:")?;
    let content = std::fs::read_to_string(path).ok()?;
    Some(format!(
        "<skill name=\"{name}\" location=\"{}\">\nReferences are relative to {}.\n\n{}\n</skill>",
        path.display(),
        path.parent().unwrap_or(Path::new("")).display(),
        strip_frontmatter(&content).trim(),
    ))
}

/// The file without its `---` header, as pi reads a skill.
fn strip_frontmatter(content: &str) -> String {
    let content = content.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    if !content.starts_with("---") {
        return content;
    }
    match content.get(3..).and_then(|rest| rest.find("\n---")) {
        Some(end) => content[end + 3 + 4..].trim().to_string(),
        None => content,
    }
}

/// What to send to pi for `message` and what pi will then keep as the
/// message, in that order.
///
/// A single skill at the very start is pi's own case: the text goes as it
/// is, and pi replaces the command with the skill's instructions. Skills
/// named anywhere else get the same treatment here: their instructions go
/// before the message, which keeps its `/skill:name` words so the model sees
/// where each one applies.
pub(super) fn with_skills(message: &str, commands: &[SlashCommand]) -> (String, String) {
    let mentioned = mentioned_skills(message, commands);
    if mentioned.is_empty() {
        return (message.to_string(), message.to_string());
    }
    let blocks: Vec<String> = mentioned
        .iter()
        .filter_map(|skill| skill_block(skill))
        .collect();
    if blocks.is_empty() {
        return (message.to_string(), message.to_string());
    }
    let skills_named = message
        .split_whitespace()
        .filter(|word| word.starts_with("/skill:"))
        .count();
    // pi takes the name up to the first space and the rest as the request.
    let leading = message
        .split_once(' ')
        .map_or((message, ""), |(command, request)| {
            (command, request.trim())
        });
    let is_pi_case = skills_named == 1
        && mentioned.len() == 1
        && leading.0.strip_prefix('/') == Some(mentioned[0].name.as_ref());
    if is_pi_case {
        let kept = if leading.1.is_empty() {
            blocks[0].clone()
        } else {
            format!("{}\n\n{}", blocks[0], leading.1)
        };
        return (message.to_string(), kept);
    }
    let expanded = format!("{}\n\n{message}", blocks.join("\n\n"));
    (expanded.clone(), expanded)
}

/// Splits `/name rest` into the name and trimmed arguments.
pub(super) fn parse(text: &str) -> Option<(&str, &str)> {
    let rest = text.trim().strip_prefix('/')?;
    let (name, arguments) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    (!name.is_empty()).then(|| (name, arguments.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str, path: Option<PathBuf>) -> SlashCommand {
        SlashCommand::new(format!("skill:{name}"), "", Source::Skill, None, None, path)
    }

    #[test]
    fn unloaded_commands_do_not_turn_into_prompts() {
        let cmds = builtin();
        assert!(unavailable(&cmds, "my-old-extension"));
        assert!(unavailable(&cmds, "skill:missing"));
        assert!(unavailable(&cmds, crate::pi::NAVIGATE_COMMAND));
        assert!(!unavailable(&cmds, "model"));
        assert!(!unavailable(&cmds, "usr/bin/pi"));
        assert!(!unavailable(&cmds, "说明.txt"));
        assert!(!unavailable(&cmds, "/server/share"));
    }

    #[test]
    fn builtin_terminal_extensions_are_not_full_rpc_controls() {
        let data = serde_json::json!({"commands":[
            {"name":"llama","source":"extension","sourceInfo":{"source":"builtin","path":"builtin:llama.cpp"}},
            {"name":"mcp","source":"extension","sourceInfo":{"source":"builtin","path":"builtin:mcp"}},
            {"name":"other","source":"extension","sourceInfo":{"source":"builtin","path":"builtin:other"}}
        ]});
        let (commands, count) = catalog(&data, &Default::default());
        assert_eq!(count, Some(1));
        assert!(!terminal_only(&commands, "llama"));
        assert!(!terminal_only(&commands, "mcp"));
        assert!(!terminal_only(&commands, "other"));
    }

    #[test]
    fn present_and_future_terminal_commands_never_shadow_live_resources() {
        let mut caps = crate::pi::capabilities::Capabilities::default();
        caps.terminal.insert("new-cli".into());
        let data = serde_json::json!({"commands":[{"name":"custom-ext","source":"extension"},{"name":"custom-ext"},{"name":"skill:notes","source":"skill"},{"name":"model"},{"name":"pi-gpui-navigate"},{"name":"bad arg"}]});
        let (list, count) = catalog(&data, &caps);
        assert_eq!(count, Some(2));
        assert!(!terminal_only(&list, "custom-ext"));
        assert!(!terminal_only(&list, "mcp"));
        assert!(!terminal_only(&list, "llama"));
        assert!(terminal_only(&list, "new-cli"));
        for name in crate::pi::capabilities::TERMINAL.split_whitespace() {
            assert_eq!(
                list.iter().filter(|c| c.name.as_ref() == name).count(),
                1,
                "{name}"
            );
            assert!(!terminal_only(&list, name), "{name} should be native");
        }
        for key in [
            "share",
            "bug",
            "trust",
            "import",
            "scoped-models",
            "hotkeys",
        ] {
            assert!(!terminal_only(&list, key));
            assert!(
                list.iter()
                    .any(|entry| entry.name.as_ref() == key && entry.source == Source::App)
            );
        }
        assert_eq!(catalog(&Value::Null, &caps).1, None);
    }

    #[test]
    fn the_word_at_the_cursor_is_the_command_being_typed() {
        assert_eq!(typed_token("/com", 4), Some((0, "com")));
        assert_eq!(typed_token("/", 1), Some((0, "")));
        // Past the name, or inside a word, nothing is being typed.
        assert_eq!(typed_token("/compact now", 12), None);
        assert_eq!(typed_token("/compact", 4), None);
        assert_eq!(typed_token("hello", 5), None);
        // Anywhere in the message, also after non-ASCII text and a newline.
        assert_eq!(typed_token("fix it /hum", 11), Some((7, "hum")));
        assert_eq!(typed_token("почини\n/hum потом", 17), Some((13, "hum")));
        assert_eq!(typed_token("a/b", 3), None);
    }

    #[test]
    fn later_in_the_text_only_skills_match_and_only_by_the_start_of_the_name() {
        let mut commands = builtin();
        commands.push(skill("commit", None));
        commands.push(skill("fetch-docs", None));
        let names = |start, query| -> Vec<String> {
            matching_at(&commands, start, query)
                .into_iter()
                .map(|index| commands[index].name.to_string())
                .collect()
        };
        assert_eq!(names(5, "co"), ["skill:commit"]);
        assert_eq!(names(5, "skill:fe"), ["skill:fetch-docs"]);
        assert_eq!(names(5, ""), ["skill:commit", "skill:fetch-docs"]);
        // "/etc" is a path, not the skill with "etc" in its name.
        assert!(names(5, "etc").is_empty());
        assert!(names(5, "tmp/file").is_empty());
        // At the start everything matches as before.
        assert_eq!(names(0, "co")[..3], ["compact", "copy", "skill:commit"]);
    }

    #[test]
    fn skills_named_in_a_message_go_before_it() {
        let directory = std::env::temp_dir().join(format!("pi-gpui-skills-{}", std::process::id()));
        let file = |name: &str, content: &str| {
            let path = directory.join(name).join("SKILL.md");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, content).unwrap();
            path
        };
        let commit = file(
            "commit",
            "---\nname: commit\ndescription: x\n---\n\nWrite a commit.\n",
        );
        let plain = file("plain", "No header here.");
        let commands = vec![
            skill("commit", Some(commit.clone())),
            skill("plain", Some(plain.clone())),
        ];
        let block = |name: &str, path: &Path, body: &str| {
            format!(
                "<skill name=\"{name}\" location=\"{}\">\nReferences are relative to {}.\n\n{body}\n</skill>",
                path.display(),
                path.parent().unwrap().display()
            )
        };

        // pi's own case goes as typed; pi will keep the instructions and the request.
        let (sent, kept) = with_skills("/skill:commit the fix", &commands);
        assert_eq!(sent, "/skill:commit the fix");
        assert_eq!(
            kept,
            format!("{}\n\nthe fix", block("commit", &commit, "Write a commit."))
        );

        // Named later, and two of them: both go before the untouched message.
        let message = "fix it, then /skill:commit, like /skill:plain says. /skill:commit";
        let (sent, kept) = with_skills(message, &commands);
        assert_eq!(sent, kept);
        assert_eq!(
            sent,
            format!(
                "{}\n\n{}\n\n{message}",
                block("commit", &commit, "Write a commit."),
                block("plain", &plain, "No header here.")
            )
        );

        // Unknown names and plain text stay as they are.
        let (sent, _) = with_skills("see /skill:nope and /tmp/x", &commands);
        assert_eq!(sent, "see /skill:nope and /tmp/x");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn prefixes_rank_first_and_skills_match_short_names() {
        let mut commands = builtin();
        commands.push(SlashCommand::new(
            "skill:commit",
            "Create a git commit",
            Source::Skill,
            None,
            None,
            None,
        ));
        let names = |query| -> Vec<String> {
            matching(&commands, query)
                .into_iter()
                .map(|index| commands[index].name.to_string())
                .collect()
        };
        assert_eq!(names("co")[..3], ["compact", "copy", "skill:commit"]);
        assert!(names("git").contains(&"skill:commit".to_string()));
    }

    #[test]
    fn parse_splits_name_and_arguments() {
        assert_eq!(
            parse("/compact  keep the API notes "),
            Some(("compact", "keep the API notes"))
        );
        assert_eq!(parse("/tree"), Some(("tree", "")));
        assert_eq!(parse("/"), None);
        assert_eq!(parse("plain"), None);
    }
}
