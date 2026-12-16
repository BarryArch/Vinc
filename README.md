<p align="center">
  <img src="./crates/winc-app/assets/icon.svg" alt="vinc" width="128" />
</p>

<h1 align="center">Vinc</h1>

<p align="center">
  <b>The wink of Vim, the soul of the terminal.</b><br>
  A Vim- and terminal-flavored fork of Winc, built on its lightweight Rust core.
</p>

<p align="center">
  English | <a href="./README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/License-GPL--3.0--or--later-blue" /></a>
  <a href="https://github.com/DEEIX-AI/cpui"><img alt="Built with CPUI" src="https://img.shields.io/badge/Built%20with-CPUI-6e40c9" /></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-b7410e" />
  <img alt="Platforms" src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Linux%20%7C%20Windows-555" />
</p>

> **Vinc** is a fork of [Winc](https://github.com/DEEIX-AI/Winc) for people who live in Vim and the terminal: modal editing, a first-class integrated terminal, and a keyboard-driven, TTY-inspired workflow, built on Winc's lightweight Rust editor core.
>
> This fork lives at [BarryArch/Vinc](https://github.com/BarryArch/Vinc). Crate names (`winc-*`), environment variables (`WINC_*`) and the `.winc-project` file extension are intentionally kept from upstream so that updates from Winc can still be merged.

## Fork changes

Vinc is maintained as a focused fork of Winc. These are the changes made in this fork on top of upstream:

- **Vim mode**
  - `jk` (in insert mode) leaves insert mode.
  - `:s` substitutions are previewed live in the buffer as you type and applied only when confirmed.
  - Smart-case search is enabled by default: lowercase patterns ignore case while patterns with an uppercase letter become case-sensitive (`vim.ignoreCase` and `vim.smartCase` can still override the defaults).
- **LSP and completion**
  - Completion filtering uses fuzzy matching with scoring for prefix, consecutive and word-boundary matches; matched characters are highlighted in the list.
  - Buffer-word completion is available when no language server is attached, with the same match highlighting.
  - New `lsp.clangdDiagnostics` switch to hide clangd diagnostics and clear existing markers.
  - Separate completion list font and size settings (`editor.completionFont`, `editor.completionSize`).
- **Search, navigation and workspace**
  - Find in Files opens as a full-window dialog with `Ctrl+F`; press `Ctrl+F` again or `Esc` to close it, and the redundant close button is hidden while maximized.
  - The outline header has a symbol filter box.
  - `Ctrl+J` / `Ctrl+K` move through completion lists, pickers, search results/dialogs and settings rows.
  - On Windows, folders and files can be opened from dropped `.lnk` shortcuts, and recent entries show the shortcut's name.
  - Project configuration, run configurations, snippets and plugin overrides live in the project's `.cache/` folder instead of `.winc/`.
- **Languages**
  - Qt qmake project files (`.pro`, `.pri`, `.prf`, `.qmake.conf`, `.qmake.stash`) are supported with a dedicated embedded grammar.
- **Fork identity**
  - The executable is `vinc` (`vinc.exe` on Windows), with its own application identifier (`com.vinc.editor`) and separate user configuration directories (`vinc` instead of `winc`).
  - The app icon has been adjusted for consistent padding on Windows and macOS.

Crate names (`winc-*`), environment variables (`WINC_*`), terminal helper binaries and the `.winc-project` file extension intentionally keep their upstream names so that updates from Winc can continue to be merged.

## Inherited from Winc

Vinc is built on [Winc](https://github.com/DEEIX-AI/Winc): the Rust editor core, `limn` syntax engine, LSP client, previews (Markdown with math and Mermaid, images, SVG, PDF/LaTeX, Word documents, spreadsheets), Git integration, integrated terminal, SSH remote and WSL support, plugin system, themes, and localization all come from upstream. See the [upstream README](https://github.com/DEEIX-AI/Winc) for the full feature list and documentation.

> The performance benchmarks published by upstream Winc were measured for Winc. Vinc does not restate or claim those results under its own name.

## Platforms

| Platform | Requirements | Package |
| --- | --- | --- |
| macOS | macOS 11 or later, Apple silicon or Intel | Disk image |
| Linux | x86_64 or ARM64, glibc 2.28 or later, X11 or Wayland | AppImage, deb, rpm |
| Windows | Windows 10 1809 or later, x86_64 or ARM64 | NSIS, MSI, portable ZIP |

This fork does not publish prebuilt binaries yet; build Vinc from source as shown below. Upstream Winc is available from [winc.si](https://winc.si/downloads) and [GitHub Releases](https://github.com/DEEIX-AI/Winc/releases).

The portable ZIP keeps settings and state in the `data` folder beside `vinc.exe`. Without that folder, they are kept in the user profile (`%APPDATA%\vinc`, `%LOCALAPPDATA%\vinc`).

## Command Line

```bash
vinc .                  # open the current folder
vinc -a .               # add the current folder to the current window
vinc file.rs:12:5       # open a file at a line and column
vinc --wait file        # wait until the tab closes, for example as the Git editor
cargo build 2>&1 | vinc -   # read standard input
```

When packaged, the launchers put `vinc` on `PATH`; the portable ZIP does not. On macOS, choose **Vinc → Install vinc Command…** in the menu bar or run **Shell Command: Install vinc Command** from the command palette; for the AppImage, use the command palette.

On macOS the app is launched by the system and does not inherit the environment of your shell. Run `vinc --new-instance` to keep it.

## Building from Source

vinc builds with Rust 1.99.1; `rust-toolchain.toml` selects the toolchain automatically.

```bash
cargo run --release                 # build and run
cargo run --release -- <path>       # open a file or folder
```

For versioning, signing configuration and release workflows, see [Releasing vinc](release/README.md).

## Development

```bash
cargo xtask test                    # test the crates changed since HEAD on macOS and Linux
cargo xtask test --all              # test the whole workspace on macOS and Linux
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

On Windows, use `cargo test --workspace --locked --no-fail-fast` to test the whole workspace.

The interface is written in Rust. Windows come from winit, and rendering is done on the CPU by [CPUI](https://github.com/DEEIX-AI/cpui)'s renderer, `cpui-render`. On macOS, frames are written directly to an IOSurface.

The workspace is split into crates by responsibility:

| Crate | Responsibility |
| --- | --- |
| `winc-core` | Text, editing, undo, and diffing, independent of the interface |
| `winc-syntax` | Syntax highlighting: built-in `limn` grammars and runtime hybrid-DFA language definitions |
| `winc-search` | Project search, `.gitignore` and `files.exclude` filtering, and background search workers |
| `winc-lsp` | Language Server Protocol client, server lifecycle, and protocol types |
| `winc-editor` | Editor logic: documents, file tree, Git, and formatting |
| `winc-emoji` | Emoji metadata and lookup tables |
| `winc-vim` | Vim mode without the interface: key notation, the command table, parsing, and evaluation |
| `winc-backend` | File system access for local paths and for paths on remote hosts |
| `winc-server` | The server process that runs on a remote host and serves file operations over SSH |
| `winc-watch` | Watches folders on the machine that holds them (WSL distributions, remote hosts) |
| `winc-preview` | Previews for images, SVG, Markdown, PDF, Word documents, and spreadsheets |
| `winc-typeset` | Layout for the Markdown preview |
| `winc-pty` | Terminal emulation and the pseudo-terminal helper process |
| `winc-config` | Configuration and state files |
| `winc-i18n` | Interface strings (Fluent bundles) |
| `winc-version` | The product version, read from the `VERSION` file |
| `winc-app` | The application: windows, events, and views |
| `vinc` | The executable's entry point, which only calls into `winc-app` |
| `xtask` | Development automation: tests, benchmarks, and packaging |

## Upstream

Vinc is a fork of [Winc](https://github.com/DEEIX-AI/Winc), Copyright 2026 Chenyme and DEEIX AI. All credit for the original project belongs to its authors. Upstream links: [winc.si](https://winc.si), [Discord](https://discord.gg/6jd567tUkH), [Telegram](https://t.me/deeix_chat), [DEEIX AI](https://deeix.com).

The crate and module names (`winc-*`, `winc_*`), the `WINC_*` environment variables, the terminal helper binaries and the `.winc-project` file extension are kept from upstream to keep merging upstream changes simple.

## License

Vinc, like Winc, is licensed under the [GNU General Public License, version 3](LICENSE) or (at your option) any later version. Versions of Winc before 0.2.0 were released under the Apache License, Version 2.0. See [NOTICE](NOTICE).
