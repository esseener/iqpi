//! [INPUT]: Pi 目录清单、项目路径、同项目的上次摘要与需要常驻的文件集合。
//! [OUTPUT]: 按最近活动排序的会话。普通会话分页，固定项附带返回。
//! [POS]: 只从已配置的会话目录取候选。侧栏状态中的路径不能直接触发读取。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::{SessionSummary, read_title, session_directories};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn list_sessions(workspace: &Path, limit: usize) -> Vec<SessionSummary> {
    sidebar_sessions(workspace, limit, &HashSet::new(), Vec::new()).0
}

pub fn sidebar_sessions(
    workspace: &Path,
    limit: usize,
    keep: &HashSet<PathBuf>,
    previous: Vec<SessionSummary>,
) -> (Vec<SessionSummary>, bool) {
    let mut files = HashMap::new();
    for directory in session_directories(workspace) {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "jsonl") {
                continue;
            }
            if let Ok(meta) = entry.metadata()
                && meta.is_file()
                && let Ok(modified) = meta.modified()
            {
                files.insert(path, modified);
            }
        }
    }
    page(files.into_iter().collect(), limit, keep, previous, |file| {
        read_title(file, workspace)
    })
}

fn page(
    mut files: Vec<(PathBuf, SystemTime)>,
    limit: usize,
    keep: &HashSet<PathBuf>,
    previous: Vec<SessionSummary>,
    mut title: impl FnMut(&Path) -> Option<String>,
) -> (Vec<SessionSummary>, bool) {
    files.sort_unstable_by(|(a, t), (b, u)| u.cmp(t).then_with(|| a.cmp(b)));
    let mut cached: HashMap<_, _> = previous
        .into_iter()
        .map(|summary| (summary.path, (summary.modified, summary.title)))
        .collect();
    let mut rows = Vec::new();
    let mut ordinary = 0;
    let mut more = false;
    for (path, modified) in files {
        let keep_visible = keep.contains(&path);
        if more && !keep_visible {
            continue;
        }
        let Some(title) = cached
            .remove(&path)
            .filter(|(time, _)| *time == modified)
            .map(|(_, s)| s)
            .or_else(|| title(&path))
        else {
            continue;
        };
        if !keep_visible {
            if ordinary >= limit {
                more = true;
                continue;
            }
            ordinary += 1;
        }
        rows.push(SessionSummary {
            path,
            title,
            modified,
        });
    }
    (rows, more)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    fn files() -> Vec<(PathBuf, SystemTime)> {
        (1..=30)
            .map(|i| {
                (
                    PathBuf::from(i.to_string()),
                    UNIX_EPOCH + Duration::from_secs(i),
                )
            })
            .collect()
    }

    #[test]
    fn older_marked_threads_are_reachable_and_do_not_displace_recent_threads() {
        let keep = HashSet::from([
            PathBuf::from("1"),
            PathBuf::from("29"),
            PathBuf::from("outside"),
        ]);
        let mut reads = 0;
        let (list, more) = page(files(), 4, &keep, vec![], |file| {
            reads += 1;
            (file != Path::new("28")).then(|| file.display().to_string())
        });
        assert!(more);
        assert_eq!(reads, 8);
        assert_eq!(
            list.iter()
                .map(|row| row.title.as_str())
                .collect::<Vec<_>>(),
            ["30", "29", "27", "26", "25", "1"]
        );
    }

    #[test]
    fn refresh_reads_only_changed_files_and_never_keeps_a_deleted_row() {
        let (old, _) = page(files(), 30, &HashSet::new(), vec![], |_| Some("old".into()));
        let mut changed = files();
        changed.pop();
        changed[0].1 += Duration::from_secs(90);
        let (list, more) = page(changed, 30, &HashSet::new(), old, |file| {
            assert_eq!(file, Path::new("1"));
            Some("new".into())
        });
        assert!(!more);
        assert_eq!(list.len(), 29);
        assert_eq!(list[0].title, "new");
    }
}
