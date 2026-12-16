<p align="center">
  <img src="./crates/winc-app/assets/icon.svg" alt="vinc" width="128" />
</p>

<h1 align="center">Vinc</h1>

<p align="center">
  <b>The wink of Vim, the soul of the terminal.</b><br>
  A Vim- and terminal-flavored fork of Winc.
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

> **Vinc** is a fork of [Winc](https://github.com/DEEIX-AI/Winc) for people who live in Vim and the terminal: modal editing, a first-class integrated terminal, and a keyboard-driven, TTY-inspired workflow — in a desktop editor that still starts in the blink of an eye.
>
> This fork lives at [BarryArch/Vinc](https://github.com/BarryArch/Vinc). Crate names (`winc-*`), environment variables (`WINC_*`) and the `.winc-project` file extension are intentionally kept from upstream so that updates from Winc can still be merged.

## Overview

vinc is a desktop editor built with Rust and [CPUI](https://github.com/DEEIX-AI/cpui), our own UI toolkit. It starts in about a tenth of a second, stays light with large files open, and responds to every keystroke and scroll at once.

Vinc is pronounced /wɪŋk/, like *wink*. 

A blink takes 100–400 ms; Vinc goes from a cold start to its first frame in 95 ms, ready in the wink of an eye.

| Measure | Result |
| --- | --- |
| Cold start to first frame | 95 ms |
| Memory with a 100 MB file open | 35 MB |
| Opening a 3.9 GB file with 41 million lines | 154 ms |
| Keystroke to frame | 1.0 ms |
| Frame time while scrolling | 0.6 ms |

Measured on macOS; results vary with hardware and system load.

## Features

| Area | Capabilities |
| --- | --- |
| Editing | Multiple cursors, find and replace, split panes, native input methods, smooth scrolling in gigabyte-sized files, and a Vim mode that also works in previews, the file tree, and Git logs |
| Syntax | Highlighting for common programming, markup, data, and configuration languages, with lightweight go-to-definition and find usages that need no language server |
| Formatting | Whole-file formatting through rustfmt, Prettier, Black, Ruff, gofmt, and other external tools |
| Preview | Markdown with math and Mermaid diagrams, images, SVG, PDF and LaTeX (macOS and Windows), Word documents, and spreadsheets, with the source one click away |
| Git | Side-by-side diffs with word-level highlights, all uncommitted changes in one tab, staging by hunk, committing selected lines, push, a commit graph, and blame |
| Project | A file tree, quick open, and project search that follows `.gitignore`, in the sidebar or a dialog, with results as a list or a tree |
| Terminal | An integrated terminal with split panes and tab groups that loads project Python environments automatically; save run configurations in `.cache/run.json`, or run the current Python or shell script in the terminal |
| Remote | Experimental SSH remote: edit, search, format, use Git, and open terminals in folders on Linux, macOS and Windows hosts; on Windows, open folders in WSL distributions |
| Interface | Sixteen built-in light and dark themes, your own themes from JSON files, and a complete interface in English and Simplified Chinese |
| Modules | Git, the terminal, and SSH remote can each be turned off; the start page sets up appearance, theme, language, and modules on first launch |
| Updates | Signed in-app updates on all three platforms, with the release notes shown after each update |

On touchscreens, tap to press buttons and place the caret, double-tap to select a word, swipe to scroll, drag scrollbars and dividers, and hold for 500 ms to open the context menu. On Windows, the title bar and window edges also respond to touch, with the same snapping as the mouse.

Image, SVG, and PDF previews zoom with Ctrl (⌘ on macOS) and the wheel, a pinch, or Ctrl/⌘ with `+`, `-`, and `0`, keeping the point under the pointer in place. Scroll or drag to pan, and double-click to fit the window again.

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
vinc file.rs:12:5       # open a file at a line and column
vinc --wait file        # wait until the tab closes, for example as the Git editor
cargo build 2>&1 | vinc -   # read standard input
```

The Windows installers and packages put `vinc` on `PATH`; the portable ZIP does not. On macOS, run **Shell Command: Install vinc Command** from the command palette; for the AppImage, use the command palette.

On macOS the app is launched by the system and does not inherit the environment of your shell. Run `vinc --new-instance` to keep it.

## Building from Source

Vinc builds with Rust 1.99.1; `rust-toolchain.toml` selects the toolchain automatically.

```bash
cargo build --release -p winc      # builds target/release/vinc
cargo run --release -- <path>      # build and run
```

For versioning, signing configuration and release workflows, see [Releasing Winc](release/README.md).

## Development

```bash
cargo xtask test                    # test the crates changed since HEAD on macOS and Linux
cargo xtask test --all              # test the whole workspace on macOS and Linux
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo xtask bench                   # measure startup, memory, and scrolling against budgets
```

On Windows, use `cargo test --workspace --locked --no-fail-fast` to test the whole workspace.

The interface is written in Rust. Windows come from winit, and rendering is done on the CPU by [CPUI](https://github.com/DEEIX-AI/cpui)'s renderer, `cpui-render`. On macOS, frames are written directly to an IOSurface.

The workspace is split into crates by responsibility:

| Crate | Responsibility |
| --- | --- |
| `vinc-core` | Text, editing, undo, and diffing, independent of the interface |
| `vinc-syntax` | Syntax highlighting: language definitions compiled ahead of time into DFA tables |
| `vinc-editor` | Editor logic: documents, file tree, search, Git, and formatting |
| `vinc-vim` | Vim mode without the interface: key notation, the command table, parsing, and evaluation |
| `vinc-backend` | File system access for local paths and for paths on remote hosts |
| `vinc-server` | The server process that runs on a remote host and serves file operations over SSH |
| `vinc-watch` | Watches folders on the machine that holds them (WSL distributions, remote hosts) |
| `vinc-preview` | Previews for images, SVG, Markdown, PDF, Word documents, and spreadsheets |
| `vinc-typeset` | Layout for the Markdown preview |
| `vinc-pty` | Terminal emulation and the pseudo-terminal helper process |
| `vinc-config` | Configuration and state files |
| `vinc-i18n` | Interface strings (Fluent bundles) |
| `vinc-version` | The product version, read from the `VERSION` file |
| `vinc-app` | The application: windows, events, and views |
| `vinc` | The executable's entry point, which only calls into `vinc-app` |
| `xtask` | Development automation: tests, benchmarks, and packaging |

## Upstream

Vinc is a fork of [Winc](https://github.com/DEEIX-AI/Winc), Copyright 2026 Chenyme and DEEIX AI. All credit for the original project belongs to its authors. Upstream links: [winc.si](https://winc.si), [Telegram](https://t.me/deeix_chat), [DEEIX AI](https://deeix.com).

The crate and module names (`winc-*`, `winc_*`), the `WINC_*` environment variables, the terminal helper binaries and the `.winc-project` file extension are kept from upstream to keep merging upstream changes simple.

## License

Vinc, like Winc, is licensed under the [GNU General Public License, version 3](LICENSE) or (at your option) any later version. Versions of Winc before 0.2.0 were released under the Apache License, Version 2.0. See [NOTICE](NOTICE).
