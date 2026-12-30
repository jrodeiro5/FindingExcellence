//! Search engine. No Tauri types here so it can be tested on its own.

use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use calamine::{open_workbook, Data, DataRef, Reader, Xls, Xlsx};
use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

pub const EXTENSIONS: [&str; 4] = ["xlsx", "xlsm", "xls", "csv"];
/// Matches kept per file; the result says when it was cut.
pub const MAX_MATCHES_PER_FILE: usize = 1000;
const SKIPPED_DIRS: [&str; 2] = ["node_modules", "__MACOSX"];

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FileQuery {
    pub folders: Vec<String>,
    pub keywords: Vec<String>,
    pub exclude: Vec<String>,
    pub case_sensitive: bool,
    /// YYYY-MM-DD, inclusive.
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHit {
    pub name: String,
    pub path: String,
    pub modified: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellMatch {
    pub keyword: String,
    pub sheet: String,
    pub cell: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileMatches {
    pub path: String,
    pub matches: Vec<CellMatch>,
    pub truncated: bool,
    pub error: Option<String>,
}

fn fold(s: &str, case_sensitive: bool) -> String {
    if case_sensitive {
        s.to_string()
    } else {
        s.to_lowercase()
    }
}

/// Trimmed, non-empty keywords paired with their comparison form.
fn prepare(keywords: &[String], case_sensitive: bool) -> Vec<(String, String)> {
    keywords
        .iter()
        .map(|k| k.trim())
        .filter(|k| !k.is_empty())
        .map(|k| (k.to_string(), fold(k, case_sensitive)))
        .collect()
}

fn parse_date(s: &Option<String>) -> Result<Option<NaiveDate>, String> {
    match s.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(v) => NaiveDate::parse_from_str(v, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| format!("Invalid date: {v} (use YYYY-MM-DD)")),
    }
}

fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub fn find_files(
    query: &FileQuery,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize),
) -> Result<Vec<FileHit>, String> {
    let start = parse_date(&query.start_date)?;
    let end = parse_date(&query.end_date)?;
    if let (Some(s), Some(e)) = (start, end) {
        if e < s {
            return Err("End date cannot be before start date".into());
        }
    }
    let folders: Vec<PathBuf> = query
        .folders
        .iter()
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .collect();
    if folders.is_empty() {
        return Err("No valid search folders".into());
    }
    let cs = query.case_sensitive;
    let keywords = prepare(&query.keywords, cs);
    let exclude = prepare(&query.exclude, cs);
    let excluded = |name: &str| {
        let name = fold(name, cs);
        exclude.iter().any(|(_, k)| name.contains(k.as_str()))
    };

    let mut seen = HashSet::new();
    let mut hits = Vec::new();
    let mut scanned = 0;
    for folder in folders {
        let walker = WalkDir::new(&folder).into_iter().filter_entry(|e| {
            // The chosen folder itself is never filtered out.
            if e.depth() == 0 {
                return true;
            }
            let name = e.file_name().to_string_lossy();
            let hidden_dir = e.file_type().is_dir()
                && (name.starts_with('.') || SKIPPED_DIRS.contains(&name.as_ref()));
            !hidden_dir && !excluded(&name)
        });
        // Unreadable entries are skipped, the rest of the tree is still searched.
        for entry in walker.filter_map(Result::ok) {
            if cancel.load(Ordering::Relaxed) {
                return Ok(hits);
            }
            if !entry.file_type().is_file() {
                continue;
            }
            scanned += 1;
            if scanned % 200 == 0 {
                progress(scanned, hits.len());
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            // "~$" are Excel lock files, "._" are macOS resource forks.
            if name.starts_with("~$")
                || name.starts_with("._")
                || !EXTENSIONS.contains(&extension(entry.path()).as_str())
            {
                continue;
            }
            let folded = fold(&name, cs);
            if !keywords.is_empty() && !keywords.iter().any(|(_, k)| folded.contains(k.as_str())) {
                continue;
            }
            let modified: Option<DateTime<Local>> = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .map(DateTime::from);
            if start.is_some() || end.is_some() {
                let Some(date) = modified.map(|m| m.date_naive()) else {
                    continue;
                };
                if start.is_some_and(|s| date < s) || end.is_some_and(|e| date > e) {
                    continue;
                }
            }
            let path = entry.path().to_string_lossy().into_owned();
            if seen.insert(path.clone()) {
                hits.push(FileHit {
                    name,
                    path,
                    modified: modified
                        .map(|m| m.format("%Y-%m-%d %H:%M:%S").to_string())
                        .unwrap_or_else(|| "Unknown".into()),
                });
            }
        }
    }
    progress(scanned, hits.len());
    Ok(hits)
}

/// Zero-based (row, column) to A1 notation.
pub fn cell_name(row: u32, col: u32) -> String {
    let mut letters = Vec::new();
    let mut n = col + 1;
    while n > 0 {
        n -= 1;
        letters.push(b'A' + (n % 26) as u8);
        n /= 26;
    }
    letters.reverse();
    format!("{}{}", String::from_utf8_lossy(&letters), row + 1)
}

fn date_text(value: calamine::ExcelDateTime) -> String {
    match value.as_datetime() {
        Some(d) if d.time() == chrono::NaiveTime::MIN => d.format("%Y-%m-%d").to_string(),
        Some(d) => d.format("%Y-%m-%d %H:%M:%S").to_string(),
        None => value.as_f64().to_string(),
    }
}

fn data_text(value: &Data) -> String {
    match value {
        Data::Empty => String::new(),
        Data::DateTime(d) => date_text(*d),
        other => other.to_string(),
    }
}

fn data_ref_text(value: &DataRef) -> String {
    match value {
        DataRef::SharedString(s) => (*s).to_string(),
        DataRef::String(s) => s.clone(),
        DataRef::DateTime(d) => date_text(*d),
        DataRef::Empty => String::new(),
        other => data_text(&Data::from(other.clone())),
    }
}

struct Matcher<'a> {
    keywords: &'a [(String, String)],
    case_sensitive: bool,
    cancel: &'a AtomicBool,
    out: FileMatches,
}

impl Matcher<'_> {
    /// Returns false when the file should not be read further.
    fn check(&mut self, sheet: &str, row: u32, col: u32, value: &str) -> bool {
        if self.cancel.load(Ordering::Relaxed) {
            return false;
        }
        if value.is_empty() {
            return true;
        }
        let folded = fold(value, self.case_sensitive);
        if let Some((keyword, _)) = self
            .keywords
            .iter()
            .find(|(_, k)| folded.contains(k.as_str()))
        {
            if self.out.matches.len() == MAX_MATCHES_PER_FILE {
                self.out.truncated = true;
                return false;
            }
            self.out.matches.push(CellMatch {
                keyword: keyword.clone(),
                sheet: sheet.to_string(),
                cell: cell_name(row, col),
                value: value.to_string(),
            });
        }
        true
    }

    fn xlsx(&mut self, path: &Path) -> Result<(), String> {
        let mut book: Xlsx<_> =
            open_workbook(path).map_err(|e: calamine::XlsxError| e.to_string())?;
        for sheet in book.sheet_names() {
            // Chart and dialog sheets have no cells.
            let mut cells = match book.worksheet_cells_reader(&sheet) {
                Ok(cells) => cells,
                Err(calamine::XlsxError::NotAWorksheet(_)) => continue,
                Err(e) => return Err(e.to_string()),
            };
            while let Some(cell) = cells.next_cell().map_err(|e| e.to_string())? {
                let (row, col) = cell.get_position();
                if !self.check(&sheet, row, col, &data_ref_text(cell.get_value())) {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    fn xls(&mut self, path: &Path) -> Result<(), String> {
        let mut book: Xls<_> =
            open_workbook(path).map_err(|e: calamine::XlsError| e.to_string())?;
        for sheet in book.sheet_names() {
            let range = book.worksheet_range(&sheet).map_err(|e| e.to_string())?;
            let Some((first_row, first_col)) = range.start() else {
                continue;
            };
            for (row, col, value) in range.used_cells() {
                let (row, col) = (first_row + row as u32, first_col + col as u32);
                if !self.check(&sheet, row, col, &data_text(value)) {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    fn csv(&mut self, path: &Path) -> Result<(), String> {
        let open = || {
            File::open(path)
                .map(BufReader::new)
                .map_err(|e| e.to_string())
        };
        // Excel writes ";" in locales with a decimal comma.
        let mut first = Vec::new();
        open()?
            .read_until(b'\n', &mut first)
            .map_err(|e| e.to_string())?;
        let count = |c: u8| first.iter().filter(|&&b| b == c).count();
        let delimiter = b";\t"
            .iter()
            .copied()
            .find(|&d| count(d) > count(b','))
            .unwrap_or(b',');
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .delimiter(delimiter)
            .from_reader(open()?);
        let mut record = csv::ByteRecord::new();
        let mut row = 0;
        while reader
            .read_byte_record(&mut record)
            .map_err(|e| e.to_string())?
        {
            for (col, field) in record.iter().enumerate() {
                let text = String::from_utf8_lossy(field);
                let text = text.trim_start_matches('\u{feff}');
                if !self.check("CSV", row, col as u32, text) {
                    return Ok(());
                }
            }
            row += 1;
        }
        Ok(())
    }
}

pub fn search_file(
    path: &str,
    keywords: &[String],
    case_sensitive: bool,
    cancel: &AtomicBool,
) -> FileMatches {
    let keywords = prepare(keywords, case_sensitive);
    let mut matcher = Matcher {
        keywords: &keywords,
        case_sensitive,
        cancel,
        out: FileMatches {
            path: path.to_string(),
            ..Default::default()
        },
    };
    let file = Path::new(path);
    // A damaged workbook must not take the whole search down.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        match extension(file).as_str() {
            "xlsx" | "xlsm" => matcher.xlsx(file),
            "xls" => matcher.xls(file),
            "csv" => matcher.csv(file),
            other => Err(format!("Unsupported file type: {other}")),
        }
    }))
    .unwrap_or_else(|_| Err("The file is damaged and could not be read".into()));
    matcher.out.error = result.err();
    matcher.out
}

/// Spreadsheets run text starting with these as formulas.
fn safe_cell(value: &str) -> String {
    if value.starts_with(['=', '+', '-', '@', '\t', '\r']) && value.parse::<f64>().is_err() {
        format!("'{value}")
    } else {
        value.to_string()
    }
}

fn csv_file(path: &str, rows: impl IntoIterator<Item = Vec<String>>) -> Result<(), String> {
    use std::io::Write;
    let mut file = File::create(path).map_err(|e| e.to_string())?;
    // BOM so Excel reads UTF-8.
    file.write_all("\u{feff}".as_bytes())
        .map_err(|e| e.to_string())?;
    let mut writer = csv::Writer::from_writer(file);
    for row in rows {
        writer
            .write_record(row.iter().map(|v| safe_cell(v)))
            .map_err(|e| e.to_string())?;
    }
    writer.flush().map_err(|e| e.to_string())
}

pub fn export_files(path: &str, files: &[FileHit]) -> Result<(), String> {
    let header = ["File Name", "Full Path", "Modified Date"].map(String::from);
    csv_file(
        path,
        std::iter::once(header.to_vec()).chain(
            files
                .iter()
                .map(|f| vec![f.name.clone(), f.path.clone(), f.modified.clone()]),
        ),
    )
}

/// CSV when the path ends in .csv, readable text otherwise.
pub fn export_matches(path: &str, results: &[FileMatches]) -> Result<(), String> {
    if extension(Path::new(path)) == "csv" {
        let header = ["File Path", "Keyword", "Sheet", "Cell", "Value"].map(String::from);
        let rows = results.iter().flat_map(|r| {
            let error = r.error.as_ref().map(|e| {
                vec![
                    r.path.clone(),
                    "ERROR".into(),
                    String::new(),
                    String::new(),
                    e.clone(),
                ]
            });
            r.matches
                .iter()
                .map(|m| {
                    vec![
                        r.path.clone(),
                        m.keyword.clone(),
                        m.sheet.clone(),
                        m.cell.clone(),
                        m.value.clone(),
                    ]
                })
                .chain(error)
        });
        return csv_file(path, std::iter::once(header.to_vec()).chain(rows));
    }
    let mut text = String::new();
    for r in results {
        text += &format!("File: {}\n", r.path);
        for m in &r.matches {
            text += &format!("  '{}' in {}!{}: {}\n", m.keyword, m.sheet, m.cell, m.value);
        }
        if r.truncated {
            text += &format!("  Only the first {MAX_MATCHES_PER_FILE} matches are listed\n");
        }
        if let Some(e) = &r.error {
            text += &format!("  ERROR: {e}\n");
        }
        text += "\n";
    }
    std::fs::write(path, text).map_err(|e| e.to_string())
}
