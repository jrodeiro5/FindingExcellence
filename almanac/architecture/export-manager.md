---
title: Export Manager
topics: [architecture, export]
sources:
  - {id: export-module, type: file, path: utils/export.py}
  - {id: main-window-py, type: file, path: ui/main_window.py}
  - {id: results-panel-py, type: file, path: ui/results_panel.py}
---

# Export Manager

The Export Manager writes search results to disk as CSV or text. It exposes two
static methods, one for filename results and one for content results, and is
reached through the results panel's Export button.

`ExportManager` in `utils/export.py` is instantiated nowhere; both methods are
`@staticmethod`, so callers invoke them directly on the class
[@export-module]. `ExcelFinderApp` wires the methods to the UI through
`_export_filename_results()` and `_export_content_results()`, which open a
`filedialog.asksaveasfilename()` dialog and then call the matching method
[@main-window-py].

## Filename Export

`export_filename_results(results, filepath)` writes a CSV with the header
`["File Name", "Full Path", "Modified Date"]` [@export-module]. The only caller
passes a list of raw tuples (values extracted from the treeview by
`ExcelFinderApp._export_filename_results()`), which the method writes directly.
The item-id branch is a defensive fallback: it reads `.values` from each id, or
`results.item(id, "values")` when `results` looks like a treeview — a shape no
caller passes today.

## Content Export

`export_content_results(results_map, filepath)` chooses the output format from
the file extension: `.csv` produces columns
`["File Path", "Keyword", "Sheet", "Cell", "Value Snippet"]`, while any other
extension produces a human-readable text report [@export-module]. Long values are
truncated at 200 characters in both formats, and single-entry results that carry
an `"error"` key are written as an `ERROR` row or error block instead of being
dropped [@export-module].

## UI Wiring

The Export button in `ResultsPanel` calls a callback that resolves to
`ExcelFinderApp._export_filename_results()`, which extracts the treeview rows
via `results_tree.item(id, "values")` and calls
`ExportManager.export_filename_results()` [@results-panel-py] [@main-window-py].
Note that the callback receives every treeview row (`get_children()`), not only
the selected ones, so the export contains all results regardless of selection.
Content results export through `ExcelFinderApp._export_content_results()` and
`ExportManager.export_content_results()`, triggered after a content search as part of the [search flow](search-flow)
[@main-window-py]. The `ExcelFinderApp` export methods show a message box with the destination
path on success and an error box on failure; the `ExportManager` methods log
the error and return `False` on failure [@export-module] [@main-window-py].

## Dependencies

`ExportManager` depends only on the `csv` and `os` standard-library modules and
on the shape of the data returned by the search engines (tuples for filename
results, a path-to-findings map for content results). It does not touch the
search engines, the queue + polling pattern, or Tkinter directly.
