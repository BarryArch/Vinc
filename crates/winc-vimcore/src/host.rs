//! `vimcore` 要求宿主提供的副作用：视口、剪贴板、搜索高亮与撤销。
//!
//! Phase A 只实现与 `vimcore` 验收测试（TCK）相容的最小语义；接入 Winc 应用时由
//! `winc-app` 用真实文档、选区与系统剪贴板替换。

use std::ops::Range;

use vimcore::VimHost;

/// `vimcore` 宿主副作用的最简实现。
#[derive(Debug, Clone)]
pub struct Host {
    /// 当前可见的行，含首尾。
    pub viewport: (usize, usize),
    /// 系统剪贴板中的文本。
    pub clipboard: Option<String>,
    /// 搜索命中的字节区间。
    pub highlights: Vec<Range<usize>>,
    /// 光标所在的搜索结果。
    pub current_highlight: Option<Range<usize>>,
    /// 最近滚动到的行，按调用顺序排列。
    pub scrolled_to: Vec<usize>,
    /// 状态栏消息。
    pub messages: Vec<String>,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            viewport: (0, 24),
            clipboard: None,
            highlights: Vec::new(),
            current_highlight: None,
            scrolled_to: Vec::new(),
            messages: Vec::new(),
        }
    }
}

impl VimHost for Host {
    fn viewport(&self) -> (usize, usize) {
        self.viewport
    }

    fn scroll_to_line(&mut self, line: usize) {
        self.scrolled_to.push(line);
    }

    fn clipboard_write(&mut self, text: &str) {
        self.clipboard = Some(text.to_owned());
    }

    fn clipboard_read(&self) -> Option<String> {
        self.clipboard.clone()
    }

    fn set_search_highlights(&mut self, matches: &[Range<usize>], current: Option<Range<usize>>) {
        self.highlights = matches.to_vec();
        self.current_highlight = current;
    }

    fn begin_undo_group(&mut self, _id: u64, _cursor_offset: usize) {}

    fn undo(&mut self) -> Option<usize> {
        None
    }

    fn redo(&mut self) -> Option<usize> {
        None
    }

    fn status_message(&mut self, message: &str) {
        self.messages.push(message.to_owned());
    }
}
