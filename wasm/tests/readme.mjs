// Given wasm/js/README.md (the npm page), when its Quick start blocks and the Example block of every
// function run on solar.js and the built solar.wasm, then each prints the output shown on the page; the
// sections are in the agreed order, every link starts with https:// and no line names the old repository.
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
  "# @ricemath/solar, for JavaScript and TypeScript", "## Install", "## Quick start", "## Functions",
  "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Measured inputs", "## Help", "## Technical notes",
];

/** Return the lines of README text that name the old repository, as "line N: text". */
export function oldNameLines(text) {
  return text.split("\n").flatMap((line, i) => (line.includes("ricemath-solar-rust") ? [`line ${i + 1}: ${line}`] : []));
}

/** Return the link targets of README text that do not start with https://. */
export function badLinks(text) {
  const targets = [...text.matchAll(/\]\(([^)\s]*)\)/g)].map((m) => m[1]);
  targets.push(...[...text.matchAll(/<(\w+:[^>\s]*)>/g)].map((m) => m[1]));
  return targets.filter((t) => !t.startsWith("https://") && !t.startsWith("#"));
}

test("sections are in the agreed order", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l) && !l.startsWith("###"));
  // Headings inside code blocks are not expected; the README has none.
  assert.deepEqual(found, SECTIONS);
});

test("every link starts with https://", () => {
  assert.deepEqual(badLinks(readme), []);
  assert.ok(readme.includes("https://github.com/ricemath/ricemath-solar/blob/main/docs/wasm.md"));
});

test("no line names ricemath-solar-rust", () => {
  assert.deepEqual(oldNameLines(readme), []);
});

test("the checks catch a bad line and a bad link", () => {
  assert.deepEqual(oldNameLines("a\nsee ricemath-solar-rust here"), ["line 2: see ricemath-solar-rust here"]);
  assert.deepEqual(badLinks("[a](docs/wasm.md) [b](https://x.y/z) [c](http://x.y)"), ["docs/wasm.md", "http://x.y"]);
});

/** Return the code lines of the js block that follows the heading, and the expected output in its comments. */
function quickStart(heading) {
  const start = lines.indexOf(heading);
  const open = lines.indexOf("```js", start);
  const close = lines.indexOf("```", open + 1);
  assert.ok(start >= 0 && open > start && close > open, `no js block under ${heading}`);
  const code = lines.slice(open + 1, close);
  const expected = code.flatMap((l) => (l.includes("console.log(") && l.includes("// ") ? [l.slice(l.indexOf("// ") + 3)] : []));
  assert.ok(expected.length >= 1, "the example needs expected output in comments");
  return {code, expected};
}

/** Return every function example: its code and the text block after it, from the Functions section. */
function functionExamples() {
  const found = [];
  const from = lines.indexOf("## Functions");
  const to = lines.indexOf("## Errors");
  for (let i = from; i < to; i++) {
    if (lines[i] !== "```js") continue;
    const close = lines.indexOf("```", i + 1);
    assert.equal(lines[close + 2], "```text", `no text block after the example at line ${i + 1}`);
    const end = lines.indexOf("```", close + 3);
    found.push({code: lines.slice(i + 1, close).join("\n"), expected: lines.slice(close + 3, end)});
    i = end;
  }
  return found;
}

/** Run a program next to solar.js and solar.wasm and return its output lines. */
function runProgram(program) {
  const wasm = ["target/wasm/solar.wasm", "wasm/js/solar.wasm"].map((p) => join(root, p)).find(existsSync);
  assert.ok(wasm, "build the module first: target/wasm/solar.wasm");
  const dir = mkdtempSync(join(tmpdir(), "ricemath-solar-readme-"));
  try {
    copyFileSync(join(root, "wasm", "js", "solar.js"), join(dir, "solar.js"));
    copyFileSync(join(root, "wasm", "js", "number-forms.js"), join(dir, "number-forms.js"));
    copyFileSync(wasm, join(dir, "solar.wasm"));
    writeFileSync(join(dir, "example.mjs"), program);
    return execFileSync(process.execPath, [join(dir, "example.mjs")], {cwd: dir, encoding: "utf8"}).trimEnd().split("\n");
  } finally {
    rmSync(dir, {recursive: true, force: true});
  }
}

/** Return the example program with the package import replaced by the local file. */
function localImport(code) {
  const program = code.join("\n").replace('from "@ricemath/solar"', 'from "./solar.js"');
  assert.notEqual(program, code.join("\n"), "the example must import @ricemath/solar");
  return program;
}

test("the Node quick start prints the output of its comments", () => {
  const {code, expected} = quickStart("### Node: get a result");
  assert.ok(expected.length >= 2);
  assert.deepEqual(runProgram(localImport(code)), expected);
});

test("the error example prints the output of its comments", () => {
  const {code, expected} = quickStart("### Node: show an error");
  assert.deepEqual(runProgram(localImport(code)), expected);
});

test("every function example prints the text block after it", () => {
  const examples = functionExamples();
  const names = lines.filter((l) => l.startsWith("### `"));
  assert.equal(examples.length, names.length, "each function section needs one example");
  const program = ['import {load} from "./solar.js";', "const solar = await load();"]
    .concat(examples.map((e) => `{\n${e.code}\n}`)).join("\n");
  assert.deepEqual(runProgram(program), examples.flatMap((e) => e.expected));
});

// Given the number type examples, when run, then their printed outputs match.
test("Number types examples", () => {
  const {code, expected} = quickStart("## Number types");
  const setup = 'import {load} from "./solar.js";\nconst solar = await load();\n';
  assert.deepEqual(runProgram(setup + code.join("\n")), expected);
});
