//! [INPUT]: `local_api` 端点、回环请求函数与进程内 `127.0.0.1:0` 模拟 TCP 服务器。
//! [OUTPUT]: 校验 Bearer 头、JSON 负载、Content-Length/chunked/EOF 响应、HTTP 错误、端点文件安全与令牌脱敏。
//! [POS]: `local_api` 的独立单测模块；只绑定临时回环端口与临时目录，不接触真实 `~/.pi-weixin-bridge` 守护进程。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use std::net::TcpListener;
use std::sync::mpsc;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join(format!("iqpi-local-api-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn endpoint(port: u16) -> LocalApiEndpoint {
    LocalApiEndpoint {
        host: "127.0.0.1".into(),
        port,
        token: "secret-token-123".into(),
        pid: std::process::id().into(),
    }
}

fn response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

fn serve(replies: Vec<String>) -> (u16, mpsc::Receiver<String>, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    let handle = std::thread::spawn(move || {
        for reply in replies {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut data = Vec::new();
            let mut byte = [0u8; 1];
            while !data.windows(4).any(|window| window == b"\r\n\r\n") {
                stream.read_exact(&mut byte).unwrap();
                data.push(byte[0]);
            }
            let head = String::from_utf8_lossy(&data).to_string();
            let length = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().ok())
                        .flatten()
                })
                .unwrap_or(0);
            let mut body = vec![0u8; length];
            if length > 0 {
                stream.read_exact(&mut body).unwrap();
            }
            tx.send(format!("{head}{}", String::from_utf8_lossy(&body)))
                .unwrap();
            stream.write_all(reply.as_bytes()).unwrap();
        }
    });
    (port, rx, handle)
}

#[test]
fn requests_roundtrip_with_bearer_header_and_json_bodies() {
    let status_json = r#"{"ok":true,"pid":7,"accountId":"a","state":"running","busy":true,"startedAt":1797500000123,"stage":"tool","toolName":"bash","toolCount":3,"thinkingText":"step 1","streamingText":"hello","milestones":[{"at":1797500000500,"text":"  已定位报错位置  "},{"at":0,"text":"  "},{"text":"正在运行单测"}],"thinkingLevel":"low","thinkingLevels":["off","low","max"],"model":"m1","workspace":"w","hasWeixinTarget":true}"#;
    let abort_reply = "HTTP/1.1 200 OK\r\n\r\n{\"ok\":true,\"stopped\":true}".to_string();
    let (port, rx, handle) = serve(vec![
        response("200 OK", status_json),
        response("202 Accepted", r#"{"ok":true,"queued":true}"#),
        abort_reply,
    ]);
    let ep = endpoint(port);

    let status = fetch_status(&ep).unwrap();
    assert!(status.busy && status.has_weixin_target);
    assert_eq!(status.started_at, Some(1797500000123));
    assert_eq!(status.stage.as_deref(), Some("tool"));
    assert_eq!(status.tool_name.as_deref(), Some("bash"));
    assert_eq!(status.tool_count, 3);
    assert_eq!(status.thinking_text, "step 1");
    assert_eq!(status.streaming_text, "hello");
    assert_eq!(
        status.milestones,
        [
            LiveMilestone {
                at: Some(1797500000500),
                text: "已定位报错位置".into()
            },
            LiveMilestone {
                at: None,
                text: "正在运行单测".into()
            }
        ]
    );
    assert_eq!(status.thinking_level.as_deref(), Some("low"));
    assert_eq!(status.thinking_levels, ["off", "low", "max"]);
    assert_eq!(status.model.as_deref(), Some("m1"));
    let first = rx.recv().unwrap();
    assert!(first.starts_with("GET /api/status HTTP/1.1\r\n"));
    assert!(first.contains("Authorization: Bearer secret-token-123"));

    let reply = send_chat(&ep, "hi", &[("image/png".into(), "AAAA".into())], true).unwrap();
    assert!(reply.is_none());
    let second = rx.recv().unwrap();
    assert!(second.starts_with("POST /api/chat HTTP/1.1\r\n"));
    assert!(second.contains("Authorization: Bearer secret-token-123"));
    assert!(second.contains(r#""text":"hi""#));
    assert!(second.contains(r#""mimeType":"image/png""#));
    assert!(second.contains(r#""syncToWeixin":true"#));

    assert!(abort_chat(&ep).unwrap());
    let third = rx.recv().unwrap();
    assert!(third.starts_with("POST /api/abort HTTP/1.1\r\n"));
    handle.join().unwrap();
}

#[test]
fn chunked_responses_and_http_errors_are_handled() {
    let part1 = "{\"ok\":true,";
    let part2 = "\"stopped\":true}";
    let chunked = format!(
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{}\r\n{:x}\r\n{}\r\n0\r\n\r\n",
        part1.len(),
        part1,
        part2.len(),
        part2
    );
    let (port, _rx, handle) = serve(vec![
        chunked,
        response("401 Unauthorized", r#"{"ok":false,"error":"bad token"}"#),
        "HTTP/1.1 500 Internal Server Error\r\n\r\n".into(),
    ]);
    let ep = endpoint(port);
    assert!(abort_chat(&ep).unwrap());
    let error = fetch_status(&ep).unwrap_err();
    assert_eq!(error, "bad token");
    let error = abort_chat(&ep).unwrap_err();
    assert!(error.contains("500"));
    handle.join().unwrap();
}

#[test]
fn read_endpoint_validates_file_loopback_live_pid_and_redacts_token() {
    let dir = temp_dir("endpoint");
    std::fs::create_dir_all(dir.join("daemon")).unwrap();
    let path = dir.join("daemon").join("local-api.json");
    let write = |value: Value| {
        std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    };
    let live_pid = std::process::id() as u64;
    let valid = json!({"host":"127.0.0.1","port":52746,"token":"super-secret-token","pid":live_pid,"version":1});
    write(valid.clone());
    let ep = read_endpoint_in(&dir).expect("valid endpoint");
    assert_eq!(ep.port, 52746);
    assert_eq!(ep.pid, live_pid);
    assert_eq!(ep.token, "super-secret-token");
    let debug = format!("{ep:?}");
    assert!(debug.contains("[REDACTED]"));
    assert!(!debug.contains("super-secret-token"));

    for value in [
        json!({"host":"0.0.0.0","port":52746,"token":"t","pid":live_pid}),
        json!({"host":"localhost","port":52746,"token":"t","pid":live_pid}),
        json!({"host":"127.0.0.1","port":0,"token":"t","pid":live_pid}),
        json!({"host":"127.0.0.1","port":52746,"token":"  ","pid":live_pid}),
        json!({"host":"127.0.0.1","port":52746,"token":"t","pid":0}),
    ] {
        write(value);
        assert!(read_endpoint_in(&dir).is_none());
    }

    let args: &[&str] = if cfg!(windows) {
        &["/C", "exit", "0"]
    } else {
        &["-c", "exit 0"]
    };
    let mut child = std::process::Command::new(if cfg!(windows) { "cmd" } else { "sh" })
        .args(args)
        .spawn()
        .unwrap();
    let dead_pid = u64::from(child.id());
    child.wait().unwrap();
    write(json!({"host":"127.0.0.1","port":52746,"token":"t","pid":dead_pid}));
    assert!(read_endpoint_in(&dir).is_none());

    let target = dir.join("target.json");
    std::fs::write(&target, serde_json::to_vec(&valid).unwrap()).unwrap();
    let link = dir.join("daemon").join("local-api.json");
    let _ = std::fs::remove_file(&link);
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&target, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(&target, &link).is_ok();
    #[cfg(not(any(unix, windows)))]
    let linked = false;
    if linked {
        assert!(read_endpoint_in(&dir).is_none());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn non_loopback_endpoint_is_rejected_before_connecting() {
    let mut ep = endpoint(9);
    ep.host = "192.168.1.5".into();
    assert!(fetch_status(&ep).is_err());
    assert!(send_chat(&ep, "x", &[], false).is_err());
    assert!(abort_chat(&ep).is_err());
}

#[test]
fn validate_chat_payload_enforces_limits_and_parses_slash_reply() {
    let nine_images: Vec<(String, String)> = (0..=MAX_CHAT_IMAGES)
        .map(|_| ("image/png".to_string(), "AAAA".to_string()))
        .collect();
    assert_eq!(
        validate_chat_payload("", &nine_images, true),
        Err(ChatPayloadError::TooManyImages {
            max: MAX_CHAT_IMAGES
        })
    );

    let oversized = vec![("image/png".to_string(), "A".repeat(MAX_CHAT_BODY_BYTES))];
    assert_eq!(
        validate_chat_payload("", &oversized, false),
        Err(ChatPayloadError::BodyTooLarge {
            max_mib: MAX_CHAT_BODY_BYTES / (1024 * 1024)
        })
    );

    let (port, _rx, handle) = serve(vec![response(
        "200 OK",
        r#"{"ok":true,"queued":false,"reply":"pong"}"#,
    )]);
    let ep = endpoint(port);
    assert_eq!(
        send_chat(&ep, "/ping", &[], false).unwrap().as_deref(),
        Some("pong")
    );
    handle.join().unwrap();
}

#[test]
fn model_thinking_and_new_session_endpoints_roundtrip() {
    let (port, rx, handle) = serve(vec![
        response(
            "200 OK",
            r#"{"ok":true,"models":[{"provider":"magpie","id":"group/guomo","name":"国模"}]}"#,
        ),
        response(
            "200 OK",
            r#"{"ok":true,"models":[{"provider":"magpie","id":"group/guomo","name":"国模"}]}"#,
        ),
        response(
            "200 OK",
            r#"{"ok":true,"model":"magpie/group/guomo","thinkingLevel":"low","thinkingLevels":["off","low","high"]}"#,
        ),
        response(
            "200 OK",
            r#"{"ok":true,"thinkingLevel":"high","thinkingLevels":["off","low","high"]}"#,
        ),
        response("200 OK", r#"{"ok":true,"message":"已开始新对话"}"#),
    ]);
    let ep = endpoint(port);
    let models = fetch_models(&ep, false).unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["id"].as_str(), Some("group/guomo"));
    let refreshed = fetch_models(&ep, true).unwrap();
    assert_eq!(refreshed.len(), 1);

    let (model, level, levels) = set_model(&ep, "magpie", "group/guomo").unwrap();
    assert_eq!(model, "magpie/group/guomo");
    assert_eq!(level.as_deref(), Some("low"));
    assert_eq!(levels, ["off", "low", "high"]);

    let (level, _) = set_thinking_level(&ep, "high").unwrap();
    assert_eq!(level.as_deref(), Some("high"));

    reset_new_session(&ep).unwrap();
    let req1 = rx.recv().unwrap();
    let req1_refresh = rx.recv().unwrap();
    let req2 = rx.recv().unwrap();
    let req3 = rx.recv().unwrap();
    let req4 = rx.recv().unwrap();
    assert!(req1.starts_with("GET /api/models "));
    assert!(req1_refresh.starts_with("GET /api/models?refresh=1 "));
    assert!(req2.contains(r#""modelId":"group/guomo""#));
    assert!(req3.contains(r#""level":"high""#));
    assert!(req4.starts_with("POST /api/new-session "));
    handle.join().unwrap();
}

#[test]
fn fetch_status_tolerates_missing_milestones_and_caps_at_twenty() {
    let mut entries = Vec::new();
    for i in 0..25 {
        entries.push(format!(
            r#"{{"at":{},"text":"step {i}"}}"#,
            1797500000000i64 + i
        ));
    }
    let capped_json = format!(
        r#"{{"ok":true,"busy":true,"milestones":[{}]}}"#,
        entries.join(",")
    );
    let (port, _rx, handle) = serve(vec![
        response("200 OK", r#"{"ok":true,"busy":false}"#),
        response("200 OK", &capped_json),
    ]);
    let ep = endpoint(port);
    let legacy = fetch_status(&ep).unwrap();
    assert!(legacy.milestones.is_empty());

    let capped = fetch_status(&ep).unwrap();
    assert_eq!(capped.milestones.len(), 20);
    assert_eq!(capped.milestones[0].text, "step 0");
    assert_eq!(capped.milestones[19].text, "step 19");
    handle.join().unwrap();
}
