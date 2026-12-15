//! [INPUT]: 固定的 Pi 和 npm HTTPS 地址、本机 curl。
//! [OUTPUT]: 下载有大小与时间限制的 JSON，校验 npm 包名。
//! [POS]: 主站与官方包版本检查、手动包搜索共用同一受限下载入口。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::process::Command;
use std::time::Duration;

use crate::pi;

pub(crate) fn download_json(url: &str, limit: &str) -> Result<Vec<u8>, String> {
    let curl = pi::find_on_path(if cfg!(windows) { "curl.exe" } else { "curl" })
        .ok_or_else(|| t!("piup-no-curl"))?;
    let mut command = Command::new(curl);
    command.args([
        "-q",
        "-fsS",
        "--globoff",
        "--proto",
        "=https",
        "--connect-timeout",
        "5",
        "--max-time",
        "12",
        "--max-filesize",
        limit,
        "--",
        url,
    ]);
    crate::platform::hide_console(&mut command);
    let output = pi::run_captured(&mut command, Duration::from_secs(15))
        .map_err(|_| t!("piup-network-error"))?;
    if !output.status.success() {
        return Err(t!("piup-network-error"));
    }
    Ok(output.stdout)
}

/// The npm package name of an unpinned `npm:` source; pinned versions and
/// git sources are not offered (pi does not move them either).
pub(crate) fn npm_name(source: &str) -> Option<String> {
    let spec = source.strip_prefix("npm:")?;
    let (scope, rest) = match spec.strip_prefix('@') {
        Some(rest) => ("@", rest),
        None => ("", spec),
    };
    let valid = |part: &str| {
        !part.is_empty()
            && !part.starts_with(['.', '-'])
            && part
                .bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'-' | b'_' | b'.'))
    };
    if rest.len() > 214
        || !(if scope.is_empty() {
            valid(rest)
        } else {
            rest.split_once('/')
                .is_some_and(|(a, b)| valid(a) && valid(b))
        })
    {
        return None;
    }
    Some(format!("{scope}{rest}"))
}
