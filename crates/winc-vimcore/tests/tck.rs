//! Phase A：用 `vimcore` 自带的宿主契约测试验证缓冲区与宿主的适配。

use vimcore::{VimBuffer, VimBufferMut};
use winc_vimcore::Buffer;
use winc_vimcore::host::Host;

#[test]
fn buffer_edit_contract_passes() {
    let mut buffer = Buffer::default();
    vimcore::tck::buffer_edit_contract(&mut buffer).unwrap();
}

#[test]
fn engine_smoke_contract_passes() {
    let mut buffer = Buffer::default();
    let mut host = Host::default();
    vimcore::tck::engine_smoke_contract(&mut buffer, &mut host).unwrap();
}

#[test]
fn undo_group_closure_contract_passes() {
    let mut buffer = Buffer::default();
    vimcore::tck::undo_group_closure_contract(&mut buffer).unwrap();
}

#[test]
fn read_only_contracts_pass() {
    let mut buffer = Buffer::new(vimcore::tck::READONLY_PROBE_TEXT);
    vimcore::tck::readonly_contract(&mut buffer).unwrap();

    let buffer = Buffer::new(vimcore::tck::READONLY_PROBE_TEXT);
    vimcore::tck::readonly_pipeline_contract(&buffer).unwrap();
}

#[test]
fn multibyte_offsets_round_trip() {
    let text = "a中b👩‍💻c\r\nd";
    let mut buffer = Buffer::new(text);
    assert_eq!(buffer.slice(0..buffer.len()), text);

    let mut offset = 0;
    for expected in text.chars() {
        let at = buffer.char_at(offset);
        assert_eq!(at, Some(expected));
        let width = at.unwrap().len_utf8();
        assert_eq!(buffer.prev_char_offset(offset + width), Some(offset));
        offset += width;
    }
    assert_eq!(buffer.char_at(offset), None);
    assert_eq!(buffer.prev_char_offset(0), None);

    // 在字符中间给出位置时对齐到字符起点，不会切开多字节字符。
    let at = text.find('中').unwrap();
    buffer.insert_text(at + 1, "X");
    assert!(buffer.slice(0..buffer.len()).contains("X中"));
}
