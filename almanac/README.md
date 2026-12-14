---
title: FindingExcellence
topics: [architecture]
sources:
  - {id: repo-readme, type: file, path: README.md}
  - {id: search-panel-py, type: file, path: ui/search_panel.py}
  - {id: main-py, type: file, path: main.py}
  - {id: excel-processor-py, type: file, path: core/excel_processor.py}
  - {id: spec-file, type: file, path: FindingExcellence.spec}
  - {id: github-actions-yml, type: file, path: .github/workflows/build.yml}
---

# FindingExcellence

FindingExcellence is a Windows desktop application that searches for Excel files
on a computer and optionally scans their contents for keywords [@repo-readme]. It targets users
who need to locate specific data across many `.xls`, `.xlsx`, `.xlsm`, or `.csv`
files [@excel-processor-py] on their Desktop and Downloads folders by default
[@search-panel-py]; the search folders are configurable and persist across sessions
via the [config manager](architecture/config-manager).

The application is built with Python and Tkinter (via `ttkbootstrap` for theming)
[@main-py], packaged as a standalone executable with PyInstaller
[@spec-file], and built in CI through GitHub Actions [@github-actions-yml].

## Reading Order

New agents should read the pages in this order:

1. **[Threading Model](architecture/threading-model)** — the queue + polling
   pattern the application is built around: keeping the Tkinter main thread
   responsive while long searches run in background threads.

2. **[Search Flow](architecture/search-flow)** — the two-phase search workflow
   (filename search, then content search). This is the user-facing behavior.

3. **[Excel Processing](architecture/excel-processing)** — how Excel files are
   read through multiple strategies (openpyxl, pandas, xlrd, text fallback)
   and how content search iterates over cells.

4. **[UI Layer](architecture/ui-layer)** — the widget hierarchy, keyboard
   shortcuts, and window close behavior.

5. **[Build and Packaging](architecture/build-and-packaging)** — how the
   application is built, packaged with PyInstaller, and distributed.

6. **[Config Manager](architecture/config-manager)** — how user search
   folders persist across sessions in a single JSON file.

7. **[Export Manager](architecture/export-manager)** — how search results are
   exported to CSV or text files.

8. **[Logging](architecture/logging)** — where the application writes its log
   file (`finding_excellence.log`) and the working-directory gotcha that makes
   the log location depend on where the program is launched from.

9. **[Threading Pattern](decisions/threading-pattern)** — the decision behind
   the queue + polling pattern: why the application does not use callbacks or
   async/await, and the constraints future work must preserve.

## What This Wiki Covers

- **Decisions**: Why the application uses a queue + polling pattern instead of
  callbacks or async/await ([Threading Pattern](decisions/threading-pattern)).
- **Flows**: The two-phase search workflow from user input to displayed results
  ([Search Flow](architecture/search-flow)).
- **Invariants**: No Tkinter calls outside the main thread
  ([Threading Model](architecture/threading-model)).
- **Gotchas**: PyInstaller's "module loaded twice" error, cross-thread Tkinter
  safety, the Excel file format fallback chain, and log/config files written to
  the working directory
  ([Build and Packaging](architecture/build-and-packaging),
  [Logging](architecture/logging), [Config Manager](architecture/config-manager)).
