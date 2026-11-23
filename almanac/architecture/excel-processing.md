---
title: Excel Processing
topics: [architecture, search]
sources:
  - {id: excel-processor-py, type: file, path: core/excel_processor.py}
  - {id: content-search-py, type: file, path: core/content_search.py}
---

# Excel Processing

The `ExcelProcessor` class handles reading Excel files through multiple
strategies, falling back gracefully when the primary method fails. It
supports `.xls`, `.xlsx`, `.xlsm`, and `.csv` formats [@excel-processor-py].

## Strategy Selection

`ExcelProcessor.diagnose_excel_file()` first reads the file extension, then
chooses a strategy branch from it [@excel-processor-py]:

- **`.xls` files** skip the openpyxl steps and read directly with pandas' xlrd
  engine. If the `xlrd` package is not installed, diagnosis returns an error
  instead of falling through.
- **`.xlsx`, `.xlsm`, and `.csv` files** try strategies in order:
  1. Direct openpyxl `read_only=True` — fastest, uses up to 50x less memory for
     large files.
  2. Pandas with the openpyxl engine — fallback when openpyxl's `read_only`
     mode fails.
  3. Text-based fallback — last resort for corrupted files. Reads the file as
     UTF-8 text and wraps it in a `SimpleTextWrapper` that mimics the Excel
     workbook interface.

Each strategy logs its attempt and error, allowing diagnostics to trace which
branch succeeded or failed. `.csv` files take this same branch and typically
resolve via the text fallback, since neither openpyxl nor pandas-with-openpyxl
reads them.

## Content Search

`ExcelProcessor.search_content()` processes files through the diagnosis
strategies and then iterates over cells to find keyword matches [@content-search-py]:

- For **pandas DataFrames**: iterates `df.iterrows()` and `row_series` to
  access cell values by column index, converting to Excel-style cell
  references (e.g., "A1").
- For **openpyxl Workbooks**: iterates `sheet.iter_rows()` and accesses
  `cell.value` directly.
- For **SimpleTextWrapper**: the wrapper exposes `sheetnames`, so
  `search_content` treats it like an openpyxl workbook and matches the single
  mock cell raw text against the keywords.

Results are returned as a list of dictionaries with keys:
- `keyword` — the matched keyword (original case)
- `sheet` — the sheet name
- `cell` — Excel cell reference (e.g., "B3")
- `value` — the cell content

## Cancellation

The `search_content()` method accepts an optional `cancel_event` parameter.
It checks this event:
- Before processing each sheet
- Every 50 rows within a sheet

This allows the content search to respond to cancellation requests without
waiting for an entire file to finish processing.

## Error Handling

See also: [Search Flow](search-flow), [Threading Model](threading-model).

If diagnosis fails, the result includes an `error` key with a descriptive
message. If content search encounters an exception during processing, it
logs the error and returns an error entry rather than crashing.
