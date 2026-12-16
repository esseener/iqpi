//! [INPUT]: Markdown 引用块首行、HTML 块文本。
//! [OUTPUT]: 识别 GitHub 提示框标记（NOTE/TIP/IMPORTANT/WARNING/CAUTION）与 `<details>` 折叠块。
//! [POS]: markdown 解析的纯文本辅助。不依赖界面，便于单测。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalloutKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

/// 引用块首段以 `[!KIND]` 开头时返回提示框类型和要剥掉的字节数（含标记后的空白与首个换行）。
pub fn callout_marker(text: &str) -> Option<(CalloutKind, usize)> {
    let rest = text.strip_prefix("[!")?;
    let close = rest.find(']')?;
    let kind = match rest[..close].to_ascii_uppercase().as_str() {
        "NOTE" => CalloutKind::Note,
        "TIP" => CalloutKind::Tip,
        "IMPORTANT" => CalloutKind::Important,
        "WARNING" => CalloutKind::Warning,
        "CAUTION" => CalloutKind::Caution,
        _ => return None,
    };
    let marker_end = 2 + close + 1;
    let tail = &text[marker_end..];
    let skipped = tail.len() - tail.trim_start_matches([' ', '\t', '\r', '\n']).len();
    Some((kind, marker_end + skipped))
}

#[derive(Debug, PartialEq, Eq)]
pub enum DetailsHtml {
    /// `<details>` 起始块。`closed` 表示同一块里已经带着 `</details>`。
    Open {
        summary: String,
        body: String,
        closed: bool,
    },
    Close,
}

fn strip_tags(text: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

pub fn classify_details_html(html: &str) -> Option<DetailsHtml> {
    let trimmed = html.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("</details") {
        return Some(DetailsHtml::Close);
    }
    if !lower.starts_with("<details") {
        return None;
    }
    let open_end = lower.find('>')? + 1;
    let after = &trimmed[open_end..];
    let after_lower = &lower[open_end..];
    let (summary, rest) = match (after_lower.find("<summary"), after_lower.find("</summary>")) {
        (Some(start), Some(end)) if start < end => {
            let tag_end = start + after_lower[start..].find('>')? + 1;
            if tag_end > end {
                (String::new(), after)
            } else {
                (
                    strip_tags(&after[tag_end..end]),
                    &after[end + "</summary>".len()..],
                )
            }
        }
        _ => (String::new(), after),
    };
    let (body, closed) = match rest.to_ascii_lowercase().rfind("</details>") {
        Some(position) => (&rest[..position], true),
        None => (rest, false),
    };
    Some(DetailsHtml::Open {
        summary,
        body: body.trim().to_string(),
        closed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callout_markers_match_case_insensitively_and_skip_the_line_break() {
        assert_eq!(
            callout_marker("[!warning]\n小心"),
            Some((CalloutKind::Warning, "[!warning]\n".len()))
        );
        assert_eq!(
            callout_marker("[!TIP] 先试这个"),
            Some((CalloutKind::Tip, "[!TIP] ".len()))
        );
        assert_eq!(callout_marker("[!UNKNOWN]\nx"), None);
        assert_eq!(callout_marker("普通 [!NOTE]"), None);
    }

    #[test]
    fn details_html_splits_summary_body_and_closing_tag() {
        assert_eq!(
            classify_details_html("<details>\n<summary>更多</summary>\n"),
            Some(DetailsHtml::Open {
                summary: "更多".into(),
                body: String::new(),
                closed: false
            })
        );
        assert_eq!(
            classify_details_html("<details open><summary><b>标题</b></summary>\n正文\n</details>"),
            Some(DetailsHtml::Open {
                summary: "标题".into(),
                body: "正文".into(),
                closed: true
            })
        );
        assert_eq!(
            classify_details_html("</details>\n"),
            Some(DetailsHtml::Close)
        );
        assert_eq!(classify_details_html("<div>x</div>"), None);
    }
}
