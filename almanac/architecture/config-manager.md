---
title: Config Manager
topics: [architecture, config]
sources:
  - {id: config-module, type: file, path: core/config_manager.py}
  - {id: search-panel-py, type: file, path: ui/search_panel.py}
  - {id: main-window-py, type: file, path: ui/main_window.py}
---

# Config Manager

The Config Manager persists user search settings between sessions as a single
JSON file. It is a generic key-value store used by `SearchPanel` to remember
which folders to search and restored on the next run, part of the [search flow](search-flow).

The `ConfigManager` class in `core/config_manager.py` holds a plain dict in
`self.config` and serializes it to `finding_excellence_config.json`
[@config-module]. `ExcelFinderApp` creates one instance in `main_window.py` and
passes it to `SearchPanel`, which reads and writes the `search_folders` key
[@main-window-py] [@search-panel-py].

## Persisted Data

The manager stores a flat JSON object. The only key the application writes is
`search_folders`, a list of folder paths that `SearchPanel` uses as its search
scope on the next run [@search-panel-py].

`SearchPanel._load_initial_paths()` reads `config.get("search_folders")` and
falls back to the default Downloads and Desktop folders when the key is absent,
which happens on first run or when no config file exists [@search-panel-py].
`SearchPanel._save_paths_to_config()` writes the current folder list back with
`config.set("search_folders", ...)` followed by `save_config()` after every add,
remove, or reset action [@search-panel-py].

## When Configuration Is Saved

Configuration is written in two places:

- After every folder change in `SearchPanel` (add, remove, reset), which calls
  `save_config()` immediately [@search-panel-py].
- Once on window close, when `ExcelFinderApp._shutdown_app()` calls
  `self.config_manager.save_config()` before destroying the window
  [@main-window-py].

## File Location Gotcha

`CONFIG_FILE = "finding_excellence_config.json"` is a relative path, so the file
is created in the current working directory rather than next to the code
[@config-module]. PyInstaller does not change the working directory, so under a
frozen build (one-file or one-dir) the config file lands wherever the program
is launched from — not next to the executable or the source tree. The persisted
search folders therefore depend on the launch directory, which can make saved
settings appear to disappear between runs from different folders.

This is the same class of working-directory gotcha as the [logging file location](logging).

## Error Handling

`_load_config()` catches every exception and returns an empty dict, so a
corrupted or unreadable config file is logged but never surfaced to the user, and the app
behaves as on first run [@config-module].
`save_config()` returns `False` on a write failure, but `_shutdown_app()` ignores
the return value, so a failed save is also silent [@config-module] [@main-window-py].

## Dependencies

`ConfigManager` is consumed by `ExcelFinderApp` and `SearchPanel`. It has no
dependency on the search engines or the rest of the UI beyond receiving the
instance at construction.
