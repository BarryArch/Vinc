//! 读取 Windows 快捷方式（`.lnk` 文件）指向的路径。

// COM 接口调用；每个 `unsafe` 块都有 `// SAFETY:` 说明。
#![allow(unsafe_code)]

use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{HSTRING, Interface, Result};

/// 快捷方式文件的扩展名。
const EXTENSION: &str = "lnk";

/// 读取目标路径的缓冲区长度（UTF-16 码元）：Windows 的路径上限 32767 加上结尾的 NUL。
const PATH: usize = 32_768;

/// 返回 Windows 快捷方式 `path` 指向的路径；`path` 不是快捷方式、读取失败或没有目标时返回
/// `None`。
pub fn shortcut_target(path: &Path) -> Option<PathBuf> {
    let extension = path.extension()?.to_str()?;
    if !extension.eq_ignore_ascii_case(EXTENSION) {
        return None;
    }
    read_target(path)
        .ok()
        .filter(|target| !target.as_os_str().is_empty())
}

/// 读出快捷方式 `path` 的目标路径。
fn read_target(path: &Path) -> Result<PathBuf> {
    // SAFETY: 本线程可能尚未初始化 COM；成功（包括 S_FALSE）后与下面的 `CoUninitialize` 配对。
    // 已经初始化成其他模式时 COM 仍然可用，只是这次不计数。
    let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    // SAFETY: 以下均为已初始化 COM 的线程上的接口调用；传入的文件名在调用期间有效，接口对象由
    // 智能指针持有并在离开作用域时释放。
    let result = unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let file: IPersistFile = link.cast()?;
        file.Load(&HSTRING::from(path.as_os_str()), STGM_READ)?;
        let mut target = vec![0u16; PATH];
        link.GetPath(&mut target, std::ptr::null_mut(), 0)?;
        let end = target.iter().position(|&c| c == 0).unwrap_or(target.len());
        Ok(PathBuf::from(String::from_utf16_lossy(&target[..end])))
    };
    if initialized {
        // SAFETY: 与上面成功的 `CoInitializeEx` 配对。
        unsafe { CoUninitialize() };
    }
    result
}

/// 用 shell 创建一个指向 `target` 的快捷方式 `path`；测试用。
#[cfg(test)]
pub(crate) fn create_shortcut(path: &Path, target: &Path) {
    // SAFETY: 测试线程尚未初始化 COM；成功后返回前调用一次 `CoUninitialize` 配对。
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
        .ok()
        .unwrap();
    // SAFETY: 以下调用在本线程已初始化 COM 之后进行；字符串在调用期间有效，接口对象在离开
    // 作用域时释放。
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
        link.SetPath(&HSTRING::from(target.as_os_str())).unwrap();
        let file: IPersistFile = link.cast().unwrap();
        file.Save(&HSTRING::from(path.as_os_str()), true).unwrap();
    }
    // SAFETY: 与上面成功的 `CoInitializeEx` 配对。
    unsafe { CoUninitialize() };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_target_of_a_shortcut() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("notes.txt");
        std::fs::write(&target, "text").unwrap();
        let link = dir.path().join("Notes.lnk");
        create_shortcut(&link, &target);
        assert_eq!(shortcut_target(&link).as_deref(), Some(target.as_path()));
    }

    #[test]
    fn ignores_files_that_are_not_shortcuts() {
        assert_eq!(shortcut_target(Path::new("C:\\notes.txt")), None);
        assert_eq!(shortcut_target(Path::new("C:\\folder")), None);
    }
}
