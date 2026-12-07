---
title: UI Layer
topics: [architecture, ui]
sources:
  - {id: main-window-py, type: file, path: ui/main_window.py}
  - {id: search-panel-py, type: file, path: ui/search_panel.py}
  - {id: results-panel-py, type: file, path: ui/results_panel.py}
  - {id: content-search-panel-py, type: file, path: ui/content_search_panel.py}
  - {id: dialogs-py, type: file, path: ui/dialogs.py}
  - {id: keyboard-shortcuts-py, type: file, path: ui/keyboard_shortcuts.py}
  - {id: main-py, type: file, path: main.py}
---

# UI Layer

The UI layer is composed of Tkinter widgets built with `ttkbootstrap` for
modern theming. The application window is created at 950x700 in `main.py` and
set to 950x750 in `ExcelFinderApp.__init__` (`ui/main_window.py`), with manual
resizing enabled and a "flatly" theme applied in `main.py` [@main-py]
[@main-window-py]. The window grows to 950x800 once filename results are displayed, but only
if its current height is below 800. `main.py` centers the window on screen using its measured
dimensions.

## Component Hierarchy

```
ExcelFinderApp (main_window.py)
├── SearchPanel (search_panel.py)
│   ├── Folder selection (listbox + add/remove/reset)
│   ├── Filename keywords input
│   ├── Date range selectors (with calendar dialogs)
│   ├── Exclude keywords input
│   └── Search/Cancel buttons
├── ContentSearchPanel (content_search_panel.py)
│   ├── Content keywords input
│   ├── Case sensitivity checkbox
│   ├── Refresh Selection button
│   ├── Selection status label
│   └── Search button (disabled until files selected)
├── ResultsPanel (results_panel.py)
│   ├── Action buttons (Select/Deselect All, Export)
│   ├── Quick filter entry
│   └── Treeview (sortable, context menu, double-click to open)
├── Progress bar (hidden by default)
└── Status bar (bottom)
```

## ExcelFinderApp

The main application class (`ExcelFinderApp`) coordinates all UI components
[@main-window-py]:

- Manages the `cancel_event` shared with search engines
- Maintains `filename_search_active` and `content_search_active` flags
- Handles window close with confirmation if a search is running
- Dispatches search operations to background threads
- Finalizes results, updates UI state, and wires result export through the
  [export manager](export-manager)

## SearchPanel

Collects search criteria [@search-panel-py]:

- **Folder selection**: Listbox with add/remove/reset buttons. Persists
  search paths to [config manager](config-manager) JSON. Defaults to Desktop
  and Downloads.
- **Filename keywords**: Comma-separated input field
- **Date range**: Start/end date entries with calendar dialogs
  (`CalendarDialog` from `tkcalendar`)
- **Exclude keywords**: Comma-separated input for directory exclusion
- **Search/Cancel buttons**: Search button triggers the filename search;
  Cancel button becomes enabled during search

## ResultsPanel

Displays filename search results [@results-panel-py]:

- **Treeview** with columns: File Name, Path, Modified Date
- **Sortable columns**: Click headers to sort ascending/descending
- **Context menu**: Right-click for Open File, Open Containing Folder,
  Copy File Path
- **Double-click**: Opens file with system default application
- **Quick filter**: An entry labeled "Quick Filter:" is present, but it is not
  wired to any filter handler (the code comments it "Quick filtering temporarily
  simplified"); `_apply_quick_filter()` exists but is never called, so typing in
  the entry does nothing. Ctrl+L still focuses the entry.
- **Selection**: Multi-select with Select All/Deselect All buttons

## ContentSearchPanel

Controls content search on selected files [@content-search-panel-py]:

- **Keywords input**: Comma-separated keywords for content matching
- **Case sensitivity**: Checkbox to toggle case-sensitive search
- **Selection status**: Shows count of selected files
- **Refresh Selection**: Button that re-checks the current treeview selection
  and force-enables the search button, with a confirmation message
- **Search button**: Disabled until files are selected; triggers content search

## Dialogs

- `CalendarDialog`: Modal date picker using `tkcalendar.Calendar` [@dialogs-py]
- `ContentResultsDialog`: Displays content search results in a styled
  Text widget with color-coded tags for keywords, sheets, cells, and errors

## Keyboard Shortcuts

Registered in `ExcelFinderApp._setup_keyboard_shortcuts()` [@main-window-py]:

| Shortcut | Action |
|----------|--------|
| Ctrl+Enter | Start filename search |
| Escape | Cancel current search |
| Ctrl+A | Select all results |
| Ctrl+D | Deselect all results |
| Ctrl+E | Export filename results |
| Ctrl+O | Open selected file |
| Ctrl+F | Open containing folder |
| Ctrl+L | Focus quick filter |
| F1 | Show keyboard shortcuts help |

A `KeyboardShortcutsManager` class exists in `ui/keyboard_shortcuts.py` with the
same bindings [@keyboard-shortcuts-py], but it is never imported or instantiated
in `main_window.py`, so those bindings are dead code. The shortcuts are registered directly in
`ExcelFinderApp._setup_keyboard_shortcuts()`.

## Window Close Behavior

When the user closes the window:

1. If a search is active, a confirmation dialog appears
2. If confirmed, `cancel_event.set()` signals cancellation
3. The application waits 100ms for threads to respond, then shuts down
4. The content search executor is gracefully shut down
5. Configuration is saved
6. The window is destroyed

This prevents data loss during active searches while allowing clean shutdown.

See also: [Search Flow](search-flow), [Threading Model](threading-model), [Excel Processing](excel-processing).
