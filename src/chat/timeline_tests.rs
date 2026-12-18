//! [INPUT]: 模拟聊天行切片与 `Timeline` 状态机。
//! [OUTPUT]: 校验 `Kind::Milestone` 默认外露阶段小结、思考/工具折叠、展开不重复、流式不提前外露与 500 次纯工具不分配可见行。
//! [POS]: `timeline.rs` 的独立单元测试模块，保持主模块 <= 800 行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;

fn trip() -> Vec<Row> {
    history_rows(
        &[
            json!({"role":"user","content":"which train?"}),
            json!({"role":"assistant","content":[{"type":"thinking","thinking":"private notes"},{"type":"text","text":"intermediate update"},{"type":"toolCall","id":"train","name":"times"}]}),
            json!({"role":"toolResult","toolCallId":"train","content":[{"type":"text","text":"log"}]}),
            json!({"role":"assistant","content":[{"type":"toolCall","id":"map","name":"route"}],"stopReason":"toolUse"}),
            json!({"role":"toolResult","toolCallId":"map","content":[{"type":"text","text":"log2"}]}),
            json!({"role":"assistant","content":[{"type":"thinking","thinking":"review"},{"type":"text","text":"result"}]}),
        ],
        &[],
    )
}

fn visible(t: &Timeline) -> Vec<(usize, Kind)> {
    t.items.iter().map(|i| (i.row, i.kind)).collect()
}

#[test]
fn a_summary_and_its_usage_do_not_invent_an_unanswered_turn() {
    let mut rows = history_rows(&[json!({"role":"compactionSummary","summary":"计划"})], &[]);
    rows.push(Row::Notice {
        tone: Tone::Process,
        text: "33 token".into(),
    });
    rows.extend(trip());
    let mut t = Timeline::default();
    t.rebuild(&rows, 0, false, false, |_| false);
    assert_eq!(
        visible(&t),
        [
            (0, Kind::Message),
            (1, Kind::Message),
            (2, Kind::Message),
            (3, Kind::Milestone),
            (6, Kind::Message)
        ]
    );
    assert!(!t.turn(0).unwrap().details);
    assert!(t.turn(2).unwrap().details);
}

#[test]
fn late_process_entries_expand_but_an_idle_command_stays_visible() {
    let mut rows = trip();
    let entry = json!({"type":"custom_message","display":true,"content":"同步完成"});
    rows.push(history::appended_row(&entry).unwrap());
    rows.push(history::appended_row(&json!({"type":"compaction","summary":"出行计划"})).unwrap());
    rows.push(history::extension_row(&entry, false).unwrap());
    let mut t = Timeline::default();
    t.rebuild(&rows, 0, false, false, |_| false);
    assert_eq!(
        visible(&t),
        [
            (0, Kind::Message),
            (1, Kind::Milestone),
            (4, Kind::Message),
            (7, Kind::Message)
        ]
    );
    t.choices.insert(0, true);
    t.rebuild(&rows, 0, false, false, |_| false);
    assert!(visible(&t).ends_with(&[(5, Kind::Step), (6, Kind::Step), (7, Kind::Message)]));
    let mut standalone = Timeline::default();
    standalone.rebuild(&rows[5..6], 0, false, false, |_| false);
    assert_eq!(visible(&standalone), [(0, Kind::Message)]);
}

#[test]
fn public_milestones_surface_by_default_while_thoughts_and_tools_stay_folded() {
    let mut t = Timeline::default();
    let rows = trip();
    for n in 1..=rows.len() {
        t.rebuild(&rows[..n], n - 1, true, false, |_| false);
        let expected = if n >= 2 {
            vec![(0, Kind::Message), (1, Kind::Milestone)]
        } else {
            vec![(0, Kind::Message)]
        };
        assert_eq!(visible(&t), expected);
    }
    t.rebuild(&rows, rows.len(), false, false, |_| false);
    assert_eq!(
        visible(&t),
        [(0, Kind::Message), (1, Kind::Milestone), (4, Kind::Message)]
    );
    assert_eq!(t.current().unwrap().tools, 2);
    assert_eq!(t.position(1), Some(1));
    assert_eq!(t.current().unwrap().first_detail, None);

    let mut history = Timeline::default();
    history.rebuild(&rows, 0, false, false, |_| false);
    assert_eq!(t.items, history.items);

    t.choices.insert(0, true);
    t.rebuild(&rows, 0, false, false, |_| false);
    assert_eq!(
        visible(&t),
        [
            (0, Kind::Message),
            (1, Kind::Thoughts),
            (1, Kind::Milestone),
            (2, Kind::Step),
            (3, Kind::Step),
            (4, Kind::Thoughts),
            (4, Kind::Message)
        ]
    );
    assert_eq!(t.position(1), Some(2));
    assert_eq!(t.position(4), Some(6));
    assert_eq!(t.current().unwrap().first_detail, Some(1));

    t.rebuild(&rows, 0, false, true, |_| false);
    assert!(!t.items.iter().any(|item| item.kind == Kind::Thoughts));
    assert_eq!(t.position(1), Some(1));
    assert_eq!(t.position(4), Some(4));
}

#[test]
fn streaming_assistant_is_not_promoted_to_milestone_prematurely() {
    let mut rows = trip();
    if let Row::Assistant { streaming, .. } = &mut rows[1] {
        *streaming = true;
    }
    let mut t = Timeline::default();
    t.rebuild(&rows, 0, true, false, |_| false);
    assert_eq!(visible(&t), [(0, Kind::Message)]);

    if let Row::Assistant { streaming, .. } = &mut rows[1] {
        *streaming = false;
    }
    t.rebuild(&rows, 1, true, false, |_| false);
    assert_eq!(visible(&t), [(0, Kind::Message), (1, Kind::Milestone)]);
}

#[test]
fn preceding_choices_survive_later_turns_and_their_live_updates() {
    let mut t = Timeline::default();
    let mut rows = trip();
    t.choices.insert(0, true);
    t.rebuild(&rows, 0, false, false, |_| false);
    let first = t.items.clone();
    rows.extend(trip());
    t.rebuild(&rows, 5, true, false, |_| false);
    assert_eq!(&t.items[..first.len()], first.as_slice());
    assert_eq!(t.position(5), Some(7));
    assert_eq!(t.position(6), Some(8));
    assert_eq!(t.position(9), None);
    t.rebuild(&rows, 9, false, false, |_| false);
    assert_eq!(t.position(9), Some(9));
    assert!(!t.current().unwrap().open);
    assert!(t.turn(4).unwrap().open);
}

#[test]
fn pending_tool_questions_and_failures_never_disappear() {
    let rows = trip();
    let mut t = Timeline::default();
    t.rebuild(&rows[..4], 0, true, false, |i| i == 2);
    assert_eq!(
        visible(&t),
        [(0, Kind::Message), (1, Kind::Milestone), (2, Kind::Step)]
    );
    t.rebuild(&rows[..4], 2, false, false, |_| false);
    assert_eq!(t.current().unwrap().answer, None);
    assert_eq!(
        visible(&t),
        [(0, Kind::Message), (1, Kind::Milestone), (3, Kind::Trail)]
    );
    let mut failed = history_rows(
        &[
            json!({"role":"user","content":"start"}),
            json!({"role":"assistant","stopReason":"error","errorMessage":"missing","content":[]}),
            json!({"role":"bashExecution","command":"manual","output":"ok","exitCode":0}),
        ],
        &[],
    );
    failed.push(Row::Notice {
        tone: Tone::Warning,
        text: "warning".to_string(),
    });
    t.rebuild(&failed, 0, false, false, |_| false);
    assert_eq!(
        visible(&t),
        [
            (0, Kind::Message),
            (1, Kind::Message),
            (2, Kind::Message),
            (3, Kind::Message)
        ]
    );
}

#[test]
fn expanding_only_inserts_steps_and_invalidating_a_split_reply_covers_both_rows() {
    let rows = trip();
    let mut t = Timeline::default();
    t.rebuild(&rows, 0, false, false, |_| false);
    let before = t.items.clone();
    t.choices.insert(0, true);
    t.rebuild(&rows, 0, false, false, |_| false);
    assert_eq!(difference(&before, &t.items), (1..2, 5));
    assert_eq!(difference(&t.items, &before), (1..6, 1));
    assert_eq!(t.positions(4), 5..7);
    assert_eq!(difference(&before, &before), (3..3, 0));
}

#[test]
fn earlier_work_stays_live_while_a_follow_up_waits_and_stops_only_once() {
    let mut rows = trip();
    rows.truncate(3);
    if let Row::Tool { status, .. } = &mut rows[2] {
        *status = ToolStatus::Running;
    }
    let mut prompt = trip().remove(0);
    if let Row::User { steering, .. } = &mut prompt {
        *steering = true;
    }
    rows.push(prompt);
    let mut t = Timeline::default();
    t.rebuild(&rows, 0, true, false, |_| false);
    assert_eq!(t.current().unwrap().running_tool, Some(2));
    assert_eq!(
        visible(&t),
        [(0, Kind::Message), (1, Kind::Milestone), (3, Kind::Message)]
    );
    rows.push(Row::Notice {
        tone: Tone::Stopped,
        text: "stopped".to_owned(),
    });
    t.rebuild(&rows, 4, false, false, |_| false);
    assert!(t.current().unwrap().stopped);
    assert_eq!(
        visible(&t),
        [
            (0, Kind::Message),
            (1, Kind::Milestone),
            (3, Kind::Message),
            (4, Kind::Trail)
        ]
    );
}

#[test]
fn successful_retry_is_part_of_the_process() {
    let mut rows = trip();
    rows.insert(
        1,
        Row::Notice {
            tone: Tone::Process,
            text: "retry".to_owned(),
        },
    );
    let mut t = Timeline::default();
    t.rebuild(&rows, 0, false, false, |_| false);
    assert_eq!(
        visible(&t),
        [(0, Kind::Message), (2, Kind::Milestone), (5, Kind::Message)]
    );
    t.choices.insert(0, true);
    t.rebuild(&rows, 0, false, false, |_| false);
    assert_eq!(t.position(1), Some(1));
}

#[test]
fn many_tools_do_not_allocate_visible_rows_when_closed() {
    let mut rows = trip();
    let answer = rows.pop().unwrap();
    for _ in 0..500 {
        let mut more = trip();
        rows.push(more.remove(2));
    }
    rows.push(answer);
    let mut t = Timeline::default();
    t.rebuild(&rows, 0, false, false, |_| false);
    assert_eq!(t.len(), 3);
    assert_eq!(t.current().unwrap().tools, 502);
    assert_eq!(t.position(rows.len() - 1), Some(2));
}

#[test]
fn settled_turn_falls_back_to_user_answer_wall_duration_and_keeps_plain_chat_clean() {
    let rows = history_rows(
        &[
            json!({"role":"user","timestamp":1_700_000_000_000_i64,"content":"hi"}),
            json!({"role":"assistant","timestamp":1_700_000_002_500_i64,"content":[{"type":"text","text":"hello"}]}),
            json!({"role":"user","timestamp":1_700_000_010_000_i64,"content":"think"}),
            json!({"role":"assistant","timestamp":1_700_000_014_200_i64,"content":[{"type":"thinking","thinking":"deep"},{"type":"text","text":"done"}]}),
        ],
        &[],
    );
    let mut t = Timeline::default();
    t.rebuild(&rows, 0, false, false, |_| false);
    let plain = t.turn(0).unwrap();
    assert!(!plain.details);
    assert_eq!(plain.duration_ms, 2500);

    let reasoned = t.turn(2).unwrap();
    assert!(reasoned.details);
    assert_eq!(reasoned.thoughts, 1);
    assert_eq!(reasoned.duration_ms, 4200);
}
