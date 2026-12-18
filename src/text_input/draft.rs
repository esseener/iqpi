//! [INPUT]: 用户插入的附件、编辑区间和输入框选区。
//! [OUTPUT]: 维护附件的实际区间。草稿、撤销和失败重试共用同一份图片数据。
//! [POS]: 只发送仍在草稿里的图片。普通文本即使和标签同名也不会绑定附件。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use super::*;
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct Chip {
    pub range: Range<usize>,
    pub file: Attachment,
}

#[derive(Clone, Default)]
pub(crate) struct Draft {
    pub content: SharedString,
    pub(super) selection: Range<usize>,
    pub(super) attachments: Vec<Chip>,
}

impl Draft {
    pub(crate) fn is_empty(&self) -> bool {
        self.content.is_empty() && self.attachments.is_empty()
    }
}

impl From<String> for Draft {
    fn from(text: String) -> Self {
        let end = text.len();
        Self {
            content: text.into(),
            selection: end..end,
            ..Self::default()
        }
    }
}

impl From<&str> for Draft {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

fn shift_chips(chips: &mut Vec<Chip>, range: Range<usize>, inserted: usize) {
    chips.retain_mut(|chip| {
        if chip.range.end <= range.start {
            return true;
        }
        if chip.range.start < range.end {
            return false;
        }
        chip.range.start = chip.range.start - range.len() + inserted;
        chip.range.end = chip.range.end - range.len() + inserted;
        true
    });
}

fn strip_attachments(content: &str, attachments: &[Chip]) -> (String, bool) {
    let mut text = content.to_owned();
    let mut image = false;
    for chip in attachments.iter().rev() {
        match &chip.file.kind {
            AttachmentKind::File(path) => {
                text.replace_range(chip.range.clone(), &path.to_string_lossy())
            }
            AttachmentKind::Image(_) => {
                image = true;
                text.replace_range(chip.range.clone(), "");
            }
        }
    }
    (text, image)
}

fn prompt(content: &str, attachments: &[Chip]) -> String {
    let (text, image) = strip_attachments(content, attachments);
    // 单独发图也给 Pi 留一条非空文本，避免部分提供方忽略没有文字的消息。
    if image && text.trim().is_empty() {
        format!("[{}]", t!("attachment-image-label"))
    } else {
        text
    }
}

impl TextInput {
    // 连续编辑共用同一个 Arc。只按不同原图计费，限制撤销历史保留的图片总量。
    pub(super) fn trim_image_history(&mut self) {
        if self.attachments.is_empty() {
            return;
        }
        let mut seen = std::collections::HashSet::new();
        let mut bytes = 0;
        for (index, draft) in self.undo_stack.iter().enumerate().rev() {
            for chip in &draft.attachments {
                if let AttachmentKind::Image(image) = &chip.file.kind
                    && seen.insert(Arc::as_ptr(image))
                {
                    bytes += image.bytes.len();
                }
            }
            if bytes > crate::attachments::BATCH_LIMIT * 2 {
                self.undo_stack.drain(..=index);
                break;
            }
        }
    }

    pub(crate) fn draft(&self) -> Draft {
        Draft {
            content: self.content.clone(),
            selection: self.selected_range.clone(),
            attachments: self.attachments.clone(),
        }
    }

    pub(crate) fn restore_draft(&mut self, draft: Draft, cx: &mut Context<Self>) {
        self.record_undo(EditKind::Other);
        self.restore(draft, cx);
    }

    pub(super) fn move_chips(&mut self, range: Range<usize>, inserted: usize) {
        if !self.attachments.is_empty() {
            self.hovered_chip = None;
            self.chip_bounds.clear();
            shift_chips(&mut self.attachments, range, inserted);
        }
    }

    pub(super) fn chips(&self) -> Vec<(Range<usize>, usize)> {
        self.attachments
            .iter()
            .enumerate()
            .map(|(i, chip)| (chip.range.clone(), i))
            .collect()
    }

    pub fn submit_text(&self) -> String {
        prompt(&self.content, &self.attachments)
    }

    pub(crate) fn submit_text_raw(&self) -> String {
        strip_attachments(&self.content, &self.attachments).0
    }

    pub(crate) fn images(&self) -> impl Iterator<Item = &Arc<gpui::Image>> {
        self.attachments
            .iter()
            .filter_map(|chip| match &chip.file.kind {
                AttachmentKind::Image(image) => Some(image),
                AttachmentKind::File(_) => None,
            })
    }

    pub(crate) fn attach_batch(&mut self, files: Vec<Attachment>, cx: &mut Context<Self>) -> bool {
        let kept: usize = self
            .attachments
            .iter()
            .filter(|chip| {
                chip.range.end <= self.selected_range.start
                    || chip.range.start >= self.selected_range.end
            })
            .map(|chip| chip.file.image_bytes())
            .sum();
        if kept + files.iter().map(Attachment::image_bytes).sum::<usize>()
            > crate::attachments::BATCH_LIMIT
        {
            return false;
        }
        for file in files {
            self.attach_prepared(file, cx);
        }
        true
    }

    pub fn attach_prepared(&mut self, mut file: Attachment, cx: &mut Context<Self>) {
        let base = file.label.replace(['[', ']'], "");
        file.label = base.clone();
        let mut n = 2;
        while self.content.contains(&file.token()) {
            file.label = format!("{base} ({n})");
            n += 1;
        }
        let token = file.token();
        let range = self.selected_range.clone();
        let leading = self.content[..range.start]
            .chars()
            .next_back()
            .is_some_and(|c| !c.is_whitespace());
        let trailing = self.content[range.end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_whitespace());
        let start = range.start + usize::from(leading);
        let text = format!(
            "{}{token}{}",
            if leading { " " } else { "" },
            if trailing { " " } else { "" }
        );
        self.record_undo(EditKind::Other);
        self.replace(range, &text);
        let position = self
            .attachments
            .partition_point(|chip| chip.range.start < start);
        self.attachments.insert(
            position,
            Chip {
                range: start..start + token.len(),
                file,
            },
        );
        self.goal_x = None;
        self.plugin_insertion = None;
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(start: usize) -> Chip {
        Chip {
            range: start..start + 3,
            file: Attachment {
                label: "A".into(),
                kind: AttachmentKind::Image(Arc::new(gpui::Image::empty())),
            },
        }
    }

    #[test]
    fn typed_labels_never_restore_removed_images() {
        let mut chips = vec![picture(0)];
        shift_chips(&mut chips, 0..0, 3);
        assert_eq!(chips[0].range, 3..6);
        assert_eq!(prompt("[A][A] 说明", &chips), "[A] 说明");
        shift_chips(&mut chips, 3..6, 3);
        assert!(chips.is_empty());
        assert_eq!(prompt("[A][A] 说明", &chips), "[A][A] 说明");
    }

    #[test]
    fn removing_one_image_moves_the_next_without_changing_its_identity() {
        let mut chips = vec![picture(0), picture(4)];
        shift_chips(&mut chips, 0..4, "看".len());
        assert_eq!(chips.len(), 1);
        assert_eq!(prompt("看[A]", &chips), "看");
        assert_eq!(prompt("[A]", &[picture(0)]), "[Image]");
    }
}
