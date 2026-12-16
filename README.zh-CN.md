<p align="center">
  <img src="./crates/winc-app/assets/icon.svg" alt="vinc" width="128" />
</p>

<h1 align="center">Vinc</h1>

<p align="center">
  <b>Vim 的一眨眼，终端的灵魂。</b><br>
  带着 Vim 与终端气质的 Winc 分支。
</p>

<p align="center">
  <a href="./README.md">English</a> | 简体中文
</p>

<p align="center">
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/License-GPL--3.0--or--later-blue" /></a>
  <a href="https://github.com/DEEIX-AI/cpui"><img alt="Built with CPUI" src="https://img.shields.io/badge/Built%20with-CPUI-6e40c9" /></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-b7410e" />
  <img alt="Platforms" src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Linux%20%7C%20Windows-555" />
</p>

> **Vinc** 是 [Winc](https://github.com/DEEIX-AI/Winc) 的 fork，为生活在 Vim 和终端里的人重塑：模态编辑、一等公民的集成终端、键盘驱动且类 TTY 的工作流——同时依然眨眼间启动。
>
> 本 fork 仓库：[BarryArch/Vinc](https://github.com/BarryArch/Vinc)。crate 名（`winc-*`）、环境变量（`WINC_*`）和 `.winc-project` 文件扩展名有意保留上游命名，方便继续合并 Winc 的更新。

## 概述

vinc 是以 Rust 和自研界面库 [CPUI](https://github.com/DEEIX-AI/cpui) 构建的桌面编辑器：约 0.1 秒启动，打开大文件也保持轻量，每一次输入和滚动都即时响应。

Vinc 读作 /wɪŋk/，同 wink（眨眼）。

一次眨眼约 100–400 毫秒，Vinc 从冷启动到首帧显示只需 95 毫秒：眨眼之间，工作区已经就绪。

| 指标 | 结果 |
| --- | --- |
| 冷启动到第一帧 | 95 ms |
| 打开 100 MB 文件时的内存占用 | 35 MB |
| 打开 3.9 GB、4100 万行的文件 | 154 ms |
| 按键到画面更新 | 1.0 ms |
| 滚动时每帧耗时 | 0.6 ms |

在 macOS 上测得，随硬件和系统负载略有不同。

## 功能

| 方面 | 能力 |
| --- | --- |
| 编辑 | 多光标、查找替换、拆分窗格、系统输入法、GB 级文件中流畅滚动，以及可用于预览、文件树和 Git 日志的 Vim 模式 |
| 语法 | 常见编程语言、标记语言、数据和配置格式的高亮，以及不依赖语言服务器的跳转定义和查找用法 |
| 格式化 | 调用 rustfmt、Prettier、Black、Ruff、gofmt 等外部工具格式化整个文件 |
| 预览 | Markdown（含公式和 Mermaid 图）、图片、SVG、PDF 和 LaTeX（macOS 和 Windows）、Word 文档、表格，随时切回源代码 |
| Git | 并排差异（词级高亮）、在一个标签页中查看全部未提交的更改、按块暂存、按行勾选提交、推送、提交图、逐行追溯 |
| 项目 | 文件树、快速打开、遵循 `.gitignore` 的项目搜索，可在侧栏或对话框中使用，结果以列表或树形显示 |
| 终端 | 内置终端，支持拆分窗格和标签页组，自动加载项目内的 Python 虚拟环境；在 `.cache/run.json` 中保存运行配置，或在终端中直接运行当前的 Python、shell 脚本 |
| 远程 | 实验性的 SSH 远程：在 Linux、macOS 和 Windows 主机的目录中编辑、搜索、格式化、使用 Git 和终端；Windows 上可打开 WSL 发行版中的目录 |
| 界面 | 十六套内置的浅色和深色主题，支持用 JSON 文件自定义主题，完整的英文和简体中文界面 |
| 模块 | Git、终端和 SSH 远程均可单独关闭；首次启动时在开始页设置外观、主题、语言和模块 |
| 更新 | 三个平台都有签名的应用内更新，更新后可在应用内查看更新日志 |

触摸屏上可点按按钮和定位光标、双击选词、滑动滚动、拖动滚动条和分隔条，长按 500 毫秒打开右键菜单。Windows 上的标题栏和窗口边缘也支持触摸操作，吸附效果与鼠标一致。

图片、SVG 和 PDF 预览可按住 Ctrl（macOS 为 ⌘）滚动、双指捏合，或按 Ctrl/⌘ 加 `+`、`-`、`0` 缩放，鼠标所指的位置保持不动。放大后滚动或拖动查看，双击恢复适应窗口。

## 平台

| 平台 | 要求 | 安装包 |
| --- | --- | --- |
| macOS | macOS 11 及以上，Apple 芯片或 Intel | 磁盘映像 |
| Linux | x86_64 或 ARM64，glibc 2.28 及以上，X11 或 Wayland | AppImage、deb、rpm |
| Windows | Windows 10 1809 及以上，x86_64 或 ARM64 | NSIS、MSI、便携 ZIP |

本 fork 暂未发布预编译安装包，请按下文从源码构建。上游 Winc 可从 [winc.si](https://winc.si/zh-cn/downloads) 和 [GitHub Releases](https://github.com/DEEIX-AI/Winc/releases) 下载。

便携 ZIP 把设置和状态保存在 `vinc.exe` 旁边的 `data` 目录中，没有该目录时保存在用户目录中（`%APPDATA%\vinc`、`%LOCALAPPDATA%\vinc`）。

## 命令行

```bash
vinc .                  # 打开当前目录
vinc file.rs:12:5       # 打开文件并跳到指定的行和列
vinc --wait file        # 等标签页关闭后再退出，例如作为 Git 的编辑器
cargo build 2>&1 | vinc -   # 读取标准输入
```

Windows 安装包和软件包会把 `vinc` 加入 `PATH`；便携 ZIP 不会。macOS 上在命令面板里运行 **Shell 命令：安装 vinc 命令**；AppImage 同样使用命令面板。

macOS 上应用由系统启动，不会继承 shell 的环境变量。运行 `vinc --new-instance` 可以保留当前环境。

## 从源码构建

Vinc 使用 Rust 1.99.1 构建；`rust-toolchain.toml` 会自动选择工具链。

```bash
cargo build --release -p winc      # 生成 target/release/vinc
cargo run --release -- <路径>      # 构建并运行
```

版本号、签名配置和发布流程见 [发布 Winc](release/README.md)。

## 开发

```bash
cargo xtask test                    # 在 macOS 和 Linux 上只测和 HEAD 相比改动涉及的 crate
cargo xtask test --all              # 在 macOS 和 Linux 上测试整个 workspace
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo xtask bench                   # 测启动、内存、滚动，对照性能预算
```

在 Windows 上，运行 `cargo test --workspace --locked --no-fail-fast` 测试整个 workspace。

界面由 Rust 编写，窗口用 winit，渲染由 [CPUI](https://github.com/DEEIX-AI/cpui) 的渲染层 `cpui-render` 在 CPU 上完成。

代码按 crate 分层：

| crate | 职责 |
| --- | --- |
| `vinc-core` | 文本、编辑、撤销、差异等与界面无关的基础 |
| `vinc-syntax` | 语法高亮：语言定义在构建前编译成 DFA 查找表 |
| `vinc-editor` | 文档、文件树、查找、Git、格式化等编辑器逻辑 |
| `vinc-vim` | Vim 模式的无界面部分：按键记法、命令表、命令的解析与求值 |
| `vinc-backend` | 文件系统的访问入口，区分本机路径与远端主机上的路径 |
| `vinc-server` | 运行在远端主机上的服务进程，经 SSH 为本机执行文件操作 |
| `vinc-watch` | 在文件所在的机器上监视目录（WSL 发行版内、远端主机上） |
| `vinc-preview` | 图片、SVG、Markdown、PDF、Word 文档、表格预览 |
| `vinc-typeset` | Markdown 预览的排版 |
| `vinc-pty` | 终端仿真和伪终端的辅助进程 |
| `vinc-config` | 配置和状态文件 |
| `vinc-i18n` | 界面文案（Fluent 语言包） |
| `vinc-version` | 产品版本号，取自 `VERSION` 文件 |
| `vinc-app` | 应用本体：窗口、事件、各个界面 |
| `vinc` | 可执行文件的入口，只调用 `vinc-app` |
| `xtask` | 开发自动化：测试、基准、打包 |

## 上游

Vinc 是 [Winc](https://github.com/DEEIX-AI/Winc) 的 fork，原项目版权归 Chenyme 与 DEEIX AI（2026）所有，感谢上游作者的贡献。上游链接：[winc.si](https://winc.si)、[Telegram](https://t.me/deeix_chat)、[DEEIX AI](https://deeix.com)。

为了便于合并上游更新，crate 与模块名（`winc-*`、`winc_*`）、`WINC_*` 环境变量、终端辅助进程名以及 `.winc-project` 扩展名均保留上游命名。

## 许可证

Vinc 与 Winc 一样，以 [GNU General Public License v3.0 or later](LICENSE)（GPL-3.0-or-later）授权；Winc 0.2.0 之前的版本以 Apache License 2.0 授权。另见 [NOTICE](NOTICE)。
