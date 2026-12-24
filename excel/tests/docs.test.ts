import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import test from "node:test";

const marker = "<!-- expected output of excel/examples/example.ts -->";
const document = (): string => readFileSync("docs/excel.md", "utf8");

function block(doc: string, language: string): { text: string; line: number } {
  const start = doc.indexOf(marker);
  assert.ok(start >= 0, "Missing example output marker");
  const opening = doc.indexOf(`\n\u0060\u0060\u0060${language}\n`, start);
  assert.ok(opening >= 0, `Missing ${language} block after example marker`);
  const content = opening + language.length + 5;
  const end = doc.indexOf("\n\u0060\u0060\u0060", content);
  assert.ok(end >= 0, `Unclosed ${language} block`);
  return { text: doc.slice(content, end) + "\n", line: doc.slice(0, content).split("\n").length };
}

function checkOutput(doc: string, actual: string): void {
  const expected = block(doc, "text");
  const lines = expected.text.split("\n");
  const output = actual.split("\n");
  for (let index = 0; index < Math.max(lines.length, output.length); index++) {
    assert.equal(
      output[index],
      lines[index],
      `docs/excel.md line ${String(expected.line + index)}`,
    );
  }
}

await test("Given the document, when the example runs, then its output matches each documented line", (): void => {
  const doc = document();
  const wasm = process.env.RICEMATH_SOLAR_WASM;
  assert.ok(wasm, "RICEMATH_SOLAR_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.error?.message ?? result.stderr);
  checkOutput(doc, result.stdout);
});

await test("Given one changed output line, when compared, then the failure names the document line", (): void => {
  const doc = document();
  const expected = block(doc, "text");
  const changed = doc.replace(
    expected.text,
    "changed output\n" + expected.text.split("\n").slice(1).join("\n"),
  );
  assert.throws(
    (): void => {
      checkOutput(changed, expected.text);
    },
    {
      message: new RegExp(`docs/excel\\.md line ${String(expected.line)}\\b`),
    },
  );
  assert.throws((): void => {
    checkOutput(doc, expected.text + "extra line\n");
  }, /docs\/excel\.md line/);
});

await test("Given the example source, when read, then the documented TypeScript is identical", (): void => {
  assert.equal(block(document(), "ts").text, readFileSync("excel/examples/example.ts", "utf8"));
});

await test("Given function metadata, when the document is checked, then every Excel id is in the function table", (): void => {
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  const table = document().split("## Functions\n")[1]?.split("\n## ")[0];
  assert.ok(table, "Missing Functions section");
  const ids = [...table.matchAll(/\| `SOLAR\.(\w+)` \|/g)].map(
    (match): string | undefined => match[1],
  );
  assert.deepEqual(
    ids.sort(),
    metadata.functions
      .map((fn): string => fn.id)
      .filter((id): boolean => !id.endsWith("_U"))
      .sort(),
  );
});

await test("Given the guide, when checked, then required sections and owner sideload steps exist without placeholders for unfinished work", (): void => {
  const doc = document();
  for (const section of ["Install", "Quick start", "Functions", "Errors", "Technical notes"]) {
    assert.ok(doc.includes(`\n## ${section}\n`), `Missing ${section} section`);
  }
  for (const section of [
    "How it works",
    "Build and sideload (owner steps)",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n### ${section}\n`), `Missing ${section} section`);
  }
  assert.doesNotMatch(doc, /\bTODO\b/);
  assert.match(doc, /Owner steps/);
  assert.match(doc, /Insert > Add-ins > Upload My Add-in/);
  assert.match(doc, /office-addin-manifest validate/);
  const readme = readFileSync("README.md", "utf8");
  const link = "[Excel](https://github.com/ricemath/ricemath-solar/blob/main/docs/excel.md)";
  assert.equal(readme.split(link).length - 1, 1);
});
