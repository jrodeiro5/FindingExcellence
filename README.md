<div align="center">

<img src="assets/logo.png" alt="FindingExcellence" height="200">

**Find spreadsheets by name. Search inside every cell.**

One fast Tauri 2 + Rust desktop app for Windows, macOS and Linux.<br>
Search `.xlsx`, `.xlsm`, `.xls` and `.csv` files with exact sheet and cell references.

[![Release](https://img.shields.io/github/v/release/jrodeiro5/FindingExcellence?color=4d7c0f)](https://github.com/jrodeiro5/FindingExcellence/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/jrodeiro5/FindingExcellence/build.yml?branch=main&label=build)](https://github.com/jrodeiro5/FindingExcellence/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-4d7c0f)](LICENSE)
![Tauri 2](https://img.shields.io/badge/Tauri%202-Rust-24C8DB?logo=tauri&logoColor=white)

[See it work](#see-it-work) · [Features](#features) · [Install](#install) · [Screenshots](#screenshots) · [Shortcuts](#keyboard-shortcuts) · [Develop](#develop)

</div>

## See it work

Select your folders, filter spreadsheets by name or date, then search inside their cells. Matching keywords are highlighted with the exact sheet and cell address.

<p align="center">
  <img src="assets/demo.gif" alt="FindingExcellence workflow: select matching files, then search cell contents with highlighted sheet and cell results" width="90%">
</p>

## Features

| | |
|---|---|
| **Fast Rust engine** | Reads `.xlsx`, `.xlsm`, `.xls` and `.csv` files with `calamine` (streaming for `.xlsx`). Unreadable files are reported, never skipped silently. |
| **Folder & name filters** | Search Downloads and Desktop by default or add any folder. Filter by included/excluded words and modification date range. |
| **Cell content search** | Search inside selected files (or all listed ones). Every match shows the sheet name, cell address and highlighted snippet. |
| **Quick actions & export** | Open a file, reveal it in its folder, copy its path, or export file lists and content matches to CSV or text. |
| **Cancellable & bounded** | Cancel long searches at any time. Each file lists up to 1,000 matches, and the table renders the first 2,000 files. |

## Install

Download the latest installer from [Releases](https://github.com/jrodeiro5/FindingExcellence/releases) or from the CI artifacts of a build.

| Platform | Packages | First launch note (unsigned builds) |
|---|---|---|
| **Windows** | `.exe` / `.msi` | SmartScreen warns on first run — choose *More info* → *Run anyway*. |
| **macOS** | Universal `.dmg` (Apple Silicon & Intel) | After the first blocked launch, allow it in *System Settings* → *Privacy & Security*. |
| **Linux** | `.deb`, `.rpm`, `.AppImage` | Standard install; make `.AppImage` executable if needed. |

## Screenshots

<table>
  <tr>
    <td align="center"><strong>Windows — file selection</strong></td>
    <td align="center"><strong>Windows — content matches</strong></td>
  </tr>
  <tr>
    <td><img src="assets/screenshot-windows-main.png" alt="FindingExcellence on Windows showing folder sidebar, filters and selected spreadsheet files"></td>
    <td><img src="assets/screenshot-windows-results.png" alt="FindingExcellence on Windows showing highlighted cell matches across CSV and XLSX files"></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><strong>Linux — content matches</strong></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="assets/screenshot-linux-results.png" alt="FindingExcellence on Linux showing highlighted cell matches across CSV and XLSX files" width="75%"></td>
  </tr>
</table>

## Keyboard shortcuts

`Ctrl` on Windows and Linux, `Cmd` or `Ctrl` on macOS.

| Keys | Action |
|---|---|
| Ctrl+Enter | Find files |
| Esc | Cancel search, close results |
| Ctrl+A / Ctrl+D | Select all / none |
| Ctrl+O | Open selected file |
| Ctrl+F | Show in folder |
| Ctrl+E | Export file list |
| Ctrl+L | Focus the filter |
| F1 | Show shortcuts |

## Develop

Needs Rust, Node 24, pnpm and the [Tauri system dependencies](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev                       # run
(cd src-tauri && cargo test)         # engine tests
pnpm tauri build                     # installers in src-tauri/target/release/bundle
```

UI tests (Linux and Windows only, WebDriver does not exist for the macOS WebView):

```sh
cargo install tauri-driver --locked
pnpm tauri build --debug --no-bundle
node e2e/run.mjs
```

Pushing a `v*` tag builds all platforms and creates a draft release.

## License

MIT
