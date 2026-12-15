//! [INPUT]: 用户选择的文件和文件夹、文件大小与修改时间。
//! [OUTPUT]: 生成去重且有上限的壁纸索引，选择下一张。
//! [POS]: 后台执行磁盘访问，不依赖窗口或 GPU。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::{MAX_FILE_BYTES, MAX_IMAGES};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WallpaperFolder {
    pub path: PathBuf,
    pub name: String,
    pub count: usize,
    pub missing: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WallpaperItem {
    pub path: PathBuf,
    pub name: String,
    /// Owning folder path if discovered from a connected folder; `None` for
    /// directly referenced individual files.
    pub folder: Option<PathBuf>,
    size: u64,
    modified: Option<SystemTime>,
}

pub(super) fn is_supported_image_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp"
            )
        })
}

fn valid_file(meta: &fs::Metadata) -> bool {
    meta.is_file() && (1..=MAX_FILE_BYTES).contains(&meta.len())
}

fn stem_name(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

pub(super) fn resolve(paths: Vec<PathBuf>, directories: bool) -> Vec<PathBuf> {
    paths
        .into_iter()
        .filter_map(|p| crate::platform::canonical(&p).ok())
        .filter(|p| {
            if directories {
                p.is_dir()
            } else {
                is_supported_image_extension(p) && fs::metadata(p).is_ok_and(|m| valid_file(&m))
            }
        })
        .collect()
}

#[derive(Default, PartialEq, Eq)]
pub(super) struct Library {
    pub(super) folders: Vec<WallpaperFolder>,
    pub(super) items: Vec<WallpaperItem>,
}

impl Library {
    pub(super) fn scan(direct: &[PathBuf], folders: &[PathBuf]) -> Self {
        let mut result = Self::default();
        let mut seen = HashSet::new();
        for path in direct.iter().take(MAX_IMAGES) {
            if is_supported_image_extension(path)
                && let Ok(meta) = fs::metadata(path)
                && valid_file(&meta)
                && seen.insert(path.clone())
            {
                result.items.push(WallpaperItem {
                    name: stem_name(path),
                    path: path.clone(),
                    folder: None,
                    size: meta.len(),
                    modified: meta.modified().ok(),
                });
            }
        }
        for folder in folders {
            let name = folder
                .file_name()
                .unwrap_or(folder.as_os_str())
                .to_string_lossy()
                .into_owned();
            let remaining = MAX_IMAGES - result.items.len();
            let entries = fs::read_dir(folder);
            let missing = entries.is_err();
            // 保留路径排序最前的余量。超大目录不会在内存里创建完整候选列表。
            let mut candidates = BTreeMap::new();
            if remaining > 0
                && let Ok(entries) = entries
            {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !is_supported_image_extension(&path)
                        || seen.contains(&path)
                        || (candidates.len() == remaining
                            && candidates
                                .last_key_value()
                                .is_some_and(|(last, _)| last <= &path))
                    {
                        continue;
                    }
                    if let Ok(meta) = entry.metadata()
                        && valid_file(&meta)
                    {
                        candidates.insert(path, (meta.len(), meta.modified().ok()));
                        if candidates.len() > remaining {
                            candidates.pop_last();
                        }
                    }
                }
            }
            result.folders.push(WallpaperFolder {
                path: folder.clone(),
                name,
                count: candidates.len(),
                missing,
            });
            for (path, (size, modified)) in candidates {
                seen.insert(path.clone());
                result.items.push(WallpaperItem {
                    name: stem_name(&path),
                    path,
                    folder: Some(folder.clone()),
                    size,
                    modified,
                });
            }
        }
        result
    }

    pub(super) fn find(&self, path: &Path) -> Option<&WallpaperItem> {
        self.items.iter().find(|item| item.path == path)
    }

    pub(super) fn selection(&self, current: Option<&Path>, direct: &[PathBuf]) -> Option<PathBuf> {
        // 外置磁盘暂时断开时保留选择。显式移除来源后才清空空图库的选图。
        if self.items.is_empty()
            && let Some(path) = current
            && (direct.iter().any(|item| item == path)
                || self
                    .folders
                    .iter()
                    .any(|folder| folder.missing && path.parent() == Some(folder.path.as_path())))
        {
            return Some(path.to_path_buf());
        }
        current
            .and_then(|path| self.find(path))
            .or_else(|| self.items.first())
            .map(|i| i.path.clone())
    }

    pub(super) fn next(
        &self,
        current: Option<&Path>,
        failed: &HashSet<PathBuf>,
    ) -> Option<PathBuf> {
        let start = current
            .and_then(|p| self.items.iter().position(|i| i.path == p))
            .map_or(0, |i| i + 1);
        self.items
            .iter()
            .cycle()
            .skip(start)
            .take(self.items.len())
            .find(|i| Some(i.path.as_path()) != current && !failed.contains(&i.path))
            .map(|i| i.path.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disconnected_source_keeps_the_selection_until_explicit_removal() {
        let drive = std::env::temp_dir().join(format!("iqpi-absent-{}", std::process::id()));
        let selected = drive.join("chosen.png");
        let offline = Library::scan(&[], std::slice::from_ref(&drive));
        assert_eq!(
            offline.selection(Some(&selected), &[]).as_ref(),
            Some(&selected)
        );
        let empty = Library::default();
        assert_eq!(
            empty
                .selection(Some(&selected), std::slice::from_ref(&selected))
                .as_ref(),
            Some(&selected)
        );
        assert_eq!(empty.selection(Some(&selected), &[]), None);
    }

    #[test]
    fn scanner_deduplicates_skips_invalid_files_and_reconciles_selection() {
        let dir = std::env::temp_dir().join(format!("iqpi-library-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.PNG");
        let b = dir.join("b.webp");
        let c = dir.join("c.jpg");
        for path in [&a, &b, &c] {
            fs::write(path, [0]).unwrap();
        }
        let empty = dir.join("empty.jpg");
        fs::write(&empty, []).unwrap();
        let invalid = dir.join("other.txt");
        fs::write(&invalid, b"text").unwrap();
        let dirs = [dir.clone(), dir.join("absent")];
        let list = Library::scan(&[c.clone(), c.clone()], &dirs);
        assert_eq!(list.items.len(), 3);
        assert_eq!(list.folders[0].count, 2);
        assert!(list.folders[1].missing);
        assert_eq!(list.items[0].path, c);
        assert_eq!(list.items[1].path, a);
        assert_eq!(list.next(Some(&b), &HashSet::new()), Some(c.clone()));
        let failed = HashSet::from([c.clone()]);
        assert_eq!(list.next(Some(&b), &failed), Some(a.clone()));
        fs::remove_file(&c).unwrap();
        let refreshed = Library::scan(&[], &dirs);
        assert_eq!(refreshed.selection(Some(&c), &[]), Some(a.clone()));
        assert_eq!(refreshed.selection(Some(&b), &[]), Some(b.clone()));
        assert!(Library::default().selection(Some(&a), &[]).is_none());
        for path in [a, b, empty, invalid] {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }
}
