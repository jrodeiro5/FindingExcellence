# CLAUDE.md

FindingExcellence: desktop search for spreadsheets (file names, then cell contents). Tauri 2 + Rust, one code base for Windows, macOS and Linux. `AGENTS.md` is a symlink to this file.

## Layout

- `src-tauri/src/search.rs`: engine (find, read cells, export). No Tauri types; tested by `src-tauri/tests/search.rs`.
- `src-tauri/src/lib.rs`: Tauri commands, progress events, cancellation.
- `ui/`: plain HTML, CSS, JS. No framework, no bundler; uses `window.__TAURI__`.
- `e2e/run.mjs`: WebDriver test of the built app (Linux, Windows).

## Commands

```sh
pnpm install
pnpm tauri dev
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
pnpm tauri build
```

## Rules

- File names and cell values are untrusted: render with `textContent`, never `innerHTML`.
- `open_file` and `reveal_file` accept spreadsheet extensions only.
- CSV exports must keep the formula-injection guard (`safe_cell`).
- Never drop results silently: caps (`MAX_MATCHES_PER_FILE`, `MAX_ROWS`) are shown to the user, read errors are reported per file.
- Actions are pinned to commit SHAs.
