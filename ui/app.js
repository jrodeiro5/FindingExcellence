const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const dialog = window.__TAURI__.dialog;
const $ = (id) => document.getElementById(id);

// ceiling: the table draws this many rows; virtualise if people need to scroll more.
const MAX_ROWS = 2000;

let folders = [];
let files = [];
let contentResults = [];
const selected = new Set();
let anchor = null;
let sort = { key: "name", up: true };
let busy = false;

const list = (text) => text.split(",").map((s) => s.trim()).filter(Boolean);
const status = (text) => { $("status").textContent = text; };

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

function readStored() {
  try {
    const stored = JSON.parse(localStorage.getItem("folders"));
    return Array.isArray(stored) && stored.length ? stored : null;
  } catch {
    return null;
  }
}

function splitPath(path) {
  const at = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  return at > 0 && at < path.length - 1 ? [path.slice(at + 1), path.slice(0, at)] : [path, ""];
}

function setFolders(next) {
  folders = next;
  localStorage.setItem("folders", JSON.stringify(folders));
  $("folders").replaceChildren(...folders.map((folder) => {
    const item = element("li");
    item.title = folder;
    const [name, parent] = splitPath(folder);
    const label = element("div");
    label.append(element("span", name), element("span", parent, "dim"));
    const remove = $("close-results").cloneNode(true);
    remove.removeAttribute("id");
    remove.setAttribute("aria-label", "Remove " + folder);
    remove.onclick = () => setFolders(folders.filter((f) => f !== folder));
    item.append(label, remove);
    return item;
  }));
}

function addFolder(folder) {
  const value = folder.trim();
  if (!value) return;
  if (folders.includes(value)) return status("That folder is already in the list");
  setFolders([...folders, value]);
  $("folder-path").value = "";
}

function visible() {
  const needle = $("filter").value.toLowerCase();
  const direction = sort.up ? 1 : -1;
  return files
    .filter((f) => !needle || f.path.toLowerCase().includes(needle))
    .sort((a, b) => direction * a[sort.key].localeCompare(b[sort.key]));
}

let searched = false;

function render() {
  const shown = visible();
  $("files").replaceChildren(...shown.slice(0, MAX_ROWS).map((file) => {
    const row = element("tr");
    row.dataset.path = file.path;
    row.title = file.path;
    row.setAttribute("aria-selected", selected.has(file.path));
    const box = element("input");
    box.type = "checkbox";
    box.checked = selected.has(file.path);
    box.setAttribute("aria-label", "Select " + file.name);
    const pick = element("td");
    pick.append(box);
    row.append(pick, element("td", file.name), element("td", splitPath(file.path)[1]), element("td", file.modified.slice(0, 16)));
    return row;
  }));
  $("empty").hidden = shown.length > 0;
  $("empty").textContent = !searched
    ? "Choose folders on the left and press Find files (Ctrl+Enter or ⌘Enter)."
    : files.length
      ? "No file in the list matches that filter."
      : "No spreadsheets found. Check the folders or remove a filter.";
  for (const button of document.querySelectorAll("[data-sort]")) {
    const th = button.parentElement;
    if (button.dataset.sort === sort.key) th.setAttribute("aria-sort", sort.up ? "ascending" : "descending");
    else th.removeAttribute("aria-sort");
  }
  updateButtons();
}

function paintSelection() {
  for (const row of $("files").children) {
    const on = selected.has(row.dataset.path);
    row.setAttribute("aria-selected", on);
    row.querySelector("input").checked = on;
  }
  updateButtons();
}

// Contents are searched in the selection, or in every listed file when nothing is selected.
const targets = () => (selected.size ? files.filter((f) => selected.has(f.path)) : visible()).map((f) => f.path);

function updateButtons() {
  const count = selected.size;
  const shown = visible().length;
  $("search").hidden = busy;
  $("cancel").hidden = !busy;
  const target = count || shown;
  $("search-content").disabled = busy || target === 0;
  $("search-content").textContent = target === 0
    ? "Search contents"
    : `Search ${count ? count + " selected" : "all " + shown} ${target === 1 ? "file" : "files"}`;
  $("count").textContent = !files.length
    ? ""
    : (shown === files.length ? `${files.length} ${files.length === 1 ? "file" : "files"}` : `${shown} of ${files.length}`)
      + (count ? `, ${count} selected` : "");
  $("select-all").checked = shown > 0 && count >= shown;
  $("select-all").indeterminate = count > 0 && count < shown;
  for (const id of ["open", "reveal", "copy"]) $(id).disabled = count === 0;
  $("export-files").disabled = files.length === 0;
}

function select(path, event) {
  const paths = visible().map((f) => f.path);
  const from = paths.indexOf(anchor);
  if (event.shiftKey && from >= 0) {
    const to = paths.indexOf(path);
    for (const p of paths.slice(Math.min(from, to), Math.max(from, to) + 1)) selected.add(p);
  } else {
    if (event.ctrlKey || event.metaKey || event.target.matches("input[type=checkbox]")) {
      selected.has(path) ? selected.delete(path) : selected.add(path);
    } else {
      selected.clear();
      selected.add(path);
    }
    anchor = path;
  }
  paintSelection();
}

function selectAll() {
  for (const f of visible()) selected.add(f.path);
  paintSelection();
}

function selectNone() {
  selected.clear();
  paintSelection();
}

async function run(work) {
  if (busy) return;
  busy = true;
  updateButtons();
  try {
    await work();
  } catch (error) {
    status(String(error));
  } finally {
    busy = false;
    updateButtons();
  }
}

let cancelled = false;

function searchFiles() {
  return run(async () => {
    if (!folders.length) throw "Add at least one folder";
    cancelled = false;
    status("Searching…");
    const found = await invoke("find_files", {
      query: {
        folders,
        keywords: list($("name-keywords").value),
        exclude: list($("exclude").value),
        caseSensitive: $("name-case").checked,
        startDate: $("start-date").value || null,
        endDate: $("end-date").value || null,
      },
    });
    files = found;
    searched = true;
    selected.clear();
    closeResults();
    render();
    const shown = files.length > MAX_ROWS ? `, showing the first ${MAX_ROWS} (filter to narrow)` : "";
    status(`${cancelled ? "Cancelled: " : ""}${files.length} files found${shown}`);
  });
}

function searchContents() {
  return run(async () => {
    const paths = targets();
    if (!paths.length) throw "Find some files first";
    cancelled = false;
    status("Reading files…");
    contentResults = await invoke("search_contents", {
      paths,
      keywords: list($("content-keywords").value),
      caseSensitive: $("content-case").checked,
    });
    contentResults.sort((a, b) => a.path.localeCompare(b.path));
    const matches = contentResults.reduce((n, r) => n + r.matches.length, 0);
    const errors = contentResults.filter((r) => r.error).length;
    const summary = `${cancelled ? "Cancelled, partial: " : ""}${matches} matches in ${contentResults.filter((r) => r.matches.length).length} files`
      + (errors ? `, ${errors} files with errors` : "");
    status(summary);
    showResults(summary);
  });
}

function highlighted(value, keyword, caseSensitive) {
  const fold = (s) => (caseSensitive ? s : s.toLowerCase());
  const at = fold(value).indexOf(fold(keyword));
  const node = element("span");
  if (at < 0) {
    node.textContent = value.slice(0, 200);
    return node;
  }
  const from = Math.max(0, at - 80);
  const end = at + keyword.length;
  node.append(
    (from ? "…" : "") + value.slice(from, at),
    element("mark", value.slice(at, end)),
    value.slice(end, end + 120) + (value.length > end + 120 ? "…" : ""),
  );
  return node;
}

function showResults(summary) {
  const caseSensitive = $("content-case").checked;
  $("results-title").textContent = summary;
  $("export-matches").disabled = contentResults.length === 0;
  $("matches").replaceChildren(...contentResults.flatMap((result) => {
    const [name, parent] = splitPath(result.path);
    const title = element("h3");
    const openFile = element("button", name);
    openFile.type = "button";
    openFile.onclick = () => invoke("open_file", { path: result.path }).catch((error) => status(String(error)));
    title.append(openFile, element("span", parent));
    title.title = result.path;
    const rows = result.matches.map((m) => {
      const row = element("div", undefined, "match");
      row.append(element("code", `${m.sheet}!${m.cell}`), highlighted(m.value, m.keyword, caseSensitive));
      return row;
    });
    if (result.truncated) rows.push(element("p", `Only the first ${result.matches.length} matches are listed`, "error"));
    if (result.error) rows.push(element("p", "Could not read this file: " + result.error, "error"));
    return [title, ...rows];
  }));
  if (!contentResults.length) $("matches").append(element("p", "Nothing found. Try fewer letters or turn off Match case.", "dim"));
  $("matches").scrollTop = 0;
  $("results").hidden = false;
}

const closeResults = () => { $("results").hidden = true; };

async function save(defaultPath, extensions, command, payload) {
  const path = await dialog.save({ defaultPath, filters: [{ name: "Export", extensions }] });
  if (!path) return;
  try {
    await invoke(command, { path, ...payload });
    status("Exported to " + path);
  } catch (error) {
    status(String(error));
  }
}

async function onSelected(command) {
  const [path] = selected;
  if (!path) return;
  try {
    await invoke(command, { path });
  } catch (error) {
    status(String(error));
  }
}

async function copyPaths() {
  try {
    await navigator.clipboard.writeText([...selected].join("\n"));
    status("Path copied");
  } catch (error) {
    status(String(error));
  }
}

const exportFiles = () => files.length && save("files.csv", ["csv"], "export_files", { files: visible() });

$("search-form").onsubmit = (e) => { e.preventDefault(); searchFiles(); };
$("content-form").onsubmit = (e) => { e.preventDefault(); searchContents(); };
$("add-folder").onclick = () => addFolder($("folder-path").value);
$("folder-path").onkeydown = (e) => {
  if (e.key === "Enter") { e.preventDefault(); addFolder($("folder-path").value); }
};
$("browse-folder").onclick = async () => {
  const picked = await dialog.open({ directory: true });
  if (picked) addFolder(picked);
};
$("reset-folders").onclick = async () => setFolders(await invoke("default_folders"));
$("cancel").onclick = () => { cancelled = true; invoke("cancel_search"); };
$("files").onclick = (e) => {
  const row = e.target.closest("tr");
  if (row) select(row.dataset.path, e);
};
$("files").ondblclick = (e) => {
  if (e.target.closest("tr")) onSelected("open_file");
};
for (const button of document.querySelectorAll("[data-sort]")) {
  button.onclick = () => {
    const key = button.dataset.sort;
    sort = { key, up: sort.key === key ? !sort.up : true };
    render();
  };
}
$("filter").oninput = render;
// WebKit on macOS draws today's date in an empty date field; dim it so it does not read as a filter.
const markDates = () => {
  for (const input of document.querySelectorAll("input[type=date]")) input.classList.toggle("empty", !input.value);
};
document.addEventListener("input", markDates);
markDates();
$("select-all").onclick = () => ($("select-all").checked ? selectAll() : selectNone());
$("show-help").onclick = () => $("help").showModal();
$("open").onclick = () => onSelected("open_file");
$("reveal").onclick = () => onSelected("reveal_file");
$("copy").onclick = copyPaths;
$("export-files").onclick = exportFiles;
$("export-matches").onclick = () => save("matches.csv", ["csv", "txt"], "export_matches", { results: contentResults });
$("close-results").onclick = closeResults;

document.addEventListener("keydown", (e) => {
  if (e.key === "F1") { e.preventDefault(); $("help").showModal(); }
  if (e.key === "Escape" && !$("help").open) busy ? $("cancel").click() : closeResults();
  const mod = e.ctrlKey || e.metaKey;
  if (!mod) return;
  const typing = e.target.matches("input[type=text], input[type=search]");
  const actions = {
    Enter: searchFiles,
    a: typing ? null : selectAll,
    d: selectNone,
    e: exportFiles,
    o: () => onSelected("open_file"),
    f: () => onSelected("reveal_file"),
    l: () => $("filter").focus(),
  };
  const action = actions[e.key];
  if (action) { e.preventDefault(); action(); }
});

listen("scan-progress", ({ payload: [scanned, found] }) => {
  if (busy) status(`Scanned ${scanned} files, ${found} matches`);
});
listen("content-progress", ({ payload: [done, total] }) => {
  if (busy) status(`Read ${done} of ${total} files`);
});

(async () => {
  setFolders(readStored() ?? await invoke("default_folders"));
  render();
})();
