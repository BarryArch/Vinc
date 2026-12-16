//! 开始页：没有打开目录时，编辑区内居中的显示应用图标和名称、横排的开始操作，以及最近文件和
//! 最近目录；编辑区足够宽时两类最近记录并排。首次设置尚未完成时只显示「首次设置」：语言、外观、
//! 主题和可选模块，点击后立即生效，点击「完成」后换回开始页。

use std::sync::Arc;

use cpui_render::{Font, Frame, Rect};
use winc_i18n::t;

use super::*;
use crate::app::{Parent, StartAction};

/// 单栏时内容列的宽度（逻辑像素）。
const WIDTH: f32 = 440.0;
/// 两栏时内容列的最大宽度（逻辑像素）。
const WIDE_WIDTH: f32 = 840.0;
/// 编辑区宽度达到此值时，最近文件和最近目录并排显示（逻辑像素）。
const WIDE_MIN: f32 = 800.0;
/// 两栏之间的间距（逻辑像素）。
const COLUMN_GAP: f32 = 48.0;
/// 应用图标的边长（逻辑像素）。
const LOGO: f32 = 64.0;
/// 图标下方应用名所在行的高度（逻辑像素）。
const TITLE: f32 = 24.0;
/// 应用名单独一行的高度（逻辑像素）。
const NAME_H: f32 = 24.0;
/// 操作按钮的高度（逻辑像素）。
const ACTION_H: f32 = 40.0;
/// 操作按钮之间的间距（逻辑像素）。
const ACTION_GAP: f32 = 12.0;
/// 操作按钮中图标占用的宽度（逻辑像素），包括图标和文字之间的间隔。
const ACTION_ICON: f32 = 38.0;
/// 操作按钮文字右侧的留白（逻辑像素）。
const ACTION_PAD: f32 = 14.0;
/// 标题、操作和最近列表之间的大块空隙（逻辑像素）。
const BLOCK_GAP: f32 = 28.0;
/// 上下两段最近列表之间的空隙（逻辑像素）。
const RECENT_GAP: f32 = 20.0;
/// 一行的高度（逻辑像素）。
const ROW: f32 = 32.0;
/// 小标题的高度（逻辑像素）。
const SECTION_TITLE: f32 = 28.0;
/// 两段之间的空隙（逻辑像素）。
const GAP: f32 = 20.0;
/// 「首次设置」的行数：外观、主题、语言和四个模块。
const SETUP_ROWS: f32 = 8.0;
/// 「首次设置」中一行的高度（逻辑像素）：比开始操作的行高，容纳分段控件。
const SETUP_ROW: f32 = 38.0;
/// 分段控件的高度（逻辑像素），与设置中「模式」的分段控件相同。
const SEGMENTS_H: f32 = 28.0;
/// 分段控件中一段的文字两侧各留的空白（逻辑像素）。
const SEGMENT_PAD: f32 = 14.0;
/// 下拉值的高度（逻辑像素）。
const DROPDOWN_H: f32 = 26.0;
/// 「完成」按钮的高度（逻辑像素）。
const SETUP_BUTTON_H: f32 = 28.0;
/// 启动动画中窗口中央应用图标的边长（逻辑像素）。
const SPLASH_LOGO: f32 = 96.0;
/// 结束首次设置的过渡中，开始页淡入时自下而上移动的距离（逻辑像素）。
const OUTRO_RISE: f32 = 10.0;
/// 启动动画中内容淡入时自下而上移动的距离（逻辑像素）。
const SETUP_RISE: f32 = 8.0;
/// 单栏时每段最近列表最多显示的行数。
const MAX_SHOWN: usize = 10;
/// 两栏时每段最近列表最多显示的行数。
const WIDE_MAX_SHOWN: usize = 20;

/// 返回开始页上方横排的操作按钮，包括已开启的 Git 模块所提供的克隆入口。
fn actions(app: &App) -> Vec<(StartAction, Action)> {
    let mut actions = vec![
        (StartAction::Open, Action::OpenFile),
        (StartAction::OpenFolder, Action::OpenFolder),
    ];
    if app.git_enabled() {
        actions.push((StartAction::CloneRepository, Action::GitClone));
    }
    actions
}

/// 返回操作 `action` 在按钮上的文字。
fn action_label(action: StartAction) -> &'static str {
    match action {
        StartAction::Settings => t!("workspace-start-settings"),
        StartAction::OpenFolder => t!("workspace-start-open-folder"),
        StartAction::CloneRepository => t!("workspace-start-clone"),
        _ => t!("workspace-start-open-file"),
    }
}

/// 绘制开始页，并登记各行的点击区域（`start_hits`）。
///
/// 首次设置尚未完成时只显示「首次设置」；在它的两页之间切换，以及刚点击「完成」时，原来的一页
/// 淡出，新的一页随后自下而上淡入，过渡期间淡出的一页不响应点击。
pub(in crate::view) fn draw(app: &mut App, frame: &mut Frame<'_>) {
    if app.state.setup_pending {
        let keys = app.setup.shown;
        let Some(t) = app.motion.setup_page.map(|clock| clock.linear()) else {
            draw_setup_page(app, frame, keys, 0.0);
            return;
        };
        let (leaving, entering) = crate::app::setup::outro_opacity(t);
        if leaving > 0.0 {
            frame.with_opacity(leaving, |frame| draw_setup_page(app, frame, !keys, 0.0));
        }
        app.hits.start.clear();
        let rise = (1.0 - entering) * OUTRO_RISE;
        frame.with_opacity(entering, |frame| draw_setup_page(app, frame, keys, rise));
        return;
    }
    let Some(t) = app.motion.setup_outro.map(|clock| clock.linear()) else {
        draw_start(app, frame, 0.0);
        return;
    };
    let (leaving, entering) = crate::app::setup::outro_opacity(t);
    if leaving > 0.0 {
        let keys = app.setup.leaving;
        frame.with_opacity(leaving, |frame| draw_setup_page(app, frame, keys, 0.0));
    }
    app.hits.start.clear();
    let rise = (1.0 - entering) * OUTRO_RISE;
    frame.with_opacity(entering, |frame| draw_start(app, frame, rise));
}

/// 绘制开始页：居中的应用图标和名称、横排的操作按钮，以及最近文件和最近目录。编辑区足够宽
/// 时两类最近记录并排，否则上下排列。整体下移 `rise`（逻辑像素）。
fn draw_start(app: &mut App, frame: &mut Frame<'_>, rise: f32) {
    let editor = app.layout.editor;
    if editor.w <= 0.0 || editor.h <= 0.0 {
        return;
    }
    let palette = Arc::clone(&app.palette);
    let p = &*palette;

    let wide = editor.w >= WIDE_MIN;
    let w = if wide {
        WIDE_WIDTH.min(editor.w - 48.0)
    } else {
        WIDTH.min(editor.w - 48.0)
    }
    .max(0.0);
    if w < 120.0 {
        return;
    }
    let x = (editor.x + (editor.w - w) / 2.0).round();

    // 右上角的设置按钮。
    let gear = Rect::new(editor.right() - 40.0, editor.y + 14.0, 32.0, 32.0);
    let hovered = app.pointer.hover == Hover::Start(StartAction::Settings);
    if hovered {
        frame.rounded(gear, RADIUS_ROW, p.hover);
    }
    icons::gear(frame, center(gear), p.text_muted, editor);
    app.hits.start.push((gear, StartAction::Settings));

    let folders = recent_folder_order(&app.state);
    let files = recent_file_order(&app.state);
    let has_folders = !folders.is_empty();
    let has_files = !files.is_empty();
    let sections = has_folders as usize + has_files as usize;

    // 编辑区太矮时不画图标，给操作和列表留出空间。标题块之后先扣除操作按钮占的高度，
    // 剩下的才是最近列表可以使用的空间。
    let logo_h = if editor.h >= 380.0 { LOGO } else { 0.0 };
    let logo_gap = if logo_h > 0.0 { 10.0 } else { 0.0 };
    let header_h = logo_h + logo_gap + TITLE + BLOCK_GAP + ACTION_H + BLOCK_GAP;
    let avail = (editor.h - header_h - 32.0).max(0.0);

    let (file_shown, folder_shown, recents_h) = if sections == 0 {
        (0, 0, 0.0)
    } else if wide {
        let cap = ((avail - SECTION_TITLE) / ROW).floor().max(0.0) as usize;
        let cap = cap.min(WIDE_MAX_SHOWN);
        let files_shown = if has_files { files.len().min(cap) } else { 0 };
        let folders_shown = if has_folders {
            folders.len().min(cap)
        } else {
            0
        };
        if files_shown == 0 && folders_shown == 0 {
            (0, 0, 0.0)
        } else {
            let rows = files_shown.max(folders_shown);
            (
                files_shown,
                folders_shown,
                SECTION_TITLE + rows as f32 * ROW,
            )
        }
    } else {
        let titles = sections as f32 * SECTION_TITLE;
        let gaps = sections.saturating_sub(1) as f32 * RECENT_GAP;
        let rows = ((avail - titles - gaps) / ROW).floor().max(0.0) as usize;
        if rows == 0 {
            (0, 0, 0.0)
        } else {
            let (files_shown, folders_shown) = split_rows(
                rows,
                files.len().min(MAX_SHOWN),
                folders.len().min(MAX_SHOWN),
            );
            if files_shown == 0 && folders_shown == 0 {
                (0, 0, 0.0)
            } else {
                // 只有实际画出的段才占标题和段间空隙。
                let drawn = (files_shown > 0) as usize + (folders_shown > 0) as usize;
                let height = drawn as f32 * SECTION_TITLE
                    + drawn.saturating_sub(1) as f32 * RECENT_GAP
                    + (files_shown + folders_shown) as f32 * ROW;
                (files_shown, folders_shown, height)
            }
        }
    };

    let total = header_h + recents_h;
    let mut y = (editor.y + ((editor.h - total) / 2.0).max(16.0) + rise).round();

    if logo_h > 0.0 {
        let size = (LOGO * frame.scale()).round() as u32;
        let at = ((editor.x + (editor.w - LOGO) / 2.0).round(), y);
        let pixels = app.product_logo(size);
        frame.pixels(at, size, size, pixels, editor);
        y += logo_h + logo_gap;
    }

    // 图标下方一行蓝色的应用名，字号比正文小。
    let name_size = app.fonts.ui_small;
    let name = crate::layout::PRODUCT_NAME;
    let name_w = frame.measure(Font::ui(name_size), name);
    let row = Rect::new(x, y, w, NAME_H);
    let at = ((editor.x + (editor.w - name_w) / 2.0).round(), row);
    let blue = if p.dark {
        Color::hex(0x3794ff)
    } else {
        Color::hex(0x007acc)
    };
    crate::view::label(frame, app, name_size, at, name, blue, editor);
    y += NAME_H + BLOCK_GAP;

    let buttons = actions(app);
    let labels: Vec<&str> = (buttons.iter())
        .map(|&(action, _)| action_label(action))
        .collect();
    let natural: Vec<f32> = (labels.iter())
        .map(|label| {
            (frame.measure(Font::ui(app.fonts.ui), label) + ACTION_ICON + ACTION_PAD)
                .round()
                .max(96.0)
        })
        .collect();
    let gaps = ACTION_GAP * natural.len().saturating_sub(1) as f32;
    let natural_total = natural.iter().sum::<f32>() + gaps;
    // 窗口很窄、按钮放不下时等分宽度，文字随之截短。
    let widths: Vec<f32> = if natural_total > w {
        let each = ((w - gaps) / natural.len() as f32).max(0.0).floor();
        vec![each; natural.len()]
    } else {
        natural
    };
    let total_w = widths.iter().sum::<f32>() + gaps;
    let mut bx = (editor.x + (editor.w - total_w) / 2.0).round();
    for (&(action, _), (label, width)) in buttons.iter().zip(labels.into_iter().zip(widths)) {
        let button = Rect::new(bx, y, width, ACTION_H);
        let hovered = app.pointer.hover == Hover::Start(action);
        let fill = if hovered {
            p.selected_inactive
        } else {
            p.hover
        };
        frame.rounded(button, RADIUS_ROW, fill);
        let icon_row = Rect::new(button.x + 2.0, button.y, button.w, button.h);
        action_icon(app, frame, action, icon_row);
        let room = (width - ACTION_ICON - ACTION_PAD).max(0.0);
        let label = truncate_end(frame, label, app.fonts.ui, room);
        ui_text(
            frame,
            app,
            button.x + ACTION_ICON,
            button,
            &label,
            p.text,
            editor,
        );
        app.hits.start.push((button, action));
        bx = button.right() + ACTION_GAP;
    }
    y += ACTION_H + BLOCK_GAP;

    if recents_h == 0.0 {
        return;
    }

    let clear = t!("workspace-recent-clear");
    let clear_w = frame.measure(Font::ui(app.fonts.ui_small), clear) + 16.0;
    let control = Rect::new(x + w - clear_w - 4.0, y, clear_w, SECTION_TITLE);
    let action = StartAction::ClearRecent;
    let hovered = app.pointer.hover == Hover::Start(action);
    draw_button(frame, p, control, editor, hovered, false);
    ui_text_small(
        frame,
        app,
        control.x + 8.0,
        control,
        clear,
        p.text_muted,
        editor,
    );
    app.hits.start.push((control, action));

    let parents = app.recent_folder_parents();
    let file_parents = app.recent_file_parents();
    let files_title = t!("workspace-start-section-recent-files");
    let folders_title = t!("workspace-start-section-recent-folders");

    if wide {
        let both = has_files && has_folders;
        let column_w = if both {
            ((w - COLUMN_GAP) / 2.0).round()
        } else {
            w
        };
        let files_x = x;
        let folders_x = if both { x + column_w + COLUMN_GAP } else { x };
        if has_files && file_shown > 0 {
            section_title(app, frame, files_title, files_x, y, column_w);
        }
        if has_folders && folder_shown > 0 {
            section_title(app, frame, folders_title, folders_x, y, column_w);
        }
        let rows_y = y + SECTION_TITLE;
        for (i, &index) in files.iter().take(file_shown).enumerate() {
            let row = Rect::new(files_x, rows_y + i as f32 * ROW, column_w, ROW);
            draw_recent_row(
                app,
                frame,
                row,
                RecentKind::File,
                index,
                &file_parents[index],
            );
        }
        for (i, &index) in folders.iter().take(folder_shown).enumerate() {
            let row = Rect::new(folders_x, rows_y + i as f32 * ROW, column_w, ROW);
            draw_recent_row(app, frame, row, RecentKind::Folder, index, &parents[index]);
        }
    } else {
        let mut yy = y;
        if has_files && file_shown > 0 {
            section_title(app, frame, files_title, x, yy, w);
            yy += SECTION_TITLE;
            for &index in files.iter().take(file_shown) {
                let row = Rect::new(x, yy, w, ROW);
                draw_recent_row(
                    app,
                    frame,
                    row,
                    RecentKind::File,
                    index,
                    &file_parents[index],
                );
                yy += ROW;
            }
        }
        if has_folders && folder_shown > 0 {
            if has_files && file_shown > 0 {
                yy += RECENT_GAP;
            }
            section_title(app, frame, folders_title, x, yy, w);
            yy += SECTION_TITLE;
            for &index in folders.iter().take(folder_shown) {
                let row = Rect::new(x, yy, w, ROW);
                draw_recent_row(app, frame, row, RecentKind::Folder, index, &parents[index]);
                yy += ROW;
            }
        }
    }
}

/// 最近列表的一项属于哪一段。
#[derive(Clone, Copy)]
enum RecentKind {
    Folder,
    File,
}

/// 按最近打开时间的先后返回最近目录的下标。
fn recent_folder_order(state: &winc_config::State) -> Vec<usize> {
    let mut order: Vec<usize> = (0..state.recent.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(state.recent_opened(&state.recent[i], true)));
    order
}

/// 按最近打开时间的先后返回最近文件的下标。
fn recent_file_order(state: &winc_config::State) -> Vec<usize> {
    let mut order: Vec<usize> = (0..state.recent_files.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(state.recent_opened(&state.recent_files[i], false)));
    order
}

/// 把单栏时最近列表可显示的总行数 `total` 分给文件和目录两段：先各分一半，较短的列表用
/// 不完的行数再给另一段。
fn split_rows(total: usize, files: usize, folders: usize) -> (usize, usize) {
    if files + folders <= total {
        return (files, folders);
    }
    let mut half = total.div_ceil(2);
    // 两段都有内容且至少能显示两行时，每段都保留一行。
    if total >= 2 && files > 0 && folders > 0 {
        half = half.clamp(1, total - 1);
    }
    let mut show_files = half.min(files);
    let mut show_folders = (total - show_files).min(folders);
    show_files += (total - show_files - show_folders).min(files - show_files);
    show_folders += (total - show_files - show_folders).min(folders - show_folders);
    (show_files, show_folders)
}

/// 绘制最近列表的一行，并登记点击区域（`start_hits`）。
fn draw_recent_row(
    app: &mut App,
    frame: &mut Frame<'_>,
    row: Rect,
    kind: RecentKind,
    index: usize,
    parent: &Parent,
) {
    let p = &*app.palette;
    let editor = app.layout.editor;
    let cy = icon_center_y(app, row, app.fonts.ui);
    let (open, forget, name, tag) = match kind {
        RecentKind::Folder => {
            let folder = &app.state.recent[index];
            if crate::app::recent_host(folder).is_some() {
                icons::server(frame, (row.x + 18.0, cy), p.text_muted, editor);
            } else if app.recent_group(folder).is_some() {
                icons::folders(frame, (row.x + 11.0, cy - 6.0), p.folder, editor);
            } else {
                icons::folder(frame, (row.x + 11.0, cy - 6.0), false, p.folder, editor);
            }
            (
                StartAction::Recent(index),
                StartAction::Forget(index),
                app.recent_title(folder),
                app.recent_tag(folder),
            )
        }
        RecentKind::File => {
            let file = &app.state.recent_files[index];
            // 图标按目标的文件名选择，名称显示快捷方式的名字。
            draw_file_icon(
                frame,
                p,
                (row.x + 12.0, cy),
                &winc_editor::display_name(file),
                editor,
            );
            (
                StartAction::RecentFile(index),
                StartAction::ForgetFile(index),
                app.recent_file_title(file),
                None,
            )
        }
    };
    let hovered = matches!(app.pointer.hover, Hover::Start(a) if a == open || a == forget);
    draw_row_bg(app, frame, row, open);

    // ✕ 只在悬停时显示，但其位置始终预留，名称和路径不会因 ✕ 出现而移动。
    let close = Rect::new(
        row.right() - 4.0 - BUTTON_SMALL,
        row.y + (ROW - BUTTON_SMALL) / 2.0,
        BUTTON_SMALL,
        BUTTON_SMALL,
    );
    // 项目文件名称后加淡色标注，样式同侧栏的「未保存」。
    let tag_w = tag.map_or(0.0, |tag| 6.0 + frame.measure(Font::ui(app.fonts.ui), tag));
    let width = close.x - 8.0 - (row.x + 36.0);
    let parent_w = recent_parent_space(frame, parent, app.fonts.ui_small, width);
    let room = (width - tag_w - parent_w).max(0.0);
    let name = ellipsize(frame, &name, app.fonts.ui, room);
    let mut end = ui_text(frame, app, row.x + 36.0, row, &name, p.text, editor);
    if let Some(tag) = tag {
        end = ui_text(frame, app, end + 6.0, row, tag, p.text_muted, editor);
    }

    // 名称之后是淡色的上级目录（用户主目录缩写为 `~`），放不下时截短，同名目录保留区分
    // 彼此的部分（见 `fit_parent`）。
    let room = close.x - 8.0 - (end + 10.0);
    if !parent.text.is_empty() && room > 40.0 {
        let parent = fit_parent(frame, parent, app.fonts.ui_small, room);
        ui_text_small(frame, app, end + 10.0, row, &parent, p.text_dim, editor);
    }

    if hovered {
        draw_button(
            frame,
            p,
            close,
            editor,
            app.pointer.hover == Hover::Start(forget),
            false,
        );
        icons::close(frame, center(close), 6.5, p.text_muted, editor);
    }

    // ✕ 的命中区域排在整行之前：二者都包含鼠标时，先匹配到的是 ✕。
    app.hits.start.push((close, forget));
    app.hits.start.push((row, open));
}

/// 返回最近列表悬停行的位置和完整路径。
pub(super) fn recent_tooltip(app: &App) -> Option<(Rect, String)> {
    match app.pointer.hover {
        Hover::Start(
            action @ (crate::app::StartAction::Recent(_) | crate::app::StartAction::RecentFile(_)),
        ) => {
            let path = match action {
                crate::app::StartAction::Recent(i) => app.state.recent.get(i)?,
                crate::app::StartAction::RecentFile(i) => app.state.recent_files.get(i)?,
                _ => return None,
            };
            let rect = app.hits.start.iter().find(|(_, hit)| *hit == action)?.0;
            Some((rect, winc_editor::display_path(path, None)))
        }
        Hover::PickerRow(row) if app.overlays.picker.folders => {
            let index = *app.overlays.picker.hits.get(row)?;
            let path = match app.recent_entry(index)? {
                crate::app::Recent::Folder(path) | crate::app::Recent::File(path) => path,
            };
            let parts = crate::app::workspace::picker::picker_parts(app, app.layout.picker);
            let rect = parts
                .row(row, crate::layout::drawn_scroll(app.overlays.picker.scroll))
                .intersect(parts.list);
            Some((rect, winc_editor::display_path(path, None)))
        }
        _ => None,
    }
}

/// 返回启动动画进度为 `intro` 时第 `index` 项内容的不透明度和纵向位移（逻辑像素）：淡入途中
/// 自下而上移到原位。没有在播放启动动画（`None`）时是最终的样子。
fn staging(intro: Option<f32>, index: usize) -> (f32, f32) {
    let alpha = intro.map_or(1.0, |t| crate::app::setup::content_opacity(t, index));
    (alpha, (1.0 - alpha) * SETUP_RISE)
}

/// 绘制「首次设置」的第一页或快捷键一页（`keys`），整体下移 `rise`（逻辑像素）。
fn draw_setup_page(app: &mut App, frame: &mut Frame<'_>, keys: bool, rise: f32) {
    if keys {
        draw_setup_keys(app, frame, rise);
    } else {
        draw_setup(app, frame, rise);
    }
}

/// 绘制只有「首次设置」的开始页，整体下移 `rise`，并登记各控件的点击区域。
///
/// 自上而下是应用名称、一句说明、七行设置（外观、主题、语言和四个模块）和右对齐的「完成」按钮。
/// 每行左边是图标和名称，右边是一个控件，各控件的右端对齐：外观是分段控件，
/// 主题和语言是点击后弹出菜单的值，四个模块各是一个开关。启动动画期间先是应用图标在编辑区中央逐层出
/// 现、停留、淡出，各项随后逐个淡入；内容开始淡入之前各控件不响应点击。
fn draw_setup(app: &mut App, frame: &mut Frame<'_>, rise: f32) {
    use crate::keymap::Module;
    use winc_config::ThemeChoice;

    let palette = std::sync::Arc::clone(&app.palette);

    let p = &*palette;
    let clip = app.layout.editor;
    // 标题块的高度（逻辑像素）：应用名 34、说明 20，再留 2 的间隔。
    let title_h = 56.0;
    let rows = SETUP_ROWS * SETUP_ROW;
    let total = title_h + GAP + rows + GAP + SETUP_BUTTON_H;
    let w = WIDTH.min(clip.w - 48.0).max(0.0);
    let x = (clip.x + (clip.w - w) / 2.0).round();
    let top = (clip.y + ((clip.h - total) / 2.0 - 24.0).max(16.0) + rise).round();
    let intro = app.motion.setup_intro.map(|clock| clock.linear());

    if let Some(splash) = intro.and_then(crate::app::setup::splash) {
        let size = (SPLASH_LOGO * frame.scale()).round() as u32;
        // 图标完整之后（停留、淡出）每帧都是同一张图：用留存的应用图标，不重新渲染。
        let built;
        let pixels: &[u8] = if splash.build < 1.0 {
            built = crate::app::setup::logo_frame(app.app_icon(), size, splash.build);
            &built
        } else {
            app.product_logo(size)
        };
        let at = (
            clip.x + (clip.w - SPLASH_LOGO) / 2.0,
            clip.y + (clip.h - SPLASH_LOGO) / 2.0 - 24.0 - splash.rise,
        );
        frame.with_opacity(splash.opacity, |frame| {
            frame.pixels(at, size, size, pixels, clip);
        });
    }

    let mut y = top;
    let (alpha, rise) = staging(intro, 0);
    let title = Rect::new(x + 10.0, y + rise, w, 34.0);
    frame.with_opacity(alpha, |frame| {
        let size = app.fonts.ui + 13.0;
        let name = crate::layout::PRODUCT_NAME;
        crate::view::label(frame, app, size, (title.x, title), name, p.text, clip);
    });
    let (alpha, rise) = staging(intro, 1);
    let about = Rect::new(x + 10.0, y + 34.0 + rise, w, 20.0);
    frame.with_opacity(alpha, |frame| {
        let text = t!("workspace-start-setup-intro");
        ui_text_small(frame, app, about.x, about, text, p.text_dim, clip);
    });
    y += title_h + GAP;

    // 第 `index` 行（内容的第 `index + 2` 项）的区域、不透明度和图标的中心。
    let line = |app: &App, index: usize| {
        let (alpha, rise) = staging(intro, index + 2);
        let row = Rect::new(x, y + index as f32 * SETUP_ROW + rise, w, SETUP_ROW);
        let icon = (row.x + 18.0, icon_center_y(app, row, app.fonts.ui));
        (row, alpha, icon)
    };
    let named = |app: &App, frame: &mut Frame<'_>, row: Rect, name: &str| {
        ui_text(frame, app, row.x + 36.0, row, name, p.text, clip)
    };

    let (row, alpha, icon) = line(app, 0);
    frame.with_opacity(alpha, |frame| {
        named(app, frame, row, t!("settings-page-appearance"));
        icons::appearance(frame, icon, p.text_muted, clip);
        let choices = [
            (t!("settings-theme-auto"), ThemeChoice::Auto),
            (t!("settings-theme-light"), ThemeChoice::Light),
            (t!("settings-theme-dark"), ThemeChoice::Dark),
        ];
        // 换了外观时，凸起的那一段从原来的位置滑过来。
        let slide = app.settings.mode_slide.and_then(|(from, clock)| {
            let from = choices.iter().position(|(_, choice)| *choice == from)?;
            Some((from, clock))
        });
        let options = choices.map(|(label, choice)| {
            let action = StartAction::Appearance(choice);
            (label, choice == app.theme_choice, action)
        });
        draw_segments(app, frame, row, &options, slide);
    });

    let (row, alpha, icon) = line(app, 1);
    frame.with_opacity(alpha, |frame| {
        let label_end = named(app, frame, row, t!("workspace-start-theme"));
        icons::sidebar(frame, icon, true, p.text_muted, clip);
        let themes = Arc::clone(&app.themes);
        let theme = themes.list(p.dark)[app.theme_slot(p.dark)].name();
        draw_dropdown(app, frame, row, label_end, theme, StartAction::Theme);
    });

    let (row, alpha, icon) = line(app, 2);
    frame.with_opacity(alpha, |frame| {
        let label_end = named(app, frame, row, t!("settings-language"));
        icons::globe(frame, icon, 1.0, p.text_muted, clip);
        let language = crate::layout::locale_label(app.config.language.unwrap_or_default());
        draw_dropdown(app, frame, row, label_end, language, StartAction::Language);
    });

    let (row, alpha, icon) = line(app, 3);
    frame.with_opacity(alpha, |frame| {
        named(app, frame, row, "Git");
        icons::git(frame, icon, 1.0, p.text_muted, clip);
        draw_switch(app, frame, row, app.git_enabled(), Module::Git);
    });

    let (row, alpha, icon) = line(app, 4);
    frame.with_opacity(alpha, |frame| {
        named(app, frame, row, t!("settings-terminal-module"));
        icons::terminal(frame, icon, p.text_muted, clip);
        draw_switch(app, frame, row, app.terminal_enabled(), Module::Terminal);
    });

    let (row, alpha, icon) = line(app, 5);
    frame.with_opacity(alpha, |frame| {
        named(app, frame, row, t!("workspace-start-module-remote"));
        icons::server(frame, icon, p.text_muted, clip);
        draw_switch(app, frame, row, app.remote_enabled(), Module::Remote);
    });

    let (row, alpha, icon) = line(app, 6);
    frame.with_opacity(alpha, |frame| {
        named(app, frame, row, t!("settings-lsp-module"));
        icons::language_server(frame, icon, p.text_muted, clip);
        draw_switch(app, frame, row, app.lsp_enabled(), Module::Lsp);
    });

    let (row, alpha, icon) = line(app, 7);
    frame.with_opacity(alpha, |frame| {
        named(app, frame, row, t!("settings-plugins-module"));
        icons::modules(frame, icon, p.text_muted, clip);
        draw_switch(app, frame, row, app.plugins_enabled(), Module::Plugins);
    });

    let (alpha, rise) = staging(intro, 10);
    let label = t!("workspace-start-setup-next");
    let width = (frame.measure(Font::ui(app.fonts.ui), label) + 32.0).round();
    let top = y + rows + GAP + rise;
    let button = Rect::new(x + w - 6.0 - width, top, width, SETUP_BUTTON_H);
    let action = StartAction::SetupNext;
    let hovered = app.pointer.hover == Hover::Start(action);
    frame.with_opacity(alpha, |frame| {
        draw_action_button(
            app,
            frame,
            button,
            label,
            ButtonRole::Primary,
            true,
            hovered,
        );
    });
    app.hits.start.push((button, action));
    // 内容开始淡入之前页面上只有图标：看不见的控件不响应点击。
    if intro.is_some_and(|t| t < crate::app::setup::CONTENT_START) {
        app.hits.start.clear();
    }
}

/// 绘制「首次设置」的快捷键一页：标题、一句说明、各键位方案、小标题下从本机找到的编辑器，以及
/// 右对齐的「返回」「完成」按钮，整体下移 `rise`。选中的一项右端有对勾，默认方案的名称后注明
/// 「默认」。
fn draw_setup_keys(app: &mut App, frame: &mut Frame<'_>, rise: f32) {
    use crate::keymap::Preset;

    let p = &*app.palette;
    let clip = app.layout.editor;
    let sources: Vec<String> = (app.setup.sources.iter()).map(|s| s.name.clone()).collect();
    let title_h = 56.0;
    let heading_h = if sources.is_empty() { 0.0 } else { 32.0 };
    let count = Preset::ALL.len() + sources.len();
    let rows = count as f32 * SETUP_ROW + heading_h;
    let total = title_h + GAP + rows + GAP + SETUP_BUTTON_H;
    let w = WIDTH.min(clip.w - 48.0).max(0.0);
    let x = (clip.x + (clip.w - w) / 2.0).round();
    let mut y = (clip.y + ((clip.h - total) / 2.0 - 24.0).max(16.0) + rise).round();

    let title = Rect::new(x + 10.0, y, w, 34.0);
    let size = app.fonts.ui + 13.0;
    let heading = t!("workspace-start-keymap-title");
    crate::view::label(frame, app, size, (title.x, title), heading, p.text, clip);
    let about = Rect::new(x + 10.0, y + 34.0, w, 20.0);
    let text = t!("workspace-start-keymap-intro");
    ui_text_small(frame, app, about.x, about, text, p.text_dim, clip);
    y += title_h + GAP;
    let list = y;

    // 先是各方案，其后在小标题下列出本机找到的编辑器。
    for i in 0..count {
        let imported = i >= Preset::ALL.len();
        if i == Preset::ALL.len() {
            let line = Rect::new(x + 10.0, y + 8.0, w, heading_h - 8.0);
            let text = t!("workspace-start-keymap-import");
            ui_text_small(frame, app, line.x, line, text, p.text_dim, clip);
            y += heading_h;
        }
        let row = Rect::new(x, y, w, SETUP_ROW);
        y += SETUP_ROW;
        let action = StartAction::SetupKeymap(i);
        draw_row_bg(app, frame, row, action);
        let cy = icon_center_y(app, row, app.fonts.ui);
        if imported {
            icons::download(frame, (row.x + 18.0, cy), p.text_muted, clip);
        } else {
            icons::keyboard(frame, (row.x + 18.0, cy), p.text_muted, clip);
        }
        let name = match Preset::ALL.get(i) {
            Some(preset) => preset.title(),
            None => sources[i - Preset::ALL.len()].as_str(),
        };
        let end = ui_text(frame, app, row.x + 36.0, row, name, p.text, clip);
        if Preset::ALL.get(i) == Some(&Preset::default()) {
            let note = t!("workspace-start-keymap-default");
            ui_text_small(frame, app, end + 8.0, row, note, p.text_dim, clip);
        }
        if app.setup.choice == i {
            icons::check(frame, (row.right() - 18.0, cy), 10.0, p.accent, clip);
        }
        app.hits.start.push((row, action));
    }
    let y = list;

    let top = y + rows + GAP;
    let mut right = x + w - 6.0;
    for (label, role, action) in [
        (
            t!("workspace-start-setup-done"),
            ButtonRole::Primary,
            StartAction::FinishSetup,
        ),
        (
            t!("workspace-start-setup-back"),
            ButtonRole::Normal,
            StartAction::SetupBack,
        ),
    ] {
        let width = (frame.measure(Font::ui(app.fonts.ui), label) + 32.0).round();
        let button = Rect::new(right - width, top, width, SETUP_BUTTON_H);
        let hovered = app.pointer.hover == Hover::Start(action);
        draw_action_button(app, frame, button, label, role, true, hovered);
        app.hits.start.push((button, action));
        right = button.x - 8.0;
    }
}

/// 在 `row` 的右端绘制点击后弹出菜单的值并登记点击区域，样式与设置中弹出菜单的值相同：右
/// 对齐的文字后跟一对上下小箭头，悬停时铺悬停底色。
///
/// 箭头的右端与其他行的控件对齐，悬停底色因此比其他控件向右多出一段。
fn draw_dropdown(
    app: &mut App,
    frame: &mut Frame<'_>,
    row: Rect,
    label_end: f32,
    text: &str,
    action: StartAction,
) {
    use crate::theme::SETTINGS_GLYPH_PAD;
    let clip = app.layout.editor;
    let right = row.right() - 6.0 + SETTINGS_GLYPH_PAD - 1.0;
    // 文字左边留 10，文字之后的 16 是箭头和间隔，再加右边的边距。
    let padding = 10.0 + 16.0 + SETTINGS_GLYPH_PAD;
    let room = (right - label_end - 8.0 - padding).max(0.0);
    let text = truncate_end(frame, text, app.fonts.ui, room);
    let width = (padding + frame.measure(Font::ui(app.fonts.ui), &text)).round();
    let control = Rect::new(
        right - width,
        (row.y + (row.h - DROPDOWN_H) / 2.0).round(),
        width,
        DROPDOWN_H,
    );
    let hovered = app.pointer.hover == Hover::Start(action);
    crate::view::controls::popup_value(app, frame, control, &text, false, hovered, clip);
    app.hits.start.push((control, action));
}

/// 在 `row` 的右端绘制一个分段控件并登记各段的点击区域：一条底槽，选中的那一段凸起，悬停的
/// 那一段铺浅色，样式与设置中「模式」的分段控件相同。各段等宽，按最宽的文字定。
///
/// `slide` 是选中项刚换过时原来那一段的序号和过渡的时钟：凸起的那一段从原来的位置滑过来。
fn draw_segments(
    app: &mut App,
    frame: &mut Frame<'_>,
    row: Rect,
    options: &[(&str, bool, StartAction)],
    slide: Option<(usize, crate::app::animation::Clock)>,
) {
    let p = &*app.palette;
    let clip = app.layout.editor;
    let size = app.fonts.ui_small;
    let widest = (options.iter())
        .map(|(label, ..)| frame.measure(Font::ui(size), label))
        .fold(0.0, f32::max);
    let segment_w = (widest + SEGMENT_PAD * 2.0).round();
    let width = segment_w * options.len() as f32 + 4.0;
    let track = Rect::new(
        row.right() - 6.0 - width,
        (row.y + (row.h - SEGMENTS_H) / 2.0).round(),
        width,
        SEGMENTS_H,
    );
    let segment = |index: usize| {
        Rect::new(
            track.x + 2.0 + index as f32 * segment_w,
            track.y + 2.0,
            segment_w,
            track.h - 4.0,
        )
    };
    let selected = options.iter().position(|(_, selected, _)| *selected);
    let slot = selected.map(segment).map(|to| match slide {
        Some((from, clock)) => Rect::new(clock.between(segment(from).x, to.x), to.y, to.w, to.h),
        None => to,
    });
    crate::view::controls::segment_track(frame, p, track, p.editor_bg, slot, clip);
    for (index, &(label, selected, action)) in options.iter().enumerate() {
        let segment = segment(index);
        let hovered = app.pointer.hover == Hover::Start(action);
        if hovered && !selected {
            frame.rect_clipped(segment, RADIUS_ROW, p.hover, clip);
        }
        let color = if selected || hovered {
            p.text
        } else {
            p.text_muted
        };
        let text_w = frame.measure(Font::ui(size), label);
        let at = (segment.x + (segment.w - text_w) / 2.0).round();
        ui_text_small(frame, app, at, segment, label, color, clip);
        app.hits.start.push((segment, action));
    }
}

/// 在 `row` 的右端绘制模块 `module` 的开关并登记点击区域，样式与设置中的开关相同；刚切换时
/// 圆钮滑到另一侧，强调色随之淡入或淡出。
fn draw_switch(
    app: &mut App,
    frame: &mut Frame<'_>,
    row: Rect,
    on: bool,
    module: crate::keymap::Module,
) {
    use crate::keymap::Module;
    use crate::layout::Setting;
    use crate::theme::{SETTINGS_SWITCH_H, SETTINGS_SWITCH_W};
    let clip = app.layout.editor;
    let track = Rect::new(
        row.right() - 6.0 - SETTINGS_SWITCH_W,
        (row.y + (row.h - SETTINGS_SWITCH_H) / 2.0).round(),
        SETTINGS_SWITCH_W,
        SETTINGS_SWITCH_H,
    );
    let setting = match module {
        Module::Git => Setting::GitModule,
        Module::Terminal => Setting::TerminalModule,
        Module::Remote => Setting::RemoteModule,
        Module::Lsp => Setting::LspModule,
        Module::Plugins => Setting::PluginsModule,
    };
    // 开启程度：0 为关闭，1 为开启，切换途中从原状态过渡到新状态。
    let end = if on { 1.0 } else { 0.0 };
    let t = match app.settings.switch_slide {
        Some((sliding, clock)) if sliding == setting => clock.between(1.0 - end, end),
        _ => end,
    };
    crate::view::controls::switch(frame, &app.palette, track, t, clip);
    // 点击区域比开关大一圈，便于点中。
    app.hits
        .start
        .push((track.inset(-6.0, -6.0), StartAction::Module(module)));
}

/// 绘制一段的小标题，返回其下方内容起始位置的 y 坐标。
fn section_title(app: &App, frame: &mut Frame<'_>, text: &str, x: f32, y: f32, w: f32) -> f32 {
    let rect = Rect::new(x + 10.0, y, w, SECTION_TITLE);
    let p = &*app.palette;
    ui_text_small(
        frame,
        app,
        rect.x,
        rect,
        text,
        p.text_dim,
        app.layout.editor,
    );
    y + SECTION_TITLE
}

/// 绘制悬停时的圆角底色，样式与文件树的行相同。
fn draw_row_bg(app: &App, frame: &mut Frame<'_>, row: Rect, action: StartAction) {
    let hovered = match app.pointer.hover {
        Hover::Start(StartAction::Forget(i)) => action == StartAction::Recent(i),
        Hover::Start(StartAction::ForgetFile(i)) => action == StartAction::RecentFile(i),
        Hover::Start(a) => a == action,
        _ => false,
    };
    if hovered {
        frame.rounded(row, RADIUS_ROW, app.palette.hover);
    }
}

/// 绘制操作行前面的图标，与欢迎页上同一操作的图标相同。
fn action_icon(app: &App, frame: &mut Frame<'_>, action: StartAction, row: Rect) {
    let p = &*app.palette;
    let (cx, cy) = (row.x + 18.0, icon_center_y(app, row, app.fonts.ui));
    let clip = app.layout.editor;
    let color = p.text_muted;

    // 图标与空编辑区页上同一操作的图标相同。
    match action {
        StartAction::Settings => icons::gear(frame, (cx, cy), color, clip),
        StartAction::Open if !cfg!(target_os = "macos") => {
            icons::files(frame, (cx, cy), 1.0, color, clip);
        }
        StartAction::Open | StartAction::OpenFolder => {
            icons::folder(frame, (cx - 7.5, cy - 6.0), true, color, clip);
        }
        StartAction::CloneRepository => icons::git(frame, (cx, cy), 1.0, color, clip),
        StartAction::Recent(_)
        | StartAction::Forget(_)
        | StartAction::RecentFile(_)
        | StartAction::ForgetFile(_)
        | StartAction::ClearRecent
        | StartAction::Language
        | StartAction::Appearance(_)
        | StartAction::Theme
        | StartAction::Module(_)
        | StartAction::SetupNext
        | StartAction::SetupBack
        | StartAction::SetupKeymap(_)
        | StartAction::FinishSetup
        | StartAction::Command(_) => {}
    }
}
