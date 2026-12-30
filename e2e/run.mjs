// Drives the built app through tauri-driver (Linux and Windows only).
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { remote } from "webdriverio";

const windows = process.platform === "win32";
const here = import.meta.dirname;
const data = mkdtempSync(join(tmpdir(), "fe-e2e-"));
copyFileSync(join(here, "fixtures/report.xlsx"), join(data, "report.xlsx"));
copyFileSync(join(here, "fixtures/notes.csv"), join(data, "notes.csv"));
const shots = join(here, "screenshots");
mkdirSync(shots, { recursive: true });

const args = windows ? ["--native-driver", resolve("msedgedriver.exe")] : [];
const driver = spawn(join(homedir(), ".cargo/bin/tauri-driver"), args, { stdio: "inherit" });
await sleep(3000);

let browser;
try {
  browser = await remote({
    hostname: "127.0.0.1",
    port: 4444,
    logLevel: "warn",
    // Several assertions only need the first of many matches.
    strictSelectors: false,
    capabilities: {
      "tauri:options": {
        application: resolve(here, "../src-tauri/target/debug/finding-excellence" + (windows ? ".exe" : "")),
      },
    },
  });
  const $ = (s) => browser.$(s);
  // textContent, not getText(): the WebDrivers report some of the fixed panels as empty.
  const text = async (s) => browser.execute((el) => el.textContent, await $(s));
  const click = async (s) => (await $(s)).click();
  const type = async (s, v) => (await $(s)).setValue(v);
  const statusHas = (part) =>
    browser.waitUntil(async () => (await text("#status")).includes(part), {
      timeout: 20000,
      timeoutMsg: "status never showed " + part,
    });

  // Default folders depend on the runner (headless Linux has none), so give them a moment.
  await (await $("#add-folder")).waitForClickable();
  await sleep(2000);
  while (await (await $("#folders li button")).isExisting()) await click("#folders li button");
  await type("#folder-path", data);
  await click("#add-folder");
  assert.equal(await browser.$$("#folders li").length, 1);

  await click("#search");
  await statusHas("2 files found");
  assert.equal(await browser.$$("#files tr").length, 2);

  await type("#filter", "report");
  assert.equal(await browser.$$("#files tr").length, 1);
  await (await $("#filter")).clearValue();
  await browser.execute(() => document.getElementById("filter").dispatchEvent(new Event("input")));

  await type("#name-keywords", "nothing-matches-this");
  await click("#search");
  await statusHas("0 files found");
  await type("#name-keywords", "o");
  await click("#search");
  await statusHas("2 files found");

  // Nothing selected: the content search covers every listed file.
  await type("#content-keywords", "needle");
  await click("#search-content");
  await statusHas("3 matches in 2 files");
  const found = await text("#matches");
  for (const expected of ["Sheet1!A1", "Sheet1!D42", "CSV!B2"]) assert.ok(found.includes(expected), expected);
  await browser.saveScreenshot(join(shots, "results.png"));
  assert.equal(await browser.$$("#matches mark").length, 3);
  await click("#select-all");
  assert.ok((await text("#search-content")).includes("2 selected"));
  await click("#close-results");
  await browser.saveScreenshot(join(shots, "main.png"));

  // Native save dialogs cannot be driven, so call the command they lead to.
  const out = join(data, "out.csv");
  const error = await browser.executeAsync((path, done) => {
    window.__TAURI__.core
      .invoke("export_matches", {
        path,
        results: [{ path: "x.xlsx", matches: [{ keyword: "k", sheet: "S", cell: "A1", value: "v" }], truncated: false, error: null }],
      })
      .then(() => done(null), (e) => done(String(e)));
  }, out);
  assert.equal(error, null);
  assert.ok(readFileSync(out, "utf8").includes("x.xlsx,k,S,A1,v"));

  const refused = await browser.executeAsync((done) => {
    window.__TAURI__.core.invoke("open_file", { path: "evil.sh" }).then(() => done("opened"), (e) => done(String(e)));
  });
  assert.equal(refused, "Not a spreadsheet file");

  // Folders survive a restart of the page.
  await browser.refresh();
  await (await $("#folders li")).waitForExist();
  assert.equal(await (await $("#folders li")).getAttribute("title"), data);
  console.log("UI tests passed");
} catch (e) {
  if (browser) {
    const page = await browser.execute(() => ({
      status: document.getElementById("status")?.textContent,
      folders: [...document.querySelectorAll("#folders li")].map((li) => li.title),
      files: document.querySelectorAll("#files tr").length,
    }));
    console.log("page state", JSON.stringify(page), "expected folder", data);
    await browser.saveScreenshot(join(shots, "failure.png"));
  }
  throw e;
} finally {
  await browser?.deleteSession().catch(() => {});
  driver.kill();
}
