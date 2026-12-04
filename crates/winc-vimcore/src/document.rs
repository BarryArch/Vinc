//! 共享文档：同一份 [`Document`] 同时作为 `vimcore` 的缓冲区与宿主撤销后端。
//!
//! `vimcore` 的 `Ctx` 需要同时得到 `&mut buffer` 与 `&mut host`，而 Winc 的文档只有一个
//! 拥有者。这里用 [`Rc<RefCell<Document>>`](SharedDocument) 让两侧访问同一份文档：缓冲区每次
//! 调用只短暂借用，宿主的撤销/重做也从同一份文档进入 Winc 的历史。
//!
//! 只支持整段读入内存的普通文档；原文留在磁盘上的大文件需要额外的字节↔字符索引。

use std::cell::{Ref, RefCell};
use std::ops::Range;
use std::rc::Rc;

use ropey::Rope;
use vimcore::ex::{ExHandler, ExInvocation};
use vimcore::{Ctx, Key, KeyResult, Mode, VimBuffer, VimBufferMut, VimHost, VimState};
use winc_core::{Change, Lines};
use winc_editor::{Command, Document};

/// 缓冲区与宿主共享的文档。
pub type SharedDocument = Rc<RefCell<Document>>;

/// 视图与编辑参数。
#[derive(Debug, Clone, Copy)]
pub struct View {
    /// 当前可见的第一行。
    pub first_line: usize,
    /// 当前可见的最后一行（含）。
    pub last_line: usize,
    /// 翻页时移动的行数。
    pub page_lines: usize,
    /// 制表符宽度。
    pub tab_width: usize,
}

impl Default for View {
    fn default() -> Self {
        Self {
            first_line: 0,
            last_line: 24,
            page_lines: 24,
            tab_width: 4,
        }
    }
}

/// 以共享文档为存储的缓冲区，位置为 UTF-8 字节偏移。
pub struct Buffer {
    /// 共享的文档。
    doc: SharedDocument,
}

impl Buffer {
    /// 为共享文档 `doc` 创建缓冲区。
    pub fn new(doc: SharedDocument) -> Self {
        Self { doc }
    }

    /// 返回文本；文档不是普通 `Rope` 时为 `None`。
    fn rope(&self) -> Option<Ref<'_, Rope>> {
        Ref::filter_map(self.doc.borrow(), |doc| doc.text().rope()).ok()
    }

    /// 把字节位置夹到文本范围内，并对齐到所在字符的起点。
    fn floor(rope: &Rope, offset: usize) -> usize {
        let offset = offset.min(rope.len_bytes());
        rope.char_to_byte(rope.byte_to_char(offset))
    }

    /// 把字节区间转成字符区间，两端都对到字符起点；反向区间收敛为空区间。
    fn chars(rope: &Rope, range: Range<usize>) -> Range<usize> {
        let start = rope.byte_to_char(Self::floor(rope, range.start));
        let end = rope.byte_to_char(Self::floor(rope, range.end));
        start..end.max(start)
    }

    /// 在字符区间上应用一处修改，进入 Winc 的撤销历史。
    fn change(&mut self, chars: Range<usize>, inserted: String) -> bool {
        let mut doc = self.doc.borrow_mut();
        let removed = doc.text().substring(chars.start, chars.end);
        let after = chars.start + inserted.chars().count();
        doc.apply_changes(
            vec![Change {
                start: chars.start,
                removed,
                inserted,
            }],
            chars.start,
            after,
        )
    }
}

impl VimBuffer for Buffer {
    fn len(&self) -> usize {
        self.rope().map_or(0, |rope| rope.len_bytes())
    }

    fn line_count(&self) -> usize {
        self.rope().map_or(1, |rope| rope.len_lines())
    }

    fn char_at(&self, offset: usize) -> Option<char> {
        let rope = self.rope()?;
        if offset >= rope.len_bytes() || Self::floor(&rope, offset) != offset {
            return None;
        }
        rope.get_char(rope.byte_to_char(offset))
    }

    fn prev_char_offset(&self, offset: usize) -> Option<usize> {
        let rope = self.rope()?;
        if offset == 0 || offset > rope.len_bytes() || Self::floor(&rope, offset) != offset {
            return None;
        }
        let chars = rope.byte_to_char(offset);
        chars.checked_sub(1).map(|index| rope.char_to_byte(index))
    }

    fn line_range(&self, line: usize) -> Range<usize> {
        let Some(rope) = self.rope() else {
            return 0..0;
        };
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
        let Some(rope) = self.rope() else {
            return 0;
        };
        rope.char_to_line(rope.byte_to_char(offset.min(rope.len_bytes())))
    }

    fn slice(&self, range: Range<usize>) -> String {
        let Some(rope) = self.rope() else {
            return String::new();
        };
        rope.slice(Self::chars(&rope, range)).to_string()
    }
}

impl VimBufferMut for Buffer {
    fn insert_text(&mut self, offset: usize, text: &str) -> bool {
        let start = self
            .rope()
            .map_or(offset, |rope| rope.byte_to_char(Self::floor(&rope, offset)));
        self.change(start..start, text.to_owned())
    }

    fn delete_range(&mut self, range: Range<usize>) -> bool {
        let Some(rope) = self.rope() else {
            return false;
        };
        let chars = Self::chars(&rope, range);
        drop(rope);
        self.change(chars, String::new())
    }

    fn replace_range(&mut self, range: Range<usize>, text: &str) -> bool {
        let Some(rope) = self.rope() else {
            return false;
        };
        let chars = Self::chars(&rope, range);
        drop(rope);
        self.change(chars, text.to_owned())
    }
}

/// 以共享文档为撤销后端的宿主。
pub struct Host {
    /// 共享的文档。
    doc: SharedDocument,
    /// 视口与编辑参数。
    view: View,
    /// 系统剪贴板中的文本。
    pub clipboard: Option<String>,
    /// 搜索命中的字节区间。
    pub highlights: Vec<Range<usize>>,
    /// 光标所在的搜索结果。
    pub current_highlight: Option<Range<usize>>,
    /// 最近滚动到的行。
    pub scrolled_to: Vec<usize>,
    /// 状态栏消息。
    pub messages: Vec<String>,
    /// 请求应用执行的动作。
    actions: Vec<HostAction>,
}

impl Host {
    /// 为共享文档 `doc` 创建宿主。
    pub fn new(doc: SharedDocument, view: View) -> Self {
        Self {
            doc,
            view,
            clipboard: None,
            highlights: Vec::new(),
            current_highlight: None,
            scrolled_to: Vec::new(),
            messages: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// 返回宿主使用的视图参数。
    pub fn view(&self) -> View {
        self.view
    }

    /// 执行一次撤销或重做，返回恢复到的光标字节位置。
    fn travel(&mut self, command: Command) -> Option<usize> {
        let mut doc = self.doc.borrow_mut();
        let revision = doc.revision;
        doc.execute(command, self.view.page_lines, self.view.tab_width);
        if doc.revision == revision {
            return None;
        }
        let head = doc.selection.head;
        let rope = doc.text().rope()?;
        Some(rope.char_to_byte(head.min(rope.len_chars())))
    }
}

impl VimHost for Host {
    fn viewport(&self) -> (usize, usize) {
        (self.view.first_line, self.view.last_line)
    }

    fn scroll_to_line(&mut self, line: usize) {
        self.scrolled_to.push(line);
        let height = self.view.last_line.saturating_sub(self.view.first_line);
        if line < self.view.first_line {
            self.view.first_line = line;
            self.view.last_line = line + height;
        } else if line > self.view.last_line {
            self.view.last_line = line;
            self.view.first_line = line.saturating_sub(height);
        }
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

    fn begin_undo_group(&mut self, _id: u64, _cursor_offset: usize) {
        self.doc.borrow_mut().begin_undo_group();
    }

    fn end_undo_group(&mut self, _id: u64, _cursor_offset: usize) {
        self.doc.borrow_mut().end_undo_group();
    }

    fn undo(&mut self) -> Option<usize> {
        self.travel(Command::Undo)
    }

    fn redo(&mut self) -> Option<usize> {
        self.travel(Command::Redo)
    }

    fn save(&mut self) {
        self.actions.push(HostAction::Save);
    }

    fn request_close(&mut self) {
        self.actions.push(HostAction::Close { forced: false });
    }

    fn request_close_forced(&mut self, forced: bool) {
        self.actions.push(HostAction::Close { forced });
    }

    fn cycle_buffer(&mut self, forward: bool) -> bool {
        self.actions.push(HostAction::CycleBuffer { forward });
        true
    }

    fn first_buffer(&mut self) -> bool {
        self.actions.push(HostAction::FirstBuffer);
        true
    }

    fn last_buffer(&mut self) -> bool {
        self.actions.push(HostAction::LastBuffer);
        true
    }

    fn dispatch_host_action_hinted(&mut self, id: &str, _strict: bool) {
        self.actions
            .push(HostAction::Dispatch { id: id.to_owned() });
    }

    fn status_message(&mut self, message: &str) {
        self.messages.push(message.to_owned());
    }
}

/// 引擎请求宿主执行的动作；由应用在按键处理之后执行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostAction {
    /// `:w`：保存当前文档。
    Save,
    /// `:q` / `:q!`：关闭当前文档；`forced` 为真时不询问未保存的修改。
    Close {
        /// 是否强制关闭。
        forced: bool,
    },
    /// `:bnext` / `:bprevious`：切换到下一个或上一个文档。
    CycleBuffer {
        /// 是否为向后切换。
        forward: bool,
    },
    /// `:bfirst`：切换到第一个文档。
    FirstBuffer,
    /// `:blast`：切换到最后一个文档。
    LastBuffer,
    /// `:action <id>`：交给应用执行的命令。
    Dispatch {
        /// 命令标识。
        id: String,
    },
}

/// 命令行输入条的只读视图。
#[derive(Debug, Clone, Copy)]
pub struct CmdlineView<'a> {
    /// 提示符：`:`、`/`、`?`、`=` 或 `!`。
    pub prompt: char,
    /// 已输入的文字。
    pub text: &'a str,
    /// 光标在文字中的字节位置。
    pub cursor: usize,
}

/// 注册需要应用执行的 Ex 命令；参数通过 [`HostAction::Dispatch`] 转交应用。
fn register_app_commands(vim: &mut VimState) {
    fn dispatch(name: &'static str) -> ExHandler {
        Rc::new(
            move |_vim: &mut VimState, ctx: &mut Ctx<'_>, invocation: &ExInvocation| -> bool {
                let id = if invocation.arg.is_empty() {
                    name.to_owned()
                } else {
                    format!("{name} {}", invocation.arg)
                };
                ctx.host.dispatch_host_action_hinted(&id, false);
                true
            },
        )
    }
    vim.register_ex("e", &["edit"], None, dispatch("edit"));
    vim.register_ex("b", &["buffer"], None, dispatch("buffer"));
}

/// 直接以 [`Document`] 驱动一个 `vimcore` 引擎。
///
/// 每次按键都把文档临时移入共享文档再取回（见 [`with_shared`]），调用方不需要自己管理
/// `Rc<RefCell<Document>>` 的生命周期。
pub struct Engine {
    /// 引擎状态。
    vim: VimState,
    /// 视口与编辑参数。
    view: View,
    /// 请求应用执行、尚未取走的动作。
    actions: Vec<HostAction>,
    /// 系统剪贴板的镜像。
    clipboard: Option<String>,
    /// 最近的搜索命中，字节区间。
    highlights: Vec<Range<usize>>,
    /// 光标所在的搜索结果。
    current_highlight: Option<Range<usize>>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(View::default())
    }
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Engine")
            .field("mode", &self.vim.mode())
            .field("view", &self.view)
            .finish()
    }
}

impl Engine {
    /// 以 `view` 创建引擎。
    pub fn new(view: View) -> Self {
        let mut vim = VimState::new();
        register_app_commands(&mut vim);
        Self {
            vim,
            view,
            actions: Vec::new(),
            clipboard: None,
            highlights: Vec::new(),
            current_highlight: None,
        }
    }

    /// 设置视口与编辑参数；下一次按键时生效。
    pub fn set_view(&mut self, view: View) {
        self.view = view;
    }

    /// 设置系统剪贴板的镜像；下一次按键时生效。
    pub fn set_clipboard(&mut self, text: Option<String>) {
        self.clipboard = text;
    }

    /// 返回引擎看到的系统剪贴板内容。
    pub fn clipboard(&self) -> Option<String> {
        self.clipboard.clone()
    }

    /// 返回最近的搜索命中，字节区间。
    pub fn highlights(&self) -> &[Range<usize>] {
        &self.highlights
    }

    /// 返回光标所在的搜索结果。
    pub fn current_highlight(&self) -> Option<Range<usize>> {
        self.current_highlight.clone()
    }

    /// 取走引擎请求应用执行的动作。
    pub fn take_actions(&mut self) -> Vec<HostAction> {
        std::mem::take(&mut self.actions)
    }

    /// 在文档隧道中运行 `f`，收集宿主产生的动作并同步视口、剪贴板与搜索高亮。
    fn run<R>(
        &mut self,
        doc: &mut Document,
        f: impl FnOnce(&mut VimState, &mut Ctx<'_>) -> R,
    ) -> R {
        let Engine {
            vim,
            view,
            actions,
            clipboard,
            highlights,
            current_highlight,
        } = self;
        let before = *view;
        let mut after = before;
        let mut clip = clipboard.clone();
        let mut matches = std::mem::take(highlights);
        let mut current = current_highlight.take();
        let result = with_shared(doc, |shared| {
            let mut buffer = Buffer::new(Rc::clone(shared));
            let mut host = Host::new(Rc::clone(shared), before);
            host.clipboard = clip.take();
            let host_before = host.clipboard.clone();
            // 无名寄存器与系统剪贴板同步：按键前把外部剪贴板放进无名寄存器，按键后把
            // 无名寄存器（复制、删除的结果）写回镜像。
            {
                let mut registers = vim
                    .registers
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(text) = host.clipboard.as_deref() {
                    let kind = if text.ends_with('\n') {
                        vimcore::RegisterKind::Linewise
                    } else {
                        vimcore::RegisterKind::Charwise
                    };
                    let same = registers
                        .get('"')
                        .is_some_and(|register| register.text == text && register.kind == kind);
                    if !same {
                        registers.store('"', text.to_owned(), kind);
                    }
                }
            }
            let value = {
                let mut ctx = Ctx {
                    buf: &mut buffer,
                    host: &mut host,
                };
                f(vim, &mut ctx)
            };
            if host.clipboard != host_before {
                // 显式 `"+` 写入优先于无名寄存器。
                clip = host.clipboard.clone();
            } else {
                let registers = vim
                    .registers
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(register) = registers.get('"') {
                    clip = Some(register.text.clone());
                }
            }
            after = host.view();
            matches = host.highlights;
            current = host.current_highlight;
            actions.extend(std::mem::take(&mut host.actions));
            value
        });
        *view = after;
        *clipboard = clip;
        *highlights = matches;
        *current_highlight = current;
        result
    }

    /// 处理一次按键，返回引擎是否已处理。
    pub fn press(&mut self, doc: &mut Document, key: Key) -> KeyResult {
        let printable = key.printable_char();
        self.run(doc, |vim, ctx| {
            let mut result = vim.handle_key(ctx, key);
            // 插入模式下引擎把可打印字符交还宿主，由宿主的文本输入路径写入；写入之后按键
            // 已经处理，不能再交给应用。
            if result == KeyResult::Unknown
                && let Some(c) = printable
            {
                let text = c.to_string();
                vim.insert_text_at_cursor(ctx, &text);
                vim.record_typed_text(&text);
                result = KeyResult::Consumed;
            }
            result
        })
    }

    /// 映射等待后续按键超时：按引擎的 `'timeoutlen'` 结算已保存的按键。
    pub fn timeout(&mut self, doc: &mut Document) -> KeyResult {
        self.run(doc, |vim, ctx| vim.pending_timeout(ctx))
    }

    /// 由宿主发起的光标移动（鼠标点击、切回文档时同步选区）。
    ///
    /// `offset` 是字节位置，引擎会先对齐到字符边界。
    pub fn set_cursor(&mut self, doc: &mut Document, offset: usize) {
        self.run(doc, |vim, ctx| vim.set_cursor_offset(ctx.buf, offset));
    }

    /// 返回命令行输入条的状态；不在命令行模式时返回 `None`。
    pub fn cmdline(&self) -> Option<CmdlineView<'_>> {
        let Mode::CommandLine { prompt } = self.vim.mode() else {
            return None;
        };
        Some(CmdlineView {
            prompt,
            text: &self.vim.cmdline.buffer,
            cursor: self.vim.cmdline.cursor,
        })
    }

    /// 在命令行的 `:` 提示符之外执行一行 Ex 命令。
    pub fn exec_ex(&mut self, doc: &mut Document, line: &str) {
        self.run(doc, |vim, ctx| vim.exec_ex(ctx, line));
    }

    /// 返回宿主注册的 Ex 命令的补全候选。
    pub fn ex_completions(&self, line: &str) -> Vec<String> {
        self.vim.ex_completions(line)
    }

    /// 返回当前模式。
    pub fn mode(&self) -> Mode {
        self.vim.mode()
    }

    /// 返回当前视口与编辑参数。
    pub fn view(&self) -> View {
        self.view
    }

    /// 返回底层引擎状态。
    pub fn vim(&self) -> &VimState {
        &self.vim
    }

    /// 返回底层引擎状态的可变引用。
    pub fn vim_mut(&mut self) -> &mut VimState {
        &mut self.vim
    }
}

/// 返回共享文档的全部文本。
pub fn text(doc: &SharedDocument) -> String {
    let doc = doc.borrow();
    let text = doc.text();
    text.substring(0, text.end_pos())
}

/// 在 `f` 运行期间把 `doc` 临时移入共享文档，返回时把编辑后的文档放回。
///
/// `vimcore` 的 `Ctx` 需要同时借用缓冲区和宿主，而 Winc 的文档只有一个拥有者；这里在调用
/// 期间把文档交给 [`Rc<RefCell<Document>>`](SharedDocument)，调用结束后取回。`f` 不能在返回
/// 之后继续持有共享文档的克隆，否则文档无法取回。
///
/// # Panics
///
/// `f` 返回后仍持有共享文档的克隆时 panic：文档无法从 [`Rc`] 中取回。
pub fn with_shared<T>(doc: &mut Document, f: impl FnOnce(&SharedDocument) -> T) -> T {
    let id = doc.id;
    let shared = Rc::new(RefCell::new(std::mem::replace(doc, Document::empty(id))));
    let result = f(&shared);
    let recovered =
        Rc::try_unwrap(shared).unwrap_or_else(|_| panic!("共享文档在 with_shared 返回后仍被引用"));
    *doc = recovered.into_inner();
    result
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use vimcore::{Ctx, KeyResult, VimState};
    use winc_core::Lines;
    use winc_editor::{Document, DocumentId};

    use super::{Buffer, Engine, Host, HostAction, View, text, with_shared};

    /// 返回普通文档的全部文本。
    fn plain_text(doc: &Document) -> String {
        let text = doc.text();
        text.substring(0, text.end_pos())
    }

    /// 创建文本为 `text` 的共享文档、缓冲区、宿主与引擎。
    fn engine(text: &str) -> (super::SharedDocument, Buffer, Host, VimState) {
        let doc = Rc::new(RefCell::new(Document::from_text(DocumentId(0), text)));
        let buffer = Buffer::new(Rc::clone(&doc));
        let host = Host::new(Rc::clone(&doc), View::default());
        (doc, buffer, host, VimState::new())
    }

    /// 依次输入按键；插入模式下被引擎交还的可打印字符按宿主的文本输入路径写入。
    fn keys(vim: &mut VimState, buffer: &mut Buffer, host: &mut Host, keys: &str) {
        for key in vimcore::key::parse_key_sequence(keys) {
            let printable = key.printable_char();
            let mut ctx = Ctx { buf: buffer, host };
            let result = vim.handle_key(&mut ctx, key);
            if result == KeyResult::Unknown
                && let Some(c) = printable
            {
                let text = c.to_string();
                vim.insert_text_at_cursor(&mut ctx, &text);
                vim.record_typed_text(&text);
            }
        }
    }

    #[test]
    fn engine_edits_and_undo_share_one_document() {
        let (doc, mut buffer, mut host, mut vim) = engine("abc\ndef\n");
        keys(&mut vim, &mut buffer, &mut host, "x");
        assert_eq!(text(&doc), "bc\ndef\n");
        keys(&mut vim, &mut buffer, &mut host, "u");
        assert_eq!(text(&doc), "abc\ndef\n");

        keys(&mut vim, &mut buffer, &mut host, "iZ");
        keys(&mut vim, &mut buffer, &mut host, "<Esc>");
        assert_eq!(text(&doc), "Zabc\ndef\n");
        keys(&mut vim, &mut buffer, &mut host, "u");
        assert_eq!(text(&doc), "abc\ndef\n");
    }

    #[test]
    fn operators_and_linewise_edits_work() {
        let (doc, mut buffer, mut host, mut vim) = engine("one\ntwo\nthree\n");
        keys(&mut vim, &mut buffer, &mut host, "dd");
        assert_eq!(text(&doc), "two\nthree\n");
        keys(&mut vim, &mut buffer, &mut host, "yyp");
        assert_eq!(text(&doc), "two\ntwo\nthree\n");
        keys(&mut vim, &mut buffer, &mut host, "u");
        assert_eq!(text(&doc), "two\nthree\n");
    }

    #[test]
    fn the_engine_wrapper_drives_a_real_document() {
        let mut doc = Document::from_text(DocumentId(0), "abc\ndef\n");
        let mut engine = Engine::new(View::default());

        assert_eq!(
            engine.press(&mut doc, vimcore::Key::parse("x")),
            KeyResult::Consumed
        );
        assert_eq!(plain_text(&doc), "bc\ndef\n");
        engine.press(&mut doc, vimcore::Key::parse("u"));
        assert_eq!(plain_text(&doc), "abc\ndef\n");

        engine.press(&mut doc, vimcore::Key::parse("i"));
        engine.press(&mut doc, vimcore::Key::char('Z'));
        engine.press(&mut doc, vimcore::Key::escape());
        assert_eq!(plain_text(&doc), "Zabc\ndef\n");
        assert_eq!(engine.mode(), vimcore::Mode::Normal);
    }

    #[test]
    fn the_command_line_round_trips_through_the_engine() {
        let mut doc = Document::from_text(DocumentId(0), "abc\n");
        let mut engine = Engine::new(View::default());
        assert!(engine.cmdline().is_none());

        engine.press(&mut doc, vimcore::Key::parse(":"));
        let view = engine.cmdline().unwrap();
        assert_eq!((view.prompt, view.text), (':', ""));
        assert!(matches!(
            engine.mode(),
            vimcore::Mode::CommandLine { prompt: ':' }
        ));

        for key in vimcore::key::parse_key_sequence("s/a/X/<CR>") {
            engine.press(&mut doc, key);
        }
        assert!(engine.cmdline().is_none());
        assert_eq!(engine.mode(), vimcore::Mode::Normal);
        assert_eq!(plain_text(&doc), "Xbc\n");

        // 命令行之外执行 Ex 命令。
        engine.exec_ex(&mut doc, "s/b/Y/");
        assert_eq!(plain_text(&doc), "XYc\n");
    }

    #[test]
    fn host_actions_reach_the_caller() {
        let mut doc = Document::from_text(DocumentId(0), "abc\n");
        let mut engine = Engine::new(View::default());
        for key in vimcore::key::parse_key_sequence(":w<CR>") {
            engine.press(&mut doc, key);
        }
        assert_eq!(engine.take_actions(), vec![HostAction::Save]);

        engine.exec_ex(&mut doc, "q!");
        assert_eq!(
            engine.take_actions(),
            vec![HostAction::Close { forced: true }]
        );

        engine.exec_ex(&mut doc, "bnext");
        assert_eq!(
            engine.take_actions(),
            vec![HostAction::CycleBuffer { forward: true }]
        );

        // 需要应用执行的命令通过 Dispatch 转交，不在这里直接执行。
        engine.exec_ex(&mut doc, "e other.txt");
        assert_eq!(
            engine.take_actions(),
            vec![HostAction::Dispatch {
                id: "edit other.txt".to_owned()
            }]
        );
    }

    #[test]
    fn the_engine_shares_the_host_clipboard() {
        let mut doc = Document::from_text(DocumentId(0), "abc\n");
        let mut engine = Engine::new(View::default());
        engine.set_clipboard(Some("XYZ".to_owned()));
        for key in vimcore::key::parse_key_sequence("\"+p") {
            engine.press(&mut doc, key);
        }
        assert_eq!(plain_text(&doc), "aXYZbc\n");

        for key in vimcore::key::parse_key_sequence("\"+yy") {
            engine.press(&mut doc, key);
        }
        assert!(
            engine
                .clipboard()
                .is_some_and(|text| text.contains("aXYZbc"))
        );
    }

    #[test]
    fn the_unnamed_register_mirrors_the_host_clipboard() {
        let mut doc = Document::from_text(DocumentId(0), "abc\n");
        let mut engine = Engine::new(View::default());
        engine.set_clipboard(Some("X".to_owned()));
        // 外部复制的内容直接用 `p` 粘贴。
        engine.press(&mut doc, vimcore::Key::parse("p"));
        assert_eq!(plain_text(&doc), "aXbc\n");
        // 复制、删除的结果写回镜像。
        for key in vimcore::key::parse_key_sequence("yy") {
            engine.press(&mut doc, key);
        }
        assert!(engine.clipboard().is_some_and(|text| text.contains("aXbc")));
    }

    #[test]
    fn the_engine_accepts_host_cursor_moves() {
        let mut doc = Document::from_text(DocumentId(0), "abc\ndef\n");
        let mut engine = Engine::new(View::default());
        engine.set_cursor(&mut doc, 2);
        engine.press(&mut doc, vimcore::Key::parse("x"));
        assert_eq!(plain_text(&doc), "ab\ndef\n");
    }

    #[test]
    fn the_document_tunnel_keeps_the_edits() {
        let mut doc = Document::from_text(DocumentId(7), "abc\ndef\n");
        let edited = with_shared(&mut doc, |shared| {
            let mut buffer = Buffer::new(Rc::clone(shared));
            let mut host = Host::new(Rc::clone(shared), View::default());
            let mut vim = VimState::new();
            keys(&mut vim, &mut buffer, &mut host, "x");
            keys(&mut vim, &mut buffer, &mut host, "u");
            keys(&mut vim, &mut buffer, &mut host, "iZ<Esc>");
            text(shared)
        });
        assert_eq!(edited, "Zabc\ndef\n");
        assert_eq!(plain_text(&doc), "Zabc\ndef\n");
        assert_eq!(doc.id, DocumentId(7));
    }
}
