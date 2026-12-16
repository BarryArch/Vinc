<p align="center">
  <img src="./crates/winc-app/assets/icon.svg" alt="vinc" width="128" />
</p>

<h1 align="center">Vinc</h1>

<p align="center">
  <b>Vim 的一眨眼，终端的灵魂。</b><br>
  带着 Vim 与终端气质的 Winc 分支，基于其轻量 Rust 内核。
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

> **Vinc** 是 [Winc](https://github.com/DEEIX-AI/Winc) 的 fork，为生活在 Vim 和终端里的人重塑：模态编辑、一等公民的集成终端、键盘驱动且类 TTY 的工作流，基于 Winc 的轻量 Rust 编辑器内核。
>
> 本 fork 仓库：[BarryArch/Vinc](https://github.com/BarryArch/Vinc)。crate 名（`winc-*`）、环境变量（`WINC_*`）和 `.winc-project` 文件扩展名有意保留上游命名，方便继续合并 Winc 的更新。

## 本 fork 的改进

Vinc 是围绕特定方向维护的 Winc fork，在上游基础上主要做了这些改动：

- **Vim 模式**
  - 插入模式下连续按 `jk` 可以退出插入模式。
  - 输入 `:s` 替换命令时会先在缓冲区中实时预览替换结果，确认后才真正应用。
  - 查找默认启用 smart case：全小写模式忽略大小写，含有大写字母时转为区分大小写（仍可通过 `vim.ignoreCase`、`vim.smartCase` 覆盖）。
- **LSP 与补全**
  - 补全列表改为模糊匹配并打分，前缀、连续字符和词首匹配优先级更高，列表会高亮命中的字符。
  - 未连接语言服务器时，会从当前缓冲区出现过的词中补全，并同样高亮匹配字符。
  - 新增 `lsp.clangdDiagnostics` 开关，可隐藏 clangd 诊断并清掉已有标记。
  - 新增补全列表独立的字体和字号设置（`editor.completionFont`、`editor.completionSize`）。
- **搜索、导航与工作区**
  - 「在文件中查找」以 `Ctrl+F` 打开时会占满整个窗口；再按一次 `Ctrl+F` 或按 `Esc` 关闭，最大化时隐藏多余的关闭按钮。
  - 大纲标题行增加符号筛选框。
  - `Ctrl+J` / `Ctrl+K` 可在补全列表、快速打开面板、搜索结果/对话框和设置项之间上下移动。
  - Windows 上支持把 `.lnk` 快捷方式拖进窗口来打开目标文件或目录，最近列表显示快捷方式名称。
  - 项目配置、运行配置、代码片段和插件覆盖配置保存在项目的 `.cache/` 目录，而不是 `.winc/`。
- **语言支持**
  - 支持 Qt qmake 项目文件（`.pro`、`.pri`、`.prf`、`.qmake.conf`、`.qmake.stash`），使用专门的内嵌语法规则。
- **Fork 标识**
  - 可执行文件改名为 `vinc`（Windows 下为 `vinc.exe`），使用独立的应用程序标识（`com.vinc.editor`）和单独的用户配置目录（`vinc`，不再与 `winc` 共用）。
  - 调整了应用图标的内边距，使 Windows 与 macOS 上的显示更一致。

为了继续方便地合并 Winc 的更新，crate 名（`winc-*`）、环境变量（`WINC_*`）、终端辅助进程名和 `.winc-project` 文件扩展名仍保留上游命名。

## 继承自 Winc 的功能

Vinc 基于 [Winc](https://github.com/DEEIX-AI/Winc)：Rust 编辑器内核、`limn` 语法引擎、LSP 客户端、预览能力（Markdown 公式与 Mermaid、图片、SVG、PDF/LaTeX、Word 文档、表格）、Git 集成、内置终端、SSH 远程与 WSL 支持、插件系统、主题和多语言界面均来自上游。完整功能列表和文档请查看[上游 README](https://github.com/DEEIX-AI/Winc)。

> 上游 Winc 发布的性能测试数据是为 Winc 测得的，Vinc 不会以自身名义复述或认领这些性能结果。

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
vinc -a .               # 将当前目录添加到当前窗口
vinc file.rs:12:5       # 打开文件并跳到指定的行和列
vinc --wait file        # 等标签页关闭后再退出，例如作为 Git 的编辑器
cargo build 2>&1 | vinc -   # 读取标准输入
```

打包发布时，启动器会把 `vinc` 加入 `PATH`；便携 ZIP 不会。macOS 上在菜单栏选择「Vinc → 安装 vinc 命令…」，或在命令面板中运行「Shell 命令：安装 vinc 命令」；AppImage 请使用命令面板。

macOS 上的应用由系统启动，不继承 shell 的环境变量；需要保留时使用 `vinc --new-instance`。

## 从源代码构建

需要 Rust 1.99.1，`rust-toolchain.toml` 会自动选用工具链。

```bash
cargo run --release                 # 构建并运行
cargo run --release -- <路径>        # 打开文件或目录
```

版本同步、签名配置和发布流程见[发布说明](release/README.md)。

## 开发

```bash
cargo xtask test                    # 在 macOS 和 Linux 上只测和 HEAD 相比改动涉及的 crate
cargo xtask test --all              # 在 macOS 和 Linux 上测试整个 workspace
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

在 Windows 上，运行 `cargo test --workspace --locked --no-fail-fast` 测试整个 workspace。

界面由 Rust 编写，窗口用 winit，渲染由 [CPUI](https://github.com/DEEIX-AI/cpui) 的渲染层 `cpui-render` 在 CPU 上完成。

代码按 crate 分层：

| crate | 职责 |
| --- | --- |
| `winc-core` | 文本、编辑、撤销、差异等与界面无关的基础 |
| `winc-syntax` | 语法高亮：内置 `limn` 语法与运行时混合 DFA 语言定义 |
| `winc-search` | 项目搜索、`.gitignore` 与 `files.exclude` 过滤、后台搜索工作线程 |
| `winc-lsp` | 语言服务器协议客户端、服务生命周期与协议类型 |
| `winc-editor` | 文档、文件树、Git、格式化等编辑器逻辑 |
| `winc-emoji` | Emoji 元数据与查找表 |
| `winc-vim` | Vim 模式的无界面部分：按键记法、命令表、命令的解析与求值 |
| `winc-backend` | 文件系统的访问入口，区分本机路径与远端主机上的路径 |
| `winc-server` | 运行在远端主机上的服务进程，经 SSH 为本机执行文件操作 |
| `winc-watch` | 在文件所在的机器上监视目录（WSL 发行版内、远端主机上） |
| `winc-preview` | 图片、SVG、Markdown、PDF、Word 文档、表格预览 |
| `winc-typeset` | Markdown 预览的排版 |
| `winc-pty` | 终端仿真和伪终端的辅助进程 |
| `winc-config` | 配置和状态文件 |
| `winc-i18n` | 界面文案（Fluent 语言包） |
| `winc-version` | 产品版本号，取自 `VERSION` 文件 |
| `winc-app` | 应用本体：窗口、事件、各个界面 |
| `vinc` | 可执行文件的入口，只调用 `winc-app` |
| `xtask` | 开发自动化：测试、基准、打包 |

## 上游

Vinc 是 [Winc](https://github.com/DEEIX-AI/Winc) 的 fork，原项目版权归 Chenyme 与 DEEIX AI（2026）所有，感谢上游作者的贡献。上游链接：[winc.si](https://winc.si)、[Discord](https://discord.gg/6jd567tUkH)、[Telegram](https://t.me/deeix_chat)、[DEEIX AI](https://deeix.com)。

为了便于合并上游更新，crate 与模块名（`winc-*`、`winc_*`）、`WINC_*` 环境变量、终端辅助进程名以及 `.winc-project` 扩展名均保留上游命名。

## 许可证

Vinc 与 Winc 一样，以 [GNU General Public License v3.0 or later](LICENSE)（GPL-3.0-or-later）授权；Winc 0.2.0 之前的版本以 Apache License 2.0 授权。另见 [NOTICE](NOTICE)。
