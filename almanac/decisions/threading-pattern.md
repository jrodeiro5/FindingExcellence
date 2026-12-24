---
title: Threading Pattern (Queue + Polling)
topics: [decisions, search]
sources:
  - {id: main-py, type: file, path: main.py}
  - {id: file-search-py, type: file, path: core/file_search.py}
  - {id: content-search-py, type: file, path: core/content_search.py}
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
widgets. A single shared `threading.Event` (`cancel_event`) is checked by both
engines so a running search can stop early [@file-search-py] [@content-search-py].
Executor cleanup is a separate path — `ContentSearch.shutdown()` cancels pending
futures and calls `shutdown(wait=False, cancel_futures=True)`, falling back to
plain `shutdown(wait=False)` when `cancel_futures` is unsupported [@content-search-py].
The full mechanics live in [Threading Model](../architecture/threading-model).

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
