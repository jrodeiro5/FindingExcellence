# FindingExcellence

Find spreadsheets by name, then search inside them. Windows, macOS and Linux, same app.

![FindingExcellence](resources/FindingExcellence_new_logo.png)

## Features

- Search `.xlsx`, `.xlsm`, `.xls` and `.csv` files in any folders (Downloads and Desktop by default)
- Filter by filename keywords, excluded words and modification date
- Search cell contents of the selected files (or all listed ones); results give sheet and cell address
- Open a file, show it in its folder, copy its path
- Export file lists and matches to CSV or text
- Cancel long searches; files that cannot be read are reported, not skipped silently

Each file lists at most 1000 matches, and the table draws the first 2000 files.

## Install

Download from [Releases](https://github.com/jrodeiro5/FindingExcellence/releases). The builds are not code-signed:

- **Windows**: SmartScreen warns on first run. Choose *More info* → *Run anyway*.
- **macOS**: after the first blocked launch, allow it in *System Settings* → *Privacy & Security*.
- **Linux**: use the `.deb`, `.rpm` or `.AppImage`.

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
