//! 把 `winc-editor` 的 [`Document`] 适配成 `vimcore` 的缓冲区接口。
//!
//! `vimcore` 使用 UTF-8 字节偏移，Winc 的文档使用字符位置；换算集中在 [`DocBuffer`] 内。
//! 编辑都经过 [`Document::apply_changes`]，因此仍进入 Winc 的撤销历史。
//!
//! 目前只支持整段读入内存的普通文档（[`Content::Rope`](winc_editor::document::Content)）；
//! 原文留在磁盘上的大文件需要额外的“字节 → 字符”索引，见 Phase B 的后续工作。

use std::ops::Range;

use ropey::Rope;
use vimcore::{VimBuffer, VimBufferMut};
use winc_core::{Change, Lines};
use winc_editor::Document;

/// 一个文档的 `vimcore` 缓冲区视图。
pub(crate) struct DocBuffer<'a> {
    /// 被适配的文档。
    doc: &'a mut Document,
}

impl<'a> DocBuffer<'a> {
    /// 为 `doc` 创建缓冲区视图；文档不是整段读入内存时返回 `None`。
    pub(crate) fn new(doc: &'a mut Document) -> Option<Self> {
        doc.text().rope()?;
        Some(Self { doc })
    }

    /// 返回底层 `Rope`。构造时已确认存在。
    fn rope(&self) -> &Rope {
        self.doc
            .text()
            .rope()
            .expect("DocBuffer 只在文档含 Rope 时创建")
    }

    /// 把字节位置夹到文本范围内，并对齐到所在字符的起点。
    fn floor(&self, offset: usize) -> usize {
        let offset = offset.min(self.rope().len_bytes());
        self.rope().char_to_byte(self.rope().byte_to_char(offset))
    }

    /// 把字节区间转成字符区间，两端都对到字符起点；反向区间收敛为空区间。
    fn chars(&self, range: Range<usize>) -> Range<usize> {
        let start = self.rope().byte_to_char(self.floor(range.start));
        let end = self.rope().byte_to_char(self.floor(range.end));
        start..end.max(start)
    }

    /// 在字符区间 `chars` 上应用一处修改。
    fn change(&mut self, chars: Range<usize>, inserted: String) -> bool {
        let removed = self.doc.text().substring(chars.start, chars.end);
        let after = chars.start + inserted.chars().count();
        let change = Change {
            start: chars.start,
            removed,
            inserted,
        };
        self.doc.apply_changes(vec![change], chars.start, after)
    }
}

impl VimBuffer for DocBuffer<'_> {
    fn len(&self) -> usize {
        self.rope().len_bytes()
    }

    fn line_count(&self) -> usize {
        self.rope().len_lines()
    }

    fn char_at(&self, offset: usize) -> Option<char> {
        if offset >= self.rope().len_bytes() || self.floor(offset) != offset {
            return None;
        }
        self.rope().get_char(self.rope().byte_to_char(offset))
    }

    fn prev_char_offset(&self, offset: usize) -> Option<usize> {
        if offset == 0 || offset > self.rope().len_bytes() || self.floor(offset) != offset {
            return None;
        }
        let chars = self.rope().byte_to_char(offset);
        chars
            .checked_sub(1)
            .map(|index| self.rope().char_to_byte(index))
    }

    fn line_range(&self, line: usize) -> Range<usize> {
        let rope = self.rope();
        let lines = rope.len_lines();
        if line >= lines {
            let end = rope.len_bytes();
            return end..end;
        }
        let start = rope.line_to_char(line);
        let end = if line + 1 < lines {
            rope.line_to_char(line + 1)
        } else {
            rope.len_chars()
        };
        rope.char_to_byte(start)..rope.char_to_byte(end)
    }

    fn offset_to_line(&self, offset: usize) -> usize {
        let rope = self.rope();
        let chars = rope.byte_to_char(offset.min(rope.len_bytes()));
        rope.char_to_line(chars)
    }

    fn slice(&self, range: Range<usize>) -> String {
        let chars = self.chars(range);
        self.rope().slice(chars).to_string()
    }
}

impl VimBufferMut for DocBuffer<'_> {
    fn insert_text(&mut self, offset: usize, text: &str) -> bool {
        let start = self.rope().byte_to_char(self.floor(offset));
        self.change(start..start, text.to_owned())
    }

    fn delete_range(&mut self, range: Range<usize>) -> bool {
        let chars = self.chars(range);
        self.change(chars, String::new())
    }

    fn replace_range(&mut self, range: Range<usize>, text: &str) -> bool {
        let chars = self.chars(range);
        self.change(chars, text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use vimcore::{VimBuffer, VimBufferMut};
    use winc_core::Lines;
    use winc_editor::{Command, Document, DocumentId};

    use super::DocBuffer;

    /// 返回文档的全部文本。
    fn text(doc: &Document) -> String {
        let text = doc.text();
        text.substring(0, text.end_pos())
    }

    #[test]
    fn byte_offsets_follow_multibyte_text() {
        let mut doc = Document::from_text(DocumentId(0), "a中b\nc");
        let buffer = DocBuffer::new(&mut doc).unwrap();
        assert_eq!(buffer.len(), "a中b\nc".len());
        assert_eq!(buffer.line_count(), 2);
        assert_eq!(buffer.char_at(1), Some('中'));
        // 多字节字符中间不是字符边界。
        assert_eq!(buffer.char_at(2), None);
        assert_eq!(buffer.prev_char_offset(1 + '中'.len_utf8()), Some(1));
        assert_eq!(buffer.slice(buffer.line_range(0)), "a中b\n");
    }

    #[test]
    fn edits_go_through_the_document_history() {
        let mut doc = Document::from_text(DocumentId(0), "abc");
        {
            let mut buffer = DocBuffer::new(&mut doc).unwrap();
            assert!(buffer.insert_text(1, "中"));
            assert!(buffer.replace_range(1..1 + '中'.len_utf8(), "X"));
        }
        assert_eq!(text(&doc), "aXbc");

        doc.execute(Command::Undo, 24, 4);
        assert_eq!(text(&doc), "a中bc");
        doc.execute(Command::Undo, 24, 4);
        assert_eq!(text(&doc), "abc");
    }
}
