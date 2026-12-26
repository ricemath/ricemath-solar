import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load } from "../../wasm/js/solar.js";
import { ExcelErrorCode, setEngine } from "../src/engine.ts";
import { uncertain } from "../src/measured.ts";
import type { Cell } from "../src/measured.ts";
import * as plain from "../src/functions.ts";
import * as functions from "../src/uncertain.ts";

const wasm = process.env.RICEMATH_SOLAR_WASM;
assert.ok(wasm, "RICEMATH_SOLAR_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
const table = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);
const lines = table.trim().split("\n");
const head = (lines[0] ?? "").split("\t");
const bindings = new Map<string, (...args: never[]) => Cell[][]>(Object.entries(functions));
const close = (a: number, b: number): boolean =>
  Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(a), Math.abs(b));
const column = (cells: string[], prefix: string): string[] =>
  head.flatMap((h, i) => (/^[vud]\d$/.test(h) && h.startsWith(prefix) ? [cells[i] ?? ""] : []));
const order = new Map([
  ["tracker_surface", ["tilt", "azimuth"]],
  ["analytic_sun_position", ["zenith", "azimuth"]],
]);
const components = ["ghi", "dni", "dhi"];
// The Excel add-in has no plain airmass_kasten1966 yet, so it has no measured form either.
const missingInExcel = new Set(["airmass_kasten1966"]);

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  let checked = 0;
  for (const line of lines.slice(1)) {
    const cells = line.split("\t");
    const [name = "", field] = (cells[0] ?? "").split(".");
    if (missingInExcel.has(name)) continue;
    const fn = bindings.get(`${name}_u`);
    assert.ok(fn, `Missing _U function for ${name}`);
    const v = column(cells, "v");
    const u = column(cells, "u");
    const real = v.filter((x) => x !== "-").length;
    const inputs = v.slice(0, real).map(Number);
    const sds = u.slice(0, real).map(Number);
    // The table has no value for the boolean input of tracker_rotation: it is true (backtracking on).
    const flags = name === "tracker_rotation" ? [true] : [];
    const sd = sds;
    const rows = Reflect.apply(fn, undefined, [...inputs, ...flags, ...sd]) as Cell[][];
    const index = field === undefined ? 0 : (order.get(name) ?? components).indexOf(field);
    const row = rows[index];
    assert.ok(row, `${line.slice(0, 40)}: no row`);
    const plainFn = (plain as unknown as Record<string, (...a: (number | boolean)[]) => unknown>)[
      name
    ];
    assert.ok(plainFn);
    const nominal = Reflect.apply(plainFn, undefined, [...inputs, ...flags]) as number | number[][];
    const expected = typeof nominal === "number" ? nominal : (nominal[0] ?? [])[index];
    assert.ok(Object.is(row[0], expected), `${cells[0] ?? ""} value bits`);
    const std = Number(cells[cells.length - 1]);
    assert.ok(
      close(Number(row[1]), std),
      `${cells[0] ?? ""} std_dev ${String(row[1])} vs ${String(std)}`,
    );
    assert.equal(typeof row[2], "string");
    checked++;
  }
  assert.ok(checked > 50);
});

await test("Given empty standard deviations, when a _U function runs, then std_dev is 0", (): void => {
  const rows = functions.relative_air_mass_u(30, 0);
  assert.equal(rows.at(0)?.at(1), 0);
  assert.equal(rows.at(0)?.at(2), "");
});

await test("Given a bad standard deviation, when a _U function runs, then the error names std_dev", (): void => {
  for (const bad of [-1, Infinity, NaN])
    assert.throws((): void => {
      functions.relative_air_mass_u(30, bad);
    }, /std_dev/);
});

await test("Given a nominal point near a limit, when a _U function runs, then the note holds the warning", (): void => {
  const rows = functions.relative_air_mass_u(89, 1);
  assert.match(String(rows[0]?.[2]), /^near_limit: zenith/);
});

await test("Given an unavailable output, when laid out, then the first cells are #N/A and the note has the reason", (): void => {
  const rows = uncertain(() => ({
    value: null,
    stdDev: null,
    gradient: null,
    warnings: [],
    unavailable: "jump at the seam",
  }));
  const [first, second, note] = rows[0] ?? [];
  for (const cell of [first, second]) {
    assert.ok(cell instanceof Error);
    assert.equal((cell as Error & { code?: string }).code, ExcelErrorCode.NA);
  }
  assert.equal(note, "jump at the seam");
});

await test("Given a jump with one output, when a _U function runs, then it is an error", (): void => {
  assert.throws((): void => {
    functions.erbs_diffuse_fraction_u(0.22, 0.05);
  }, /jump/);
});
