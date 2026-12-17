//! [INPUT]: Pi 和插件进程的标准输入、输出及错误流。
//! [OUTPUT]: 提供带背压的 JSONL 通道、退出通知、独占交接停等，以及退出前并发优雅停机 `shutdown_all`。
//! [POS]: 隔离阻塞读写，关闭会话或退出应用时协同回收子进程并保护外部扩展收尾落盘。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! Child processes that speak line-delimited JSON over stdio: pi in RPC mode
//! and app plugins. Blocking I/O runs on dedicated threads; the UI receives
//! [`JsonlMessage`] values through a bounded channel.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc as std_mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use futures::SinkExt as _;
use futures::channel::mpsc;
use serde_json::Value;

/// Capacity of the stdout → UI queue. When the UI falls behind, the reader
/// thread blocks, the pipe fills, and the child slows down instead of the app
/// buffering without limit.
const EVENT_QUEUE_CAPACITY: usize = 1024;
const STDERR_TAIL_LINES: usize = 40;
const STDERR_LINE_BYTES: usize = 4096;
const REUSABLE_RECORD_BYTES: usize = 256 * 1024;
// 聊天页最多显示 300 个字符。多留一个完整字符用于判断截断。
const MALFORMED_PREVIEW_BYTES: usize = (300 + 1) * 4;
const SHUTDOWN_GRACE: Duration = Duration::from_secs(8);

/// What the reader threads deliver to the UI.
pub enum JsonlMessage {
    Record(Value),
    /// 非 JSON 行的有界预览。
    Malformed(String),
    Exited {
        status: Option<ExitStatus>,
        stderr_tail: String,
    },
}

/// A child process that speaks line-delimited JSON on stdin/stdout. Dropping
/// it closes stdin, which asks the child to shut down cleanly; a watchdog kills
/// it if it does not exit in time.
pub struct JsonlProcess {
    commands: Option<std_mpsc::Sender<String>>,
    child: Arc<Mutex<Child>>,
    shutdown_completed: bool,
}

impl JsonlProcess {
    /// Spawns `command` with piped stdio and starts the reader/writer threads.
    pub fn spawn(command: &mut Command) -> std::io::Result<(Self, mpsc::Receiver<JsonlMessage>)> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdin = child.stdin.take().ok_or_else(missing_pipe)?;
        let stdout = child.stdout.take().ok_or_else(missing_pipe)?;
        let stderr = child.stderr.take().ok_or_else(missing_pipe)?;
        let child = Arc::new(Mutex::new(child));
        let stderr_tail = Arc::new(Mutex::new(VecDeque::new()));

        let (commands, command_receiver) = std_mpsc::channel::<String>();
        thread::spawn(move || write_commands(stdin, command_receiver));

        thread::spawn({
            let stderr_tail = stderr_tail.clone();
            move || collect_stderr(stderr, stderr_tail)
        });

        let (sender, receiver) = mpsc::channel(EVENT_QUEUE_CAPACITY);
        thread::spawn({
            let child = child.clone();
            move || read_records(stdout, sender, child, stderr_tail)
        });

        Ok((
            Self {
                commands: Some(commands),
                child,
                shutdown_completed: false,
            },
            receiver,
        ))
    }

    /// 关闭写端触发子进程走正常退出收尾，不阻塞等待。
    pub fn begin_shutdown(&mut self) {
        self.commands.take();
    }

    /// 检查子进程是否已结束（锁出错视为已无可管理进程）。
    pub fn try_exited(&self) -> bool {
        self.child
            .lock()
            .map(|mut child| matches!(child.try_wait(), Ok(Some(_))))
            .unwrap_or(true)
    }

    /// 在优雅宽限超时后强杀残留子进程树。
    pub fn force_kill(&mut self) {
        if let Ok(mut child) = self.child.lock()
            && let Err(error) = crate::platform::kill_process_tree(&mut child)
        {
            eprintln!("iqpi: failed to stop a child process: {error}");
        }
        self.shutdown_completed = true;
    }

    /// 并发关停一批子进程：先同时关闭各自 stdin 让外部扩展同步收尾，超时再强杀残留进程。
    pub fn shutdown_all(mut processes: Vec<Self>, grace: Duration) {
        if processes.is_empty() {
            return;
        }
        for process in &mut processes {
            process.begin_shutdown();
        }
        let deadline = Instant::now() + grace;
        while Instant::now() < deadline && processes.iter().any(|p| !p.try_exited()) {
            thread::sleep(Duration::from_millis(40));
        }
        for process in &mut processes {
            if !process.try_exited() {
                process.force_kill();
            } else {
                process.shutdown_completed = true;
            }
        }
    }

    /// 交给原生终端前，须确认旧进程已停止，防止两个写入者共用会话。
    pub fn stop_and_wait(self) -> bool {
        let child = self.child.clone();
        drop(self);
        let deadline = Instant::now() + SHUTDOWN_GRACE + Duration::from_secs(3);
        while Instant::now() < deadline {
            match child.lock().map(|mut child| child.try_wait()) {
                Ok(Ok(Some(_))) => return true,
                Ok(Ok(None)) => thread::sleep(Duration::from_millis(40)),
                _ => return false,
            }
        }
        false
    }

    /// Queues one command. Writing happens on a dedicated thread, so a full
    /// pipe never blocks the UI.
    pub fn send(&self, command: Value) -> Result<(), String> {
        let mut line = command.to_string();
        // Valid inside JSON strings, but Node's readline splits lines on them.
        if line.contains(['\u{2028}', '\u{2029}']) {
            line = line
                .replace('\u{2028}', "\\u2028")
                .replace('\u{2029}', "\\u2029");
        }
        self.commands
            .as_ref()
            .ok_or_else(|| t!("pi-process-stopped"))?
            .send(line)
            .map_err(|_| t!("pi-process-no-input"))
    }
}

impl Drop for JsonlProcess {
    fn drop(&mut self) {
        self.commands.take();
        if self.shutdown_completed {
            return;
        }
        let child = self.child.clone();
        thread::spawn(move || {
            let deadline = Instant::now() + SHUTDOWN_GRACE;
            while Instant::now() < deadline {
                match child.lock().map(|mut child| child.try_wait()) {
                    Ok(Ok(Some(_))) | Err(_) => return,
                    _ => thread::sleep(Duration::from_millis(50)),
                }
            }
            if let Ok(mut child) = child.lock()
                && let Err(error) = crate::platform::kill_process_tree(&mut child)
            {
                eprintln!("iqpi: failed to stop a child process: {error}");
            }
        });
    }
}

fn missing_pipe() -> std::io::Error {
    std::io::Error::other("pipe was not created")
}

fn write_commands(mut stdin: ChildStdin, commands: std_mpsc::Receiver<String>) {
    for line in commands {
        let written = stdin
            .write_all(line.as_bytes())
            .and_then(|()| stdin.write_all(b"\n"))
            .and_then(|()| stdin.flush());
        if let Err(error) = written {
            eprintln!("iqpi: writing to a child process failed: {error}");
            return;
        }
    }
    // Sender dropped: returning drops stdin, which is pi's shutdown signal.
}

fn collect_stderr(stderr: impl Read, tail: Arc<Mutex<VecDeque<String>>>) {
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::with_capacity(STDERR_LINE_BYTES);
    loop {
        line.clear();
        match reader
            .by_ref()
            .take(STDERR_LINE_BYTES as u64)
            .read_until(b'\n', &mut line)
        {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        if line.len() == STDERR_LINE_BYTES && !line.ends_with(b"\n") {
            // 只保留诊断行的开头，排空其余内容，不阻塞写入端。
            if reader.skip_until(b'\n').is_err() {
                return;
            }
        }
        let line = String::from_utf8_lossy(&line)
            .trim_end_matches(['\r', '\n'])
            .to_owned();
        if let Ok(mut tail) = tail.lock() {
            if tail.len() == STDERR_TAIL_LINES {
                tail.pop_front();
            }
            tail.push_back(line);
        }
    }
}

fn parse_record(bytes: &[u8]) -> JsonlMessage {
    match serde_json::from_slice::<Value>(bytes) {
        Ok(value) => JsonlMessage::Record(value),
        Err(_) => {
            let preview = &bytes[..bytes.len().min(MALFORMED_PREVIEW_BYTES)];
            JsonlMessage::Malformed(String::from_utf8_lossy(preview).into_owned())
        }
    }
}

/// Splits stdout strictly on LF, as pi's protocol (and ours) requires. `lines()` would
/// be fine too, but byte splitting keeps invalid UTF-8 from ending the stream.
fn read_records(
    stdout: impl Read,
    mut sender: mpsc::Sender<JsonlMessage>,
    child: Arc<Mutex<Child>>,
    stderr_tail: Arc<Mutex<VecDeque<String>>>,
) {
    let mut reader = BufReader::new(stdout);
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("iqpi: reading child stdout failed: {error}");
                break;
            }
        }
        while matches!(buffer.last(), Some(b'\n' | b'\r')) {
            buffer.pop();
        }
        if buffer.is_empty() {
            continue;
        }
        let message = parse_record(&buffer);
        // get_messages 包含图片时可达数十 MB，读完后释放单次大分配。
        if buffer.capacity() > REUSABLE_RECORD_BYTES {
            buffer = Vec::new();
        }
        // Blocking here is the backpressure path: the UI is behind, so stop reading.
        if futures::executor::block_on(sender.send(message)).is_err() {
            return;
        }
    }

    let status = wait_for_exit(&child);
    // Give the stderr thread a moment to drain the final lines.
    thread::sleep(Duration::from_millis(100));
    let stderr_tail = stderr_tail
        .lock()
        .map(|tail| tail.iter().cloned().collect::<Vec<_>>().join("\n"))
        .unwrap_or_default();
    futures::executor::block_on(sender.send(JsonlMessage::Exited {
        status,
        stderr_tail,
    }))
    .ok();
}

/// 等待期间释放锁，让关闭会话的看门狗能终止已关闭输出却未退出的进程。
fn wait_for_exit(child: &Mutex<Child>) -> Option<ExitStatus> {
    loop {
        let status = child.lock().ok()?.try_wait().ok()?;
        if status.is_some() {
            return status;
        }
        thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_malformed_output_is_shortened_before_queueing() {
        let long = "🚀".repeat(10_000);
        let JsonlMessage::Malformed(preview) = parse_record(long.as_bytes()) else {
            panic!("invalid JSON was accepted");
        };
        assert_eq!(preview.chars().count(), 301);
        let json = serde_json::to_vec(&long).unwrap();
        let JsonlMessage::Record(record) = parse_record(&json) else {
            panic!("valid JSON was truncated");
        };
        assert_eq!(record, long);
    }

    #[test]
    fn stderr_keeps_bounded_diagnostics_and_continues_after_invalid_bytes() {
        let tail = Arc::new(Mutex::new(VecDeque::new()));
        let mut bytes = vec![b'x'; STDERR_LINE_BYTES * 8];
        bytes.extend_from_slice(b"\n\xff\nlast\r\n");
        collect_stderr(bytes.as_slice(), tail.clone());
        let lines = tail.lock().unwrap();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].len(), STDERR_LINE_BYTES);
        assert_eq!(lines[2], "last");
    }

    #[test]
    fn waiting_for_exit_does_not_block_the_shutdown_watchdog() {
        const CHILD: &str = "IQPI_TEST_EXIT_WAITER";
        if std::env::var_os(CHILD).is_some() {
            thread::sleep(Duration::from_secs(4));
            return;
        }
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "jsonl::tests::waiting_for_exit_does_not_block_the_shutdown_watchdog",
            ])
            .env(CHILD, "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        crate::platform::hide_console(&mut command);
        let child = Arc::new(Mutex::new(command.spawn().unwrap()));
        let watcher = child.clone();
        let waiter = thread::spawn(move || wait_for_exit(&watcher));
        thread::sleep(Duration::from_millis(100));
        let start = Instant::now();
        child.lock().unwrap().kill().unwrap();
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(waiter.join().unwrap().is_some());
    }

    #[test]
    fn shutdown_all_drains_cleanly_without_blocking() {
        const CHILD: &str = "IQPI_TEST_SHUTDOWN_ALL";
        if std::env::var_os(CHILD).is_some() {
            let mut line = String::new();
            let _ = std::io::stdin().read_to_string(&mut line);
            return;
        }
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "jsonl::tests::shutdown_all_drains_cleanly_without_blocking",
        ]);
        command
            .env(CHILD, "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        crate::platform::hide_console(&mut command);
        let (proc1, _rx1) = JsonlProcess::spawn(&mut command).unwrap();
        let start = Instant::now();
        JsonlProcess::shutdown_all(vec![proc1], Duration::from_secs(3));
        assert!(start.elapsed() < Duration::from_secs(3));
    }
}
