pub mod search;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use rayon::prelude::*;
use search::{FileHit, FileMatches, FileQuery};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

/// Cancel flag of the search in progress.
#[derive(Default)]
struct Current(Mutex<Arc<AtomicBool>>);

impl Current {
    fn start(&self) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        *self.0.lock().unwrap() = flag.clone();
        flag
    }
}

#[tauri::command]
fn default_folders(app: AppHandle) -> Vec<String> {
    [app.path().download_dir(), app.path().desktop_dir()]
        .into_iter()
        .filter_map(Result::ok)
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

#[tauri::command]
async fn find_files(
    app: AppHandle,
    current: State<'_, Current>,
    query: FileQuery,
) -> Result<Vec<FileHit>, String> {
    let cancel = current.start();
    tauri::async_runtime::spawn_blocking(move || {
        search::find_files(&query, &cancel, |scanned, found| {
            let _ = app.emit("scan-progress", (scanned, found));
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn search_contents(
    app: AppHandle,
    current: State<'_, Current>,
    paths: Vec<String>,
    keywords: Vec<String>,
    case_sensitive: bool,
) -> Result<Vec<FileMatches>, String> {
    if keywords.iter().all(|k| k.trim().is_empty()) {
        return Err("Enter at least one keyword".into());
    }
    let cancel = current.start();
    tauri::async_runtime::spawn_blocking(move || {
        // Few threads: each open workbook holds its shared strings in memory.
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(4)
            .build()
            .map_err(|e| e.to_string())?;
        let done = AtomicUsize::new(0);
        let total = paths.len();
        Ok(pool.install(|| {
            paths
                .par_iter()
                .filter_map(|path| {
                    if cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    let result = search::search_file(path, &keywords, case_sensitive, &cancel);
                    let n = done.fetch_add(1, Ordering::Relaxed) + 1;
                    let _ = app.emit("content-progress", (n, total));
                    (!result.matches.is_empty() || result.error.is_some()).then_some(result)
                })
                .collect()
        }))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn cancel_search(current: State<'_, Current>) {
    current.0.lock().unwrap().store(true, Ordering::Relaxed);
}

#[tauri::command]
fn open_file(app: AppHandle, path: String) -> Result<(), String> {
    // Only spreadsheets: the webview must not be able to launch anything else.
    let ext = std::path::Path::new(&path)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !search::EXTENSIONS.contains(&ext.as_str()) {
        return Err("Not a spreadsheet file".into());
    }
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn reveal_file(app: AppHandle, path: String) -> Result<(), String> {
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn export_files(path: String, files: Vec<FileHit>) -> Result<(), String> {
    search::export_files(&path, &files)
}

#[tauri::command]
fn export_matches(path: String, results: Vec<FileMatches>) -> Result<(), String> {
    search::export_matches(&path, &results)
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Current::default())
        .invoke_handler(tauri::generate_handler![
            default_folders,
            find_files,
            search_contents,
            cancel_search,
            open_file,
            reveal_file,
            export_files,
            export_matches
        ])
        .run(tauri::generate_context!())
        .expect("error while running FindingExcellence");
}
