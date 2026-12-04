//! 把 Winc 的 `Rope` 文本模型适配成 `vimcore` 的缓冲区接口。
//!
//! `vimcore` 全程使用 UTF-8 字节偏移，Winc 的文本工具使用字符偏移；两者的换算集中在
//! [`Buffer`] 内，避免偏移口径散落到调用方。

use std::ops::Range;

use ropey::Rope;
use vimcore::{VimBuffer, VimBufferMut};

/// 以 `Rope` 为存储的缓冲区，位置为 UTF-8 字节偏移。
#[derive(Debug, Default, Clone)]
pub struct Buffer {
    /// 文本。
    rope: Rope,
}

impl Buffer {
    /// 以 `text` 创建缓冲区。
    pub fn new(text: &str) -> Self {
        Self {
            rope: Rope::from_str(text),
        }
    }

    /// 返回底层文本。
    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    /// 取出底层文本。
    pub fn into_rope(self) -> Rope {
        self.rope
    }

    /// 把字节位置夹到文本范围内，并对齐到所在字符的起点。
    fn floor(&self, offset: usize) -> usize {
        let offset = offset.min(self.rope.len_bytes());
        self.rope.char_to_byte(self.rope.byte_to_char(offset))
    }

    /// 把字节区间转成字符区间，两端都对到字符起点；反向区间收敛为空区间。
    fn chars(&self, range: Range<usize>) -> Range<usize> {
        let start = self.rope.byte_to_char(self.floor(range.start));
        let end = self.rope.byte_to_char(self.floor(range.end));
        start..end.max(start)
    }
}

impl VimBuffer for Buffer {
    fn len(&self) -> usize {
        self.rope.len_bytes()
    }

    fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    fn char_at(&self, offset: usize) -> Option<char> {
        if offset >= self.rope.len_bytes() || self.floor(offset) != offset {
            return None;
        }
        self.rope.get_char(self.rope.byte_to_char(offset))
    }

    fn prev_char_offset(&self, offset: usize) -> Option<usize> {
        if offset == 0 || offset > self.rope.len_bytes() || self.floor(offset) != offset {
            return None;
        }
        let chars = self.rope.byte_to_char(offset);
        chars
            .checked_sub(1)
            .map(|index| self.rope.char_to_byte(index))
    }

    fn line_range(&self, line: usize) -> Range<usize> {
        let lines = self.rope.len_lines();
        if line >= lines {
            let end = self.rope.len_bytes();
            return end..end;
        }
        let start = self.rope.line_to_char(line);
        let end = if line + 1 < lines {
            self.rope.line_to_char(line + 1)
        } else {
            self.rope.len_chars()
        };
        self.rope.char_to_byte(start)..self.rope.char_to_byte(end)
    }

    fn offset_to_line(&self, offset: usize) -> usize {
        let chars = self.rope.byte_to_char(offset.min(self.rope.len_bytes()));
        self.rope.char_to_line(chars)
    }

    fn slice(&self, range: Range<usize>) -> String {
        self.rope.slice(self.chars(range)).to_string()
    }
}

impl VimBufferMut for Buffer {
    fn insert_text(&mut self, offset: usize, text: &str) -> bool {
        let at = self.rope.byte_to_char(self.floor(offset));
        self.rope.insert(at, text);
        true
    }

    fn delete_range(&mut self, range: Range<usize>) -> bool {
        let chars = self.chars(range);
        if chars.start < chars.end {
            self.rope.remove(chars);
        }
        true
    }

    fn replace_range(&mut self, range: Range<usize>, text: &str) -> bool {
        let chars = self.chars(range);
        if chars.start < chars.end {
            self.rope.remove(chars.clone());
        }
        if !text.is_empty() {
            self.rope.insert(chars.start, text);
        }
        true
    }
}
