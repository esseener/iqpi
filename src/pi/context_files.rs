//! [INPUT]: 当前 Setup 的 Agent 目录与项目工作区路径。
//! [OUTPUT]: 按全局及祖先目录从根到当前项目顺序发现去重后的 AGENTS.md / CLAUDE.md 上下文文件。
//! [POS]: 在资源管理视图提供零终端上下文文件总览与快捷打开入口。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextScope {
    Global,
    Project,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextFile {
    pub scope: ContextScope,
    pub path: PathBuf,
}

const NAMES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];
const MAX_ANCESTORS: usize = 8;

pub fn discover(agent_dir: Option<&Path>, project: Option<&Path>) -> Vec<ContextFile> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    let mut push = |scope: ContextScope, candidate: PathBuf| {
        if !candidate.is_file() {
            return;
        }
        let key = crate::platform::canonical(&candidate).unwrap_or_else(|_| candidate.clone());
        if seen.insert(key) {
            out.push(ContextFile {
                scope,
                path: candidate,
            });
        }
    };

    if let Some(dir) = agent_dir {
        for name in NAMES {
            push(ContextScope::Global, dir.join(name));
        }
    }

    if let Some(proj) = project {
        let mut chain: Vec<&Path> = proj.ancestors().take(MAX_ANCESTORS).collect();
        chain.reverse();
        for dir in chain {
            for name in NAMES {
                push(ContextScope::Project, dir.join(name));
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "iqpi-ctx-test-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn discovers_global_and_project_ancestors_in_order() {
        let root = TestDir::new();
        let agent = root.path().join("agent");
        let parent = root.path().join("mono");
        let proj = parent.join("app");
        fs::create_dir_all(&agent).unwrap();
        fs::create_dir_all(&proj).unwrap();

        fs::write(agent.join("AGENTS.md"), "# global").unwrap();
        fs::write(parent.join("CLAUDE.md"), "# root").unwrap();
        fs::write(proj.join("AGENTS.md"), "# project").unwrap();

        let files = discover(Some(&agent), Some(&proj));
        assert_eq!(files.len(), 3);
        assert_eq!(files[0].scope, ContextScope::Global);
        assert_eq!(files[0].path, agent.join("AGENTS.md"));
        assert_eq!(files[1].scope, ContextScope::Project);
        assert_eq!(files[1].path, parent.join("CLAUDE.md"));
        assert_eq!(files[2].scope, ContextScope::Project);
        assert_eq!(files[2].path, proj.join("AGENTS.md"));

        // Passing same folder as agent and project deduplicates.
        let dedup = discover(Some(&proj), Some(&proj));
        assert_eq!(dedup.len(), 2);
    }
}
