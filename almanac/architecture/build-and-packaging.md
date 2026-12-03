---
title: Build and Packaging
topics: [architecture, packaging]
sources:
  - {id: spec-file, type: file, path: FindingExcellence.spec}
  - {id: main-py, type: file, path: main.py}
  - {id: build-dist-bat, type: file, path: build_dist.bat}
  - {id: dev-bat, type: file, path: dev.bat}
  - {id: install-executable-bat, type: file, path: install_executable.bat}
  - {id: github-actions-yml, type: file, path: .github/workflows/build.yml}
  - {id: requirements-txt, type: file, path: requirements.txt}
---

# Build and Packaging

FindingExcellence is distributed as a standalone Windows executable using
PyInstaller. The build process creates an isolated virtual environment,
installs dependencies, and packages the application with all required files.

## Build Scripts

### Development (`dev.bat`)

Creates a virtual environment if needed, installs dependencies from
`build_resources/requirements.txt`, and runs `main.py` [@dev-bat]:

```bat
dev.bat
```

The venv is created at `<project_root>/venv`.

**Build note:** `build_resources/` is absent from the repository. `dev.bat` and `install_executable.bat` reference `build_resources\requirements.txt` (and `build_resources\build.bat`), so both scripts currently fail; the working build path is `build_dist.bat` and the GitHub Actions workflow (`.github/workflows/build.yml`), which install from root `requirements.txt`.

### Distribution Build (`build_dist.bat`)

Creates an isolated build venv, installs dependencies, and runs PyInstaller [@build-dist-bat]:

```bat
build_dist.bat
```

The build venv is created at `<project_root>/build_venv`. Output goes to
`dist/FindingExcellence/`.

### Installation Script (`install_executable.bat`)

A user-facing installer that [@install-executable-bat]:
1. Finds Python (checks PATH, Program Files, AppData)
2. Verifies Python 3.6+ is installed
3. Installs dependencies
4. Calls `build_resources/build.bat` to create the executable

## PyInstaller Specification

The file `FindingExcellence.spec` defines the build [@spec-file]:

- **Input**: `main.py`
- **Pathex**: Project root
- **Binaries**: Collected from numpy and pandas via `collect_all()`
- **Datas**: `resources/` folder (contains icons)
- **Hidden imports**: `ttkbootstrap` (plus `ttkbootstrap.themes` and
  `ttkbootstrap.style`), `PIL` (plus `PIL.Image`), `openpyxl`, `xlrd`,
  `tkcalendar`, `babel.numbers`, plus numpy and pandas hidden imports
- **Output**: `FindingExcellence.exe` with embedded icon
- **Options**: No console window (`console=False`), UPX compression enabled

The spec file handles the "module loaded twice" error by collecting all numpy
and pandas binaries and data files explicitly.

## CI/CD Pipeline

GitHub Actions workflow (`.github/workflows/build.yml`) [@github-actions-yml]:

- **Trigger**: Push to `main` branch or manual workflow dispatch
- **Environment**: `windows-latest` with Python 3.11
- **Steps**:
  1. Checkout code
  2. Set up Python 3.11
  3. Install dependencies from `requirements.txt`
  4. Build executable with PyInstaller
  5. Upload `dist/FindingExcellence/` as artifact (30-day retention)

## Runtime Dependencies

From `requirements.txt` [@requirements-txt]:

| Package | Version | Purpose |
|---------|---------|---------|
| pandas | 2.2.3 | Excel file reading (xlrd/openpyxl engines) |
| openpyxl | 3.1.5 | Direct Excel file reading |
| tkcalendar | 1.6.1 | Calendar widget for date selection |
| xlrd | 2.0.1 | Legacy .xls file support |
| ttkbootstrap | 1.10.1 | Modern Tkinter theming |
| pyinstaller | 6.13.0 | Application packaging |

## Icon Handling

The icon is embedded by PyInstaller through the `icon=` field in
`FindingExcellence.spec`, pointing at `resources/FindingExcellence_new_logo_1.ico`
[@spec-file]. At runtime, `main.py` also loads the icon with
`root.iconbitmap(...)`, resolving the path to `sys._MEIPASS` for a frozen
PyInstaller build or the source directory otherwise, and skips loading if the
`.ico` is missing [@main-py].

On Windows, `main.py` additionally calls
`ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID('FindingExcellence.App.1.0')`, which sets the taskbar AppUserModelID so the application groups correctly on the taskbar; it does not set the icon itself.

See also: [Threading Model](threading-model), [UI Layer](ui-layer).

## Build Output

Successful builds produce:

```
dist/
  FindingExcellence/
    FindingExcellence.exe
    (bundled dependencies and resources)
```

The executable is self-contained and requires no Python installation to run.
