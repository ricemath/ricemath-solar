// Given wasm/js/README.md (the npm page), when its first "Example (Node)" block runs on solar.js and the
// built solar.wasm, then it prints the output given in its comments; the sections are in the agreed
// order, every link starts with https:// and no line names the old repository.
// Run: node --test wasm/tests/readme.mjs (Node 22 or later). Needs target/wasm/solar.wasm or wasm/js/solar.wasm.
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {test} from "node:test";
import {fileURLToPath} from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const readme = readFileSync(join(root, "wasm", "js", "README.md"), "utf8");
const lines = readme.split("\n");

const SECTIONS = [
  "# @ricemath/solar", "## Install", "## Example (Node)", "## Example (browser)", "## Functions",
  "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence",
];

/** Return the lines of README text that name the old repository, as "line N: text". */
export function oldNameLines(text) {
  return text.split("\n").flatMap((line, i) => (line.includes("ricemath-solar-rust") ? [`line ${i + 1}: ${line}`] : []));
}

/** Return the link targets of README text that do not start with https://. */
export function badLinks(text) {
  const targets = [...text.matchAll(/\]\(([^)\s]*)\)/g)].map((m) => m[1]);
  targets.push(...[...text.matchAll(/<(\w+:[^>\s]*)>/g)].map((m) => m[1]));
  return targets.filter((t) => !t.startsWith("https://"));
}

test("sections are in the agreed order", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l) && !l.startsWith("###"));
  // Headings inside code blocks are not expected; the README has none.
  assert.deepEqual(found, SECTIONS);
});

test("every link starts with https://", () => {
  assert.deepEqual(badLinks(readme), []);
  assert.ok(readme.includes("https://github.com/ricemath/ricemath-solar/blob/HEAD/docs/wasm.md"));
});

test("no line names ricemath-solar-rust", () => {
  assert.deepEqual(oldNameLines(readme), []);
});

test("the checks catch a bad line and a bad link", () => {
  assert.deepEqual(oldNameLines("a\nsee ricemath-solar-rust here"), ["line 2: see ricemath-solar-rust here"]);
  assert.deepEqual(badLinks("[a](docs/wasm.md) [b](https://x.y/z) [c](http://x.y)"), ["docs/wasm.md", "http://x.y"]);
});

test("the first Node example prints the output of its comments", () => {
  const start = lines.indexOf("## Example (Node)");
  const open = lines.indexOf("```js", start);
  const close = lines.indexOf("```", open + 1);
  assert.ok(start >= 0 && open > start && close > open, "no js block under Example (Node)");
  const code = lines.slice(open + 1, close);
  const expected = code.flatMap((l) => (l.includes("console.log(") && l.includes("// ") ? [l.slice(l.indexOf("// ") + 3)] : []));
  assert.ok(expected.length >= 2, "the example needs expected output in comments");

  const wasm = ["target/wasm/solar.wasm", "wasm/js/solar.wasm"].map((p) => join(root, p)).find(existsSync);
  assert.ok(wasm, "build the module first: target/wasm/solar.wasm");
  const dir = mkdtempSync(join(tmpdir(), "ricemath-solar-readme-"));
  try {
    copyFileSync(join(root, "wasm", "js", "solar.js"), join(dir, "solar.js"));
    copyFileSync(wasm, join(dir, "solar.wasm"));
    const program = code.join("\n").replace('from "@ricemath/solar"', 'from "./solar.js"');
    assert.notEqual(program, code.join("\n"), "the example must import @ricemath/solar");
    writeFileSync(join(dir, "example.mjs"), program);
    const out = execFileSync(process.execPath, [join(dir, "example.mjs")], {cwd: dir, encoding: "utf8"});
    assert.deepEqual(out.trimEnd().split("\n"), expected);
  } finally {
    rmSync(dir, {recursive: true, force: true});
  }
});
