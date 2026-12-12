//! Windows 快捷方式拖入窗口的测试：打开它指向的目录或文件，按目标类型记入最近目录或最近文件，
//! 名称沿用快捷方式的名字。

use super::*;

#[test]
fn a_dropped_shortcut_opens_its_target() {
    let canonical = |path: PathBuf| winc_config::files::canonicalize(path).unwrap();
    let main = canonical(sample_folder("shortcut-main"));
    let target = canonical(sample_folder("shortcut-target"));
    let links = canonical(sample_folder("shortcut-links"));
    let file_target = main.join("short.rs");
    let file_link = links.join("Document.lnk");
    let dir_link = links.join("Project.lnk");
    crate::windows::create_shortcut(&file_link, &file_target);
    crate::windows::create_shortcut(&dir_link, &target);

    let mut app = app_with(&main.join("a.txt"), false);
    paint(&mut app);
    let editor = app.layout.editor;
    let (x, y) = (editor.x + editor.w / 2.0, editor.y + editor.h / 2.0);

    // 文件快捷方式：打开目标文件，最近文件显示快捷方式的名字；快捷方式本身不记入最近列表。
    app.drop_file_at(&file_link, x, y);
    assert_eq!(
        app.editor.active().and_then(|doc| doc.path.as_deref()),
        Some(file_target.as_path())
    );
    assert!(app.state.recent_files.contains(&file_target));
    assert_eq!(app.recent_file_title(&file_target), "Document");
    assert!(!app.state.recent_files.contains(&file_link));

    // 目录快捷方式：打开目标目录，最近目录同样显示快捷方式的名字。
    app.drop_file_at(&dir_link, x, y);
    assert_eq!(app.editor.root(), Some(target.as_path()));
    assert!(app.state.recent.contains(&target));
    assert_eq!(app.recent_title(&target), "Project");

    for dir in [&main, &target, &links] {
        let _ = std::fs::remove_dir_all(dir);
    }
}
