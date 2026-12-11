//! 没有语言服务器时按当前缓冲区中的词补全。

use super::*;
use crate::app::preview::markdown::suggest::Hit;
use winit::keyboard::{Key, ModifiersState};

/// 返回当前文档的全部文字。
fn text(app: &App) -> String {
    let doc = app.editor.active().unwrap();
    doc.text_range(0, doc.text().end_pos()).unwrap()
}

#[test]
fn buffer_words_complete_when_lsp_is_off() {
    let dir = sample_folder("word-completion");
    let path = dir.join("words.txt");
    std::fs::write(&path, "apple apricot apply\n").unwrap();
    let mut app = app_with(&path, false);
    app.focus = Focus::Editor;
    let end = {
        let doc = app.editor.active().unwrap();
        doc.text().end_pos()
    };
    app.select(end, end);
    app.run(Command::Insert("ap".into()));
    app.track_suggest();
    paint(&mut app);

    let words: Vec<String> = (app.preview.markdown.suggest.hits.iter())
        .filter_map(|hit| match hit {
            Hit::Word(word) => Some(word.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(words, ["apple", "apply", "apricot"]);

    // Ctrl-J / Ctrl-K 换选中项。
    app.pointer.modifiers = ModifiersState::CONTROL;
    assert!(app.suggest_key(&Key::Character("j".into()), "j"));
    assert_eq!(app.preview.markdown.suggest.selected, 1);
    assert!(app.suggest_key(&Key::Character("k".into()), "k"));
    assert_eq!(app.preview.markdown.suggest.selected, 0);

    // 回车写入选中的词，替换已输入的前缀。
    app.pointer.modifiers = ModifiersState::empty();
    app.accept_suggest(0);
    assert!(text(&app).ends_with("apple"));

    let _ = std::fs::remove_dir_all(&dir);
}
