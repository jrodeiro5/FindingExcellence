---
title: Threading Pattern (Queue + Polling)
topics: [decisions, search]
sources:
  - {id: main-py, type: file, path: main.py}
  - {id: file-search-py, type: file, path: core/file_search.py}
  - {id: content-search-py, type: file, path: core/content_search.py}
  - {id: main-window-py, type: file, path: ui/main_window.py}
---

# Threading Pattern (Queue + Polling)

FindingExcellence keeps the Tkinter main thread responsive during long searches
by running searches in background threads and polling for progress on the main
thread, instead of using callbacks or async/await. This page records that
choice, the constraint that forces it, and what future work must preserve. The
mechanical detail lives in [Threading Model](../architecture/threading-model).

## Context

Two constraints shape the threading design:

- **Tkinter is not thread-safe.** No Tkinter call may run off the main thread,
  so a search thread cannot update widgets or run a completion callback that
  touches the UI.
- **Searches are long-running.** Filename search walks the Desktop and Downloads
  folders recursively; content search reads many Excel files through multiple
  strategies. A blocked main thread would freeze the UI and make cancellation
  impossible.

The application runs a single synchronous Tkinter event loop (main.py) and must
stay responsive (show progress, allow cancel) while these operations run
[@main-py].

## Decision

Background threads perform the work and report through thread-safe primitives;
the main thread polls the Tkinter event loop with `root.after(...)` and updates
widgets.

- Filename search runs in a background thread that pushes status strings to a
  `queue.Queue` via a status callback and checks `cancel_event.is_set()` during
  the directory walk [@file-search-py]. The main thread drains the queue with
  recursive `root.after(100, ...)` calls and populates the Treeview when done
  [@main-window-py].
- Content search runs in a background thread that submits tasks to a
  `concurrent.futures.ThreadPoolExecutor` and collects results with
  `as_completed(futures, timeout=1)`; its progress callback schedules widget
  updates on the main thread with `root.after(0, ...)` [@content-search-py].
- A single shared `threading.Event` (`cancel_event`) provides cancellation. Both
  engines check `cancel_event.is_set()`: the filename search breaks its
  directory walk, and the content search's `_process_single_file` returns early
  and the `as_completed` loop stops [@content-search-py]. Executor cleanup is a
  separate path — `ContentSearch.shutdown()` cancels pending futures and calls
  `shutdown(wait=False, cancel_futures=True)` (falling back to plain
  `shutdown(wait=False)` when `cancel_futures` is unsupported) [@content-search-py].

## Why Not Callbacks or Async/Await

The application implements this with `threading`, `concurrent.futures`, and
`root.after` polling; it does not use `asyncio`. The codebase has no `asyncio`,
`async def`, or `await` anywhere. Because Tkinter's event loop is synchronous,
driving it from an async runner would add a layer the application does not use.
Plain completion callbacks also cannot provide the incremental progress updates
(status every ~200 ms) or the mid-operation cancellation the polling pattern
supports, so polling is used instead.

## Consequences

Future work must preserve the shape:

- Any new long-running operation must run off the main thread and marshal every
  UI update back to the main thread via `root.after` (or a `queue` plus
  polling).
- Cancellation must respect the shared `cancel_event` and expose a way to stop
  early.
- Shared state between threads must be a thread-safe primitive (`queue.Queue`,
  `threading.Event`) or a value written only by the background thread and read
  only after it completes.
