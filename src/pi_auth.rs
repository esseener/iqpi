//! [INPUT]: 当前 Pi 的模型表、账户状态和交互终端。
//! [OUTPUT]: 只查询可用供应商，用户确认后交给 Pi 登录或退出。
//! [POS]: 向设置页提供状态和终端提示。凭据由 Pi 保存。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md
//!
//! Logging pi in to model providers with pi's own `pi auth` commands.
//!
//! `pi auth login` needs a terminal, so it runs in a pseudo-terminal: the app
//! shows what pi prints and sends what the user types. pi does the sign-in
//! itself (it opens the browser and saves the credential in its auth.json);
//! the app never sees a token, only an API key the user types for pi.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::File;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::channel::mpsc;
use serde_json::Value;

use crate::pi::{self, Installation};

/// Not a provider: asking pi to log in to it makes pi list the real ones.
const NO_PROVIDER: &str = "__pi-gpui__";

#[derive(Clone, Debug, PartialEq)]
pub enum AuthState {
    /// Ready, and how: `oauth` (an account), `api_key`, or what pi reports.
    Ready(String),
    NotReady,
    Invalid,
}

#[derive(Clone, Debug)]
pub struct ProviderStatus {
    pub id: String,
    pub state: AuthState,
    /// Optional diagnostic reason from `pi auth check --json`.
    pub reason: Option<String>,
    /// 只有可由 Pi 登录的供应商才提供手动退出入口。
    pub can_logout: bool,
}

const QUERY_TIMEOUT: Duration = Duration::from_secs(15);

/// 从模型表选出拥有可用模型的供应商。重复模型只需查询一次。
fn available_providers(table: &str) -> BTreeSet<&str> {
    let mut lines = table.lines();
    if !lines.any(|line| line.split_whitespace().take(2).eq(["provider", "model"])) {
        return BTreeSet::new();
    }
    lines
        .filter_map(|line| {
            let mut columns = line.split_whitespace();
            let id = columns.next()?;
            columns.next()?;
            valid_id(id).then_some(id)
        })
        .collect()
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && id.len() <= 256
        && !id.contains(|c: char| c.is_control() || c.is_whitespace())
}

fn provider_list(installation: &Installation) -> Result<Vec<String>, String> {
    // Pi 在非交互终端对不存在的供应商返回可登录的 ID。
    let output = pi::run_captured(
        installation.command().args(["auth", "login", NO_PROVIDER]),
        QUERY_TIMEOUT,
    )
    .map_err(|error| t!("login-could-not-run-pi", error = error))?;
    let ids = list_after(&String::from_utf8_lossy(&output.stderr), "Providers:");
    if ids.is_empty() {
        return Err(t!("login-no-provider-list"));
    }
    Ok(ids)
}

/// 用两次查询取得列表，只向有可用模型的供应商询问登录类型。
pub fn providers(installation: &Installation) -> Result<Vec<ProviderStatus>, String> {
    let (ids, models) = std::thread::scope(|scope| {
        let list = scope.spawn(|| provider_list(installation));
        let models = pi::run_with_timeout(
            installation
                .command()
                .env("NO_COLOR", "1")
                .env("PI_SKIP_VERSION_CHECK", "1")
                .arg("--list-models"),
            QUERY_TIMEOUT,
        );
        (
            list.join()
                .unwrap_or_else(|_| Err(t!("login-no-provider-list"))),
            models,
        )
    });
    let ids = ids?;
    // 模型目录暂不可用时仍允许用户选择供应商登录。
    match models {
        Ok(models) => Ok(statuses(ids, &models, |id| check(installation, id))),
        Err(_) => Ok(ids
            .into_iter()
            .map(|id| ProviderStatus {
                id,
                state: AuthState::Invalid,
                reason: None,
                can_logout: false,
            })
            .collect()),
    }
}

fn statuses(
    ids: Vec<String>,
    models: &str,
    check: impl Fn(&str) -> (AuthState, Option<String>),
) -> Vec<ProviderStatus> {
    let mut available = available_providers(models);
    let mut list = Vec::with_capacity(ids.len());
    for id in ids {
        let (state, reason) = if available.remove(id.as_str()) {
            check(&id)
        } else {
            (AuthState::NotReady, None)
        };
        let can_logout =
            matches!(&state, AuthState::Ready(kind) if kind == "oauth" || kind == "api_key");
        list.push(ProviderStatus {
            id,
            state,
            reason,
            can_logout,
        });
    }
    // 本地服务和自定义配置在模型表中可用，但不提供 Pi 登录。
    list.extend(available.into_iter().map(|id| ProviderStatus {
        id: id.to_owned(),
        state: AuthState::Ready(String::new()),
        reason: None,
        can_logout: false,
    }));
    list
}

fn check(installation: &Installation, provider: &str) -> (AuthState, Option<String>) {
    let Ok(output) = pi::run_captured(
        installation.command().args([
            "auth",
            "check",
            "--provider",
            provider,
            "--json",
            "--no-refresh",
        ]),
        QUERY_TIMEOUT,
    ) else {
        return (AuthState::Invalid, None);
    };
    let result: Value = serde_json::from_slice(&output.stdout).unwrap_or_default();
    let reason = result["reason"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    match result["status"].as_str() {
        Some("ready") => (
            AuthState::Ready(result["authType"].as_str().unwrap_or("").to_string()),
            None,
        ),
        Some("not_ready") => (AuthState::NotReady, reason),
        _ => (AuthState::Invalid, reason),
    }
}

/// `Providers: a, b, c` → `[a, b, c]`.
fn list_after(text: &str, prefix: &str) -> Vec<String> {
    text.lines()
        .find_map(|line| line.trim().strip_prefix(prefix))
        .map(|list| {
            list.split(',')
                .map(str::trim)
                .filter(|id| valid_id(id) && *id != "none")
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// `pi auth logout <provider>`. Blocking.
pub fn logout(installation: &Installation, provider: &str) -> Result<(), String> {
    if !valid_id(provider) {
        return Err(t!("login-logout-failed"));
    }
    let output = pi::run_captured(
        installation.command().args(["auth", "logout", provider]),
        QUERY_TIMEOUT,
    )
    .map_err(|error| t!("login-could-not-run-pi", error = error))?;
    if output.status.success() {
        if String::from_utf8_lossy(&output.stdout).contains("No stored credentials") {
            return Err(t!("login-no-stored-account"));
        }
        Ok(())
    } else {
        Err(last_line(&String::from_utf8_lossy(&output.stderr))
            .unwrap_or_else(|| t!("login-logout-failed")))
    }
}

fn last_line(text: &str) -> Option<String> {
    text.lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

pub enum LoginEvent {
    Output(Vec<u8>),
    Exited(Option<i32>),
}

/// A running `pi auth login`.
pub struct LoginProcess {
    input: File,
    child: Arc<Mutex<crate::pty::Child>>,
    /// The pseudo-terminal; on Windows its console must stay open while running.
    pty: Arc<Mutex<Option<crate::pty::KeepAlive>>>,
}

impl LoginProcess {
    /// Starts `pi auth login <provider>` (`--api-key` to save a key instead
    /// of signing in with an account) in a pseudo-terminal.
    pub fn start(
        installation: &Installation,
        provider: &str,
        api_key: bool,
    ) -> std::io::Result<(Self, mpsc::UnboundedReceiver<LoginEvent>)> {
        if !valid_id(provider) {
            return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
        }
        let mut args: Vec<OsString> = vec!["auth".into(), "login".into(), provider.into()];
        if api_key {
            args.push("--api-key".into());
        }
        // The setup's agent directory decides where the credentials go.
        let environment = installation.environment();
        let mut env: Vec<(&str, OsString)> = environment
            .iter()
            .map(|(name, value)| (name.as_str(), value.clone()))
            .collect();
        env.push(("TERM", OsString::from("xterm-256color")));
        env.push(("NO_COLOR", OsString::from("1")));
        let crate::pty::Pty {
            input,
            reader,
            child,
            keep_alive,
        } = crate::pty::spawn(&installation.executable, &args, &env)?;
        let child = Arc::new(Mutex::new(child));
        let (sender, receiver) = mpsc::unbounded();
        let waiter = child.clone();
        std::thread::spawn(move || {
            let mut reader = reader;
            let mut buffer = [0u8; 4096];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        if sender
                            .unbounded_send(LoginEvent::Output(buffer[..read].to_vec()))
                            .is_err()
                        {
                            break;
                        }
                    }
                }
            }
            let code = loop {
                match waiter.lock().unwrap_or_else(|e| e.into_inner()).try_wait() {
                    crate::pty::Status::Exited(code) => break code,
                    crate::pty::Status::Running => {}
                }
                std::thread::sleep(Duration::from_millis(50));
            };
            sender.unbounded_send(LoginEvent::Exited(code)).ok();
        });
        Ok((
            Self {
                input,
                child,
                pty: Arc::new(Mutex::new(Some(keep_alive))),
            },
            receiver,
        ))
    }

    /// Answers pi's question: the text and Enter.
    pub fn answer(&mut self, text: &str) -> std::io::Result<()> {
        let line: String = text
            .chars()
            .filter(|character| !character.is_control())
            .collect();
        self.input.write_all(line.as_bytes())?;
        self.input.write_all(b"\r")?;
        self.input.flush()
    }

    /// Ctrl+C, as in a terminal; 随后杀掉进程树并释放 ConPTY 句柄以解除读取阻塞。
    pub fn cancel(&mut self) {
        self.input.write_all(&[3]).ok();
        let child = self.child.clone();
        let pty = self.pty.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(600));
            let mut guard = child.lock().unwrap_or_else(|e| e.into_inner());
            if matches!(guard.try_wait(), crate::pty::Status::Running) {
                guard.kill();
            }
            drop(guard);
            pty.lock().unwrap_or_else(|e| e.into_inner()).take();
        });
    }
}

impl Drop for LoginProcess {
    fn drop(&mut self) {
        let mut guard = self.child.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(guard.try_wait(), crate::pty::Status::Running) {
            guard.kill();
        }
        drop(guard);
        self.pty.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
}

/// What pi printed, as lines: escape sequences removed, a carriage return
/// or "move to column 1" starts the line over, as in a terminal.
#[derive(Default)]
pub struct Transcript {
    pub lines: Vec<String>,
    /// The line pi is writing; a question while pi waits for an answer.
    pub current: String,
    /// The next character replaces `current` (after `\r`).
    restart: bool,
    /// Drop pi's echo of the answer until the line ends.
    swallow: bool,
    escape: Vec<u8>,
    pending: Vec<u8>,
}

impl Transcript {
    pub fn feed(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
        // Keep an incomplete UTF-8 sequence for the next chunk.
        let valid = match std::str::from_utf8(&self.pending) {
            Ok(text) => text.len(),
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            Err(_) => self.pending.len(),
        };
        let text = String::from_utf8_lossy(&self.pending[..valid]).into_owned();
        self.pending.drain(..valid);
        for character in text.chars() {
            self.push_char(character);
        }
    }

    fn push_char(&mut self, character: char) {
        if !self.escape.is_empty() {
            self.escape.extend(character.to_string().as_bytes());
            let sequence = &self.escape;
            let done = match sequence.get(1) {
                Some(b'[') => {
                    sequence.len() > 2 && (0x40..=0x7e).contains(sequence.last().unwrap())
                }
                // OSC: until BEL or ESC \.
                Some(b']') => sequence.ends_with(&[7]) || sequence.ends_with(b"\x1b\\"),
                Some(_) => true,
                None => false,
            };
            if done {
                let sequence = std::mem::take(&mut self.escape);
                if sequence.get(1) == Some(&b'[') {
                    let last = *sequence.last().unwrap();
                    let parameters =
                        String::from_utf8_lossy(&sequence[2..sequence.len() - 1]).to_string();
                    let first = parameters.split(';').next().unwrap_or("");
                    match last {
                        b'G' if first.is_empty() || first == "1" => self.restart = true,
                        b'K' | b'J' if self.restart || first == "2" => {
                            self.current.clear();
                            self.restart = false;
                        }
                        _ => {}
                    }
                }
            }
            return;
        }
        match character {
            '\u{1b}' => self.escape.push(0x1b),
            '\r' => self.restart = true,
            '\n' => {
                if !self.swallow {
                    self.lines.push(std::mem::take(&mut self.current));
                }
                self.current.clear();
                self.swallow = false;
                self.restart = false;
            }
            '\u{8}' | '\u{7f}' => {
                if !self.swallow {
                    self.current.pop();
                }
            }
            character if character.is_control() => {}
            character => {
                if self.swallow {
                    return;
                }
                if self.restart {
                    self.current.clear();
                    self.restart = false;
                }
                self.current.push(character);
            }
        }
    }

    /// The question pi waits on, if the line it is writing looks like one.
    pub fn question(&self) -> Option<&str> {
        let question = self.current.trim();
        (question.ends_with(':') || question.ends_with('?')).then_some(question)
    }

    /// The user answered: the question goes into the lines with what was
    /// sent (dots for a secret), and pi's echo of it is dropped.
    pub fn answered(&mut self, answer: &str, secret: bool) {
        let shown = if secret {
            "•".repeat(answer.chars().count().min(24))
        } else {
            answer.to_string()
        };
        let question = std::mem::take(&mut self.current);
        self.lines.push(format!("{} {shown}", question.trim_end()));
        self.swallow = true;
        self.restart = false;
    }
}

/// Whether a question asks for something to keep hidden.
pub fn is_secret_question(question: &str) -> bool {
    let question = question.to_lowercase();
    [
        "api key",
        "token",
        "password",
        "secret",
        "authorization code",
        "redirect url",
        "paste the code",
    ]
    .iter()
    .any(|word| question.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcript_follows_the_terminal() {
        let mut transcript = Transcript::default();
        transcript.feed(b"Open this URL to sign in:\r\n  https://example.com/auth\r\n");
        transcript.feed(b"\x1b[1G\x1b[0JPaste the code (http://127.0.0.1:1/cb): \x1b[166G");
        assert_eq!(
            transcript.lines,
            ["Open this URL to sign in:", "  https://example.com/auth"]
        );
        assert_eq!(
            transcript.question(),
            Some("Paste the code (http://127.0.0.1:1/cb):")
        );

        transcript.answered("abc", false);
        transcript.feed(b"abc\r\r\nExchanging...\r\n");
        assert_eq!(
            transcript.lines[2],
            "Paste the code (http://127.0.0.1:1/cb): abc"
        );
        assert_eq!(transcript.lines[3], "Exchanging...");
        assert_eq!(transcript.question(), None);
    }

    #[test]
    fn split_utf8_and_secrets() {
        let mut transcript = Transcript::default();
        let bytes = "Ключ API key: ".as_bytes();
        transcript.feed(&bytes[..3]);
        transcript.feed(&bytes[3..]);
        assert_eq!(transcript.question(), Some("Ключ API key:"));
        assert!(is_secret_question("Enter DeepSeek API key:"));
        assert!(is_secret_question(
            "Paste the authorization code / redirect URL here:"
        ));
        assert!(is_secret_question(
            "Paste the code (http://localhost/callback):"
        ));
        assert!(!is_secret_question("Choose a provider:"));
        transcript.answered("sk-123", true);
        assert_eq!(transcript.lines[0], "Ключ API key: ••••••");
    }

    #[test]
    fn provider_queries_only_check_active_login_providers_once() {
        let calls = std::cell::Cell::new(0);
        let list = statuses(
            vec!["a".into(), "b".into()],
            "provider  model  context\na  first  64K\na  second  4K\nlocal  one  8K",
            |id| {
                assert_eq!(id, "a");
                calls.set(calls.get() + 1);
                (AuthState::Ready("oauth".into()), None)
            },
        );
        assert_eq!(calls.get(), 1);
        assert!(list[0].can_logout);
        assert_eq!(list[1].state, AuthState::NotReady);
        assert_eq!(list[2].id, "local");
        assert!(!list[2].can_logout);
        assert_eq!(
            statuses(vec!["a".into()], "No models available", |_| unreachable!())[0].state,
            AuthState::NotReady
        );
        for invalid in ["--option", "a\nb", "a b", ""] {
            assert!(!valid_id(invalid));
        }
    }

    #[test]
    fn lists_after_a_prefix() {
        let text = "Unknown provider \"x\".\nProviders: anthropic, openai, xai\n";
        assert_eq!(
            list_after(text, "Providers:"),
            ["anthropic", "openai", "xai"]
        );
        assert!(list_after("Stored credentials: none", "Stored credentials:").is_empty());
    }
}
