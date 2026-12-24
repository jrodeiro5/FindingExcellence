---
title: Threading Model
topics: [architecture, search]
sources:
  - {id: main-py, type: file, path: main.py}
  - {id: file-search-py, type: file, path: core/file_search.py}
  - {id: content-search-py, type: file, path: core/content_search.py}
  - {id: main-window-py, type: file, path: ui/main_window.py}
---

# Threading Model

FindingExcellence uses a **queue + polling pattern** to keep the Tkinter main
thread responsive while long-running searches execute in background threads
[@main-window-py]. The pattern lives in `ExcelFinderApp` (`ui/main_window.py`):
it creates a `threading.Event` (`cancel_event`) and a `queue.Queue`, and polls
with `root.after(100, ...)`. `main.py` is a thin entry point that constructs the
app and runs `root.mainloop()` [@main-py] -- it contains none of the threading
logic. Tkinter is not thread-safe, so no Tkinter calls occur outside the main
thread.

## Filename Search: Queue + Polling

The `ExcelFinderApp` maintains a `threading.Event` (`cancel_event`) shared with
both search engines, and a `queue.Queue` (`_status_queue`) for status messages
from the filename search thread [@main-window-py].

The filename search runs in a daemon thread created in `ExcelFinderApp._start_filename_search()` [@main-window-py]; the search itself is `FileSearch.search_by_filename()` [@file-search-py]:

```
background thread                          main thread
─────────────                              ───────────
FileSearch.search_by_filename(...)
  status_callback(msg)
    → queue.put(msg)
                                       while not complete:
                                         poll queue
                                         update status_var
                                         root.after(100, poll)
```

The main thread calls `root.after(100, self._poll_filename_search_complete)`
recursively, draining the queue and checking `_filename_search_complete`. When
the search finishes, it calls `_update_results_and_finalize_filename_search()`
to populate the Treeview and show the content search panel [@main-window-py].

No Tkinter widgets are touched from the background thread. Status updates go
through the queue, and the final result assignment uses plain instance variables
(no Tkinter calls).

## Content Search: ThreadPoolExecutor

The content search uses `concurrent.futures.ThreadPoolExecutor` with a dynamic
worker count of `max(1, os.cpu_count() // 2)`. The `max(1, ...)` guard keeps
at least one worker when `os.cpu_count()` returns `1`. The background thread
(`ExcelFinderApp._run_content_search`) submits all file search tasks inside
`ContentSearch.search_files_contents()` and iterates over
`as_completed(futures, timeout=1)` to collect results [@content-search-py].

Progress is reported via a callback that schedules Tkinter updates on the main
thread using `root.after(0, ...)`. This defers the widget update to the next
event loop iteration, avoiding cross-thread Tkinter calls.

The executor is lazily created (not in `__init__`) and explicitly shut down in
`ContentSearch.shutdown()`, which detects via signature inspection whether `cancel_futures` is supported and falls back to a plain `shutdown(wait=False)` otherwise.

## Cancellation

Both search phases respect a single `cancel_event`:

- **Filename search**: the background thread checks `cancel_event.is_set()`
  periodically during directory walking and breaks early. The polling loop does
  not check the flag; it finalizes when the background thread sets the complete
  flag, passing `cancel_event.is_set()` as the `cancelled` argument to the
  finalize step.
- **Content search**: the thread checks the flag before processing each file
  (`_process_single_file` returns early) and the `as_completed` loop stops when
  it is set. Executor cleanup is separate: `ContentSearch.shutdown()` cancels
  pending futures and calls `shutdown(wait=False, cancel_futures=True)`.

The UI reflects cancellation in the status bar: the filename search reports how
many files were found before stopping, and the content search reports that the
partial results are shown rather than discarded.

## Thread Safety

The application avoids shared mutable state between threads except for:

- `cancel_event` — a `threading.Event`, inherently thread-safe
- `_status_queue` — a `queue.Queue`, thread-safe by design
- `_filename_search_complete` — set only from the background thread after the
  search finishes; read only from the main thread during polling
- `_filename_search_results` and `_filename_search_error` — set only from the
  background thread; read only from the main thread after completion

No locks are needed because the ownership model is clear: the background
thread writes, the main thread reads.

See also: [Search Flow](search-flow), [UI Layer](ui-layer), [Threading Pattern](../decisions/threading-pattern).
