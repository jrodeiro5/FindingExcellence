---
title: Search Flow
topics: [architecture, search]
sources:
  - {id: main-py, type: file, path: main.py}
  - {id: file-search-py, type: file, path: core/file_search.py}
  - {id: content-search-py, type: file, path: core/content_search.py}
  - {id: main-window-py, type: file, path: ui/main_window.py}
  - {id: search-panel-py, type: file, path: ui/search_panel.py}
  - {id: results-panel-py, type: file, path: ui/results_panel.py}
  - {id: content-search-panel-py, type: file, path: ui/content_search_panel.py}
---

# Search Flow

FindingExcellence uses a two-phase search workflow [@main-py]:

1. **Filename search** — finds Excel files matching criteria (filename, date range, exclusions)
2. **Content search** — optionally scans file contents for keywords in selected files

The flow is orchestrated by `ExcelFinderApp._start_filename_search()` and
`ExcelFinderApp._start_content_search()` in `ui/main_window.py` [@main-window-py].

## Phase 1: Filename Search

The user provides:
- Folder paths (default: Desktop and Downloads)
- Filename keywords (comma-separated)
- Optional date range (start/end)
- Optional exclusion keywords
- Case sensitivity option

`SearchPanel._search_by_filename()` validates input and calls the callback
`on_filename_search` in `ExcelFinderApp` [@search-panel-py]. This triggers [@file-search-py]:

1. `ExcelFinderApp._start_filename_search()` clears previous results, disables UI,
   and starts a background thread
2. The background thread runs `FileSearch.search_by_filename()` with a status
   callback that pushes messages to a thread-safe queue
3. The main thread polls via `root.after(100, self._poll_filename_search_complete)`
   to update the UI without blocking

`FileSearch.search_by_filename()` walks directories recursively, filtering by:
- File extension (`.xls`, `.xlsx`, `.xlsm`, `.csv`)
- Filename keywords (case-sensitive or insensitive)
- Date range (modification time)
- Exclusion keywords (directory names)

Results are tuples of `(filename, full_path, formatted_date)` and displayed in a `ResultsPanel` Treeview [@results-panel-py].

## Phase 2: Content Search

After filename search completes, if files were found:
1. The `ContentSearchPanel` becomes visible [@content-search-panel-py]
2. User selects files from the results Treeview
3. User enters content keywords and clicks "Search Selected File Contents"

`ExcelFinderApp._start_content_search()` starts another background thread that:
1. Calls `ContentSearch.search_files_contents()` with selected files and keywords [@content-search-py]
2. Uses a `ThreadPoolExecutor` with `max(1, os.cpu_count() // 2)` workers
3. Polls futures as they complete, updating a progress bar
4. Collects results into a dictionary: `file_path -> list[findings]`

Each finding includes:
- `keyword` — the matched keyword
- `sheet` — Excel sheet name
- `cell` — cell reference (e.g., "A1")
- `value` — cell content (truncated to 200 chars in display)

Results are displayed in a `ContentResultsDialog` with color-coded text tags.

## Cancellation

See also: [Threading Model](threading-model), [Excel Processing](excel-processing), [UI Layer](ui-layer).

Both search phases support cancellation via a shared `threading.Event`:
- `cancel_event.set()` signals cancellation
- `FileSearch` checks `cancel_event.is_set()` periodically during directory walk
- `ContentSearch` checks `cancel_event.is_set()` before processing each file and
  cancels pending futures via `executor.shutdown(cancel_futures=True)`

The UI updates status messages when cancellation occurs, showing how many files
were processed before stopping.
