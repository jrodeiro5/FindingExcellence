use std::path::Path;
use std::sync::atomic::AtomicBool;

use finding_excellence_lib::search::*;
use rust_xlsxwriter::{Chart, ChartType, ExcelDateTime, Format, Workbook};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn workbook(path: &Path, cells: &[(u32, u16, &str)]) {
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    for &(row, col, value) in cells {
        sheet.write(row, col, value).unwrap();
    }
    book.save(path).unwrap();
}

fn search(path: &Path, keyword: &str) -> FileMatches {
    search_file(
        path.to_str().unwrap(),
        &words(&[keyword]),
        false,
        &AtomicBool::new(false),
    )
}

fn cells(result: &FileMatches) -> Vec<String> {
    result.matches.iter().map(|m| m.cell.clone()).collect()
}

#[test]
fn a1_names() {
    assert_eq!(cell_name(0, 0), "A1");
    assert_eq!(cell_name(9, 25), "Z10");
    assert_eq!(cell_name(0, 26), "AA1");
    assert_eq!(cell_name(0, 702), "AAA1");
}

// The old macOS app skipped row 1 and reported every cell one row off.
#[test]
fn first_row_and_real_addresses() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.xlsx");
    workbook(&path, &[(0, 0, "Needle header"), (41, 3, "a needle")]);
    assert_eq!(cells(&search(&path, "needle")), ["A1", "D42"]);
}

#[test]
fn data_not_starting_at_a1_keeps_its_address() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.xlsx");
    workbook(&path, &[(4, 2, "needle")]);
    assert_eq!(cells(&search(&path, "needle")), ["C5"]);
}

#[test]
fn numbers_and_dates_match_as_shown() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.xlsx");
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    sheet.write(0, 0, 1250).unwrap();
    let date = ExcelDateTime::from_ymd(2026, 3, 9).unwrap();
    sheet
        .write_datetime_with_format(1, 0, &date, &Format::new().set_num_format("dd/mm/yyyy"))
        .unwrap();
    book.save(&path).unwrap();
    assert_eq!(cells(&search(&path, "1250")), ["A1"]);
    assert_eq!(cells(&search(&path, "2026-03-09")), ["A2"]);
}

#[test]
fn chart_sheets_are_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.xlsx");
    let mut book = Workbook::new();
    book.add_worksheet().write(0, 0, "needle").unwrap();
    let mut chart = Chart::new(ChartType::Line);
    chart.add_series().set_values("Sheet1!$A$1:$A$1");
    book.add_chartsheet().insert_chart(0, 0, &chart).unwrap();
    book.save(&path).unwrap();
    let result = search(&path, "needle");
    assert_eq!(result.error, None);
    assert_eq!(cells(&result), ["A1"]);
}

// The old Windows app stopped after one second and dropped the rest.
#[test]
fn every_match_is_returned_up_to_the_cap() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.csv");
    std::fs::write(&path, "needle\n".repeat(MAX_MATCHES_PER_FILE)).unwrap();
    let all = search(&path, "needle");
    assert_eq!(all.matches.len(), MAX_MATCHES_PER_FILE);
    assert!(!all.truncated);
    std::fs::write(&path, "needle\n".repeat(MAX_MATCHES_PER_FILE + 1)).unwrap();
    assert!(search(&path, "needle").truncated);
}

#[test]
fn csv_with_semicolons_bom_and_latin1() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.csv");
    std::fs::write(&path, b"\xef\xbb\xbfneedle;b\ncaf\xe9;1,5;needle\n").unwrap();
    let result = search(&path, "needle");
    assert_eq!(cells(&result), ["A1", "C2"]);
    assert_eq!(result.matches[0].value, "needle");
}

#[test]
fn case_sensitivity() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.csv");
    std::fs::write(&path, "ÁRBOL\nárbol\n").unwrap();
    assert_eq!(cells(&search(&path, "árbol")), ["A1", "A2"]);
    let exact = search_file(
        path.to_str().unwrap(),
        &words(&["árbol"]),
        true,
        &AtomicBool::new(false),
    );
    assert_eq!(cells(&exact), ["A2"]);
}

#[test]
fn damaged_files_report_an_error() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["bad.xlsx", "bad.xls", "empty.xlsx"] {
        let path = dir.path().join(name);
        std::fs::write(
            &path,
            if name == "empty.xlsx" {
                ""
            } else {
                "not a workbook"
            },
        )
        .unwrap();
        assert!(search(&path, "x").error.is_some(), "{name}");
    }
}

#[test]
fn reads_legacy_xls() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/legacy.xls");
    let result = search(&path, "needle");
    assert_eq!(result.error, None);
    assert_eq!(cells(&result), ["A1", "C5"]);
}

fn find(query: FileQuery) -> Vec<String> {
    let mut names: Vec<String> = find_files(&query, &AtomicBool::new(false), |_, _| {})
        .unwrap()
        .into_iter()
        .map(|f| f.name)
        .collect();
    names.sort();
    names
}

#[test]
fn filename_search_filters() {
    let dir = tempfile::tempdir().unwrap();
    for file in [
        "Report.XLSX",
        "old report.xls",
        "data.csv",
        "notes.txt",
        "~$Report.xlsx",
        "._Report.xlsx",
        "sub/report2.xlsm",
        "archive/report3.xlsx",
        ".hidden/report4.xlsx",
    ] {
        let path = dir.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x").unwrap();
    }
    let folders = words(&[dir.path().to_str().unwrap()]);
    let base = || FileQuery {
        folders: folders.clone(),
        ..Default::default()
    };

    assert_eq!(
        find(base()),
        [
            "Report.XLSX",
            "data.csv",
            "old report.xls",
            "report2.xlsm",
            "report3.xlsx"
        ]
    );
    assert_eq!(
        find(FileQuery {
            keywords: words(&["report"]),
            exclude: words(&["archive", "old"]),
            ..base()
        }),
        ["Report.XLSX", "report2.xlsm"]
    );
    assert_eq!(
        find(FileQuery {
            keywords: words(&["Report"]),
            case_sensitive: true,
            ..base()
        }),
        ["Report.XLSX"]
    );
    assert!(find(FileQuery {
        start_date: Some("2999-01-01".into()),
        ..base()
    })
    .is_empty());
    assert!(find(FileQuery {
        end_date: Some("2000-01-01".into()),
        ..base()
    })
    .is_empty());
    // The same folder twice must not list files twice.
    let twice = [folders.clone(), folders.clone()].concat();
    assert_eq!(
        find(FileQuery {
            folders: twice,
            ..Default::default()
        })
        .len(),
        5
    );
}

#[test]
fn bad_queries_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let folders = words(&[dir.path().to_str().unwrap()]);
    let run = |q: FileQuery| find_files(&q, &AtomicBool::new(false), |_, _| {});
    assert!(run(FileQuery::default()).is_err());
    assert!(run(FileQuery {
        folders: folders.clone(),
        start_date: Some("x".into()),
        ..Default::default()
    })
    .is_err());
    assert!(run(FileQuery {
        folders,
        start_date: Some("2026-02-01".into()),
        end_date: Some("2026-01-01".into()),
        ..Default::default()
    })
    .is_err());
}

#[test]
fn exports_are_safe_to_open_in_a_spreadsheet() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("a.csv");
    std::fs::write(&source, "\"=HYPERLINK(1) needle\",-5 needle,-5\n").unwrap();
    let result = search(&source, "needle");
    let out = dir.path().join("out.csv");
    export_matches(out.to_str().unwrap(), std::slice::from_ref(&result)).unwrap();
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(text.starts_with('\u{feff}'));
    assert!(text.contains("'=HYPERLINK(1) needle"));
    let txt = dir.path().join("out.txt");
    export_matches(txt.to_str().unwrap(), &[result]).unwrap();
    assert!(std::fs::read_to_string(txt).unwrap().contains("CSV!A1"));
}
