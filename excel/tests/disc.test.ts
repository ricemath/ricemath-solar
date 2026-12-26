import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/solar.js";
import { ExcelErrorCode, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
const wasm = process.env.RICEMATH_SOLAR_WASM;
assert.ok(wasm);
setEngine(await load(await readFile(wasm)));
const num = (text: string): number => Number(text);
const bound = new Map<string, (...args: number[]) => number>([
  ["airmass_kasten1966", functions.airmass_kasten1966],
  ["disc_kn", functions.disc_kn],
  ["disc", functions.disc],
]);
await test("Given the DISC reference file, when the functions run, then each value is within the Rust tolerance and each invalid input is #NUM!", async (): Promise<void> => {
  const text = await readFile(new URL("../../tests/data/disc.tsv", import.meta.url), "utf8");
  let head: string[] = [];
  let rows = 0;
  let errors = 0;
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const c = line.split("\t");
    if (c[0] === "function") {
      head = c;
      continue;
    }
    const col = (name: string): string => c[head.indexOf(name)] ?? "-";
    const fn = bound.get(c[0] ?? "");
    assert.ok(fn, line);
    const args = Array.from({ length: 10 }, (_, i) => col(`a${String(i + 1)}`))
      .filter((v) => v !== "-")
      .map(num);
    if (col("error") !== "-") {
      assert.throws((): number => fn(...args), { code: ExcelErrorCode.NUM }, line);
      errors++;
    } else {
      const y = fn(...args);
      const limit = num(col("k")) * 2 ** -52 * num(col("scale"));
      assert.ok(Math.abs(y - num(col("o"))) <= limit, `${line}: ${String(y)}`);
    }
    rows++;
  }
  assert.ok(rows > 300 && errors > 20, "rows");
});
await test("Given a zenith of 90 degrees, when disc runs, then the result is #NUM!", (): void => {
  assert.throws((): number => functions.disc(100, 90, 1361, 5), { code: ExcelErrorCode.NUM });
});
await test("Given the examples of docs/excel.md, when the DISC functions run, then the documented values appear", async (): Promise<void> => {
  const doc = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
  const shown = (value: number): string => String(Number(value.toPrecision(10)));
  for (const [call, value] of [
    ["=SOLAR.AIRMASS_KASTEN1966(60)", functions.airmass_kasten1966(60)],
    ["=SOLAR.DISC_KN(0.5,1.5)", functions.disc_kn(0.5, 1.5)],
    ["=SOLAR.DISC(600,40,1361,1.3)", functions.disc(600, 40, 1361, 1.3)],
  ] as const) {
    assert.ok(doc.includes(`${call}\n  -> ${shown(value)}\n`), call);
  }
});
