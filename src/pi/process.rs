//! [INPUT]: Pi 子进程、超时、可选标准输入与取消信号。
//! [OUTPUT]: 按命令的输出上限收集两条管道，返回进程结果或末行错误。
//! [POS]: 短命令共用超时和进程树清理，RPC 使用 jsonl。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const MAX_OUTPUT_BYTES: u64 = 512 * 1024;

/// 排空两条管道，限制保留的输出，避免安装过程的长日志占满内存。
fn read_output(mut stream: impl Read, limit: u64) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stream.by_ref().take(limit).read_to_end(&mut bytes)?;
    std::io::copy(&mut stream, &mut std::io::sink())?;
    Ok(bytes)
}

pub(crate) fn run_captured(command: &mut Command, timeout: Duration) -> Result<Output, String> {
    capture(command, timeout, None)
}

pub(super) fn capture(
    command: &mut Command,
    timeout: Duration,
    input: Option<Vec<u8>>,
) -> Result<Output, String> {
    capture_bounded(command, timeout, input, MAX_OUTPUT_BYTES, || false)
}

pub(super) fn capture_bounded(
    command: &mut Command,
    timeout: Duration,
    input: Option<Vec<u8>>,
    stdout_limit: u64,
    mut interrupted: impl FnMut() -> bool,
) -> Result<Output, String> {
    let mut child = command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;

    let stdout = child.stdout.take().ok_or("stdout is unavailable")?;
    let stderr = child.stderr.take().ok_or("stderr is unavailable")?;
    let reader = thread::spawn(move || read_output(stdout, stdout_limit));
    let error_reader = thread::spawn(move || read_output(stderr, MAX_OUTPUT_BYTES));
    // 独立写入，避免子进程先写满输出管道时相互等待。用户内容不出现在命令行。
    if let Some(input) = input
        && let Some(mut pipe) = child.stdin.take()
    {
        thread::spawn(move || {
            use std::io::Write as _;
            let _ = pipe.write_all(&input);
        });
    }

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if reader.is_finished() && error_reader.is_finished() => {
                let text = reader
                    .join()
                    .map_err(|_| "the reader thread panicked".to_string())?
                    .map_err(|error| error.to_string())?;
                let error_text = error_reader
                    .join()
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or_default();
                return Ok(Output {
                    status,
                    stdout: text,
                    stderr: error_text,
                });
            }
            Ok(status) if started.elapsed() > timeout || interrupted() => {
                if status.is_none()
                    && let Err(error) = crate::platform::kill_process_tree(&mut child)
                {
                    return Err(t!("pi-timed-out", error = error));
                }
                let _ = child.wait();
                return Err(t!("pi-no-answer", seconds = timeout.as_secs()));
            }
            Ok(_) => thread::sleep(Duration::from_millis(20)),
            Err(error) => return Err(error.to_string()),
        }
    }
}

pub(crate) fn run_with_timeout(command: &mut Command, timeout: Duration) -> Result<String, String> {
    let output = run_captured(command, timeout)?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let message = String::from_utf8_lossy(&output.stderr);
    Err(message
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| t!("pi-exited-with", status = output.status)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_is_bounded_but_the_entire_pipe_is_consumed() {
        let mut pipe = std::io::Cursor::new(vec![b'a'; MAX_OUTPUT_BYTES as usize + 700]);
        let data = read_output(&mut pipe, MAX_OUTPUT_BYTES).unwrap();
        assert_eq!(data.len() as u64, MAX_OUTPUT_BYTES);
        assert_eq!(pipe.position(), MAX_OUTPUT_BYTES + 700);
    }
}
