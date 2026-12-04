//! 把窗口按键转换成 `vimcore` 的按键。
//!
//! 取舍与现有的 [`super::convert`] 一致：`Ctrl` 组合按不含修饰键的字符识别，普通与可视模式下
//! 产生非 ASCII 字符的键按物理键位取美式布局的字符。

use vimcore::{Key as VimKey, KeyKind, Modifiers};
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};

/// 转换一次按键；无法表达时返回 `None`。
///
/// `logical` 是按键产生的键，`plain` 是不计修饰键时产生的键，`physical` 是物理键位。`latin`
/// 为真时（普通与可视模式），产生非 ASCII 字符的键按物理键位取美式布局的字符。
pub(crate) fn convert(
    logical: &Key,
    plain: &Key,
    physical: PhysicalKey,
    modifiers: ModifiersState,
    latin: bool,
) -> Option<VimKey> {
    let mods = Modifiers {
        control: modifiers.control_key(),
        alt: modifiers.alt_key(),
        shift: modifiers.shift_key(),
        platform: modifiers.super_key(),
    };
    let named = |name: &str| {
        Some(VimKey {
            modifiers: mods,
            kind: KeyKind::Named(name.to_owned()),
        })
    };
    match logical {
        Key::Named(key) => match key {
            NamedKey::Escape => named("escape"),
            NamedKey::Enter => named("enter"),
            NamedKey::Tab => named("tab"),
            NamedKey::Backspace => named("backspace"),
            NamedKey::Delete => named("delete"),
            NamedKey::Insert => named("insert"),
            NamedKey::ArrowUp => named("up"),
            NamedKey::ArrowDown => named("down"),
            NamedKey::ArrowLeft => named("left"),
            NamedKey::ArrowRight => named("right"),
            NamedKey::Home => named("home"),
            NamedKey::End => named("end"),
            NamedKey::PageUp => named("pageup"),
            NamedKey::PageDown => named("pagedown"),
            NamedKey::Space => Some(VimKey {
                modifiers: mods,
                kind: KeyKind::Char(' '),
            }),
            _ => None,
        },
        Key::Character(text) => {
            let typed = text.chars().next()?;
            let ctrl = modifiers.control_key() && !modifiers.alt_key();
            if ctrl || modifiers.super_key() {
                // 带 `Ctrl` 或 `Command` 时取不含修饰键的字符，非拉丁布局下取物理键位的字符。
                let base = match plain {
                    Key::Character(text) => text.chars().next().filter(char::is_ascii),
                    _ => None,
                };
                let c = base.or_else(|| crate::keymap::us_char(physical))?;
                // `Ctrl` 与 `6` 的组合等同于 `Ctrl-^`，不论是否按住 `Shift`。
                if ctrl && c == '6' {
                    return Some(VimKey {
                        modifiers: Modifiers {
                            control: true,
                            ..Modifiers::NONE
                        },
                        kind: KeyKind::Char('^'),
                    });
                }
                return Some(VimKey {
                    modifiers: Modifiers { alt: false, ..mods },
                    kind: KeyKind::Char(c.to_ascii_lowercase()),
                });
            }
            // 其余的按键以产生的字符识别，`Shift` 与 `Alt` 已体现在字符中；`Alt` 产生的非 ASCII
            // 字符不是布局所致，不按物理键位取字符。
            let c = if latin && !typed.is_ascii() && !modifiers.alt_key() {
                match crate::keymap::us_char(physical) {
                    Some(c) if modifiers.shift_key() => super::us_shifted(c),
                    Some(c) => c,
                    None => typed,
                }
            } else {
                typed
            };
            Some(VimKey::char(c))
        }
        _ => None,
    }
}
