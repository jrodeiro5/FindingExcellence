---
title: Logging
topics: [architecture, logging]
sources:
  - {id: logging-module, type: file, path: utils/logging_setup.py}
  - {id: main-py, type: file, path: main.py}
---

# Logging

The application configures logging once at startup. `main.py` calls
`utils.logging_setup.setup_logging()` before creating the Tkinter window
[@main-py], then logs the application version, Python version, working
directory, and icon load result through the returned logger.

## Log Output

`setup_logging()` in `utils/logging_setup.py` configures a logger named
`finding_excellence` that writes to two handlers [@logging-module]:

- A file handler writing to `finding_excellence.log` with a timestamped,
  module-qualified format.
- A console `StreamHandler` with a short level/message format.

## Log File Location Gotcha

`LOG_FILE = "finding_excellence.log"` is a relative path, so the log is written
to the current working directory rather than next to the code — the same class
of gotcha as the [config file](config-manager). Under a one-file PyInstaller
build the working directory is the launch directory, so where the log ends up
depends on where the program is launched from, not where it is installed.

## Logging in Search

Searches run in background threads and log through the shared
`finding_excellence` logger, so the [Threading Model](threading-model)
and the search engines rely on logging for diagnostics when a search fails or is
cancelled.
