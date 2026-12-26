import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load } from "../../wasm/js/solar.js";
import { ExcelErrorCode, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, numbers } from "./lib/fixtures.ts";

const wasm = process.env.RICEMATH_SOLAR_WASM;
assert.ok(wasm);
setEngine(await load(await readFile(wasm)));
const records = execFileSync(
  "nice",
  [
    "-n",
    "10",
    "cargo",
    "run",
    "--offline",
    "--locked",
    "-j",
    "2",
    "--quiet",
    "--example",
    "panel_energy_day_records",
  ],
  { encoding: "utf8", timeout: 50_000 },
)
  .trim()
  .split("\n")
  .map((line) => numbers(line.trim().split(/\s+/).join(",")));

function run(args: number[]): number[][] {
  const fn = Reflect.get(functions, "panel_energy_day") as (...args: unknown[]) => number[][];
  assert.equal(typeof fn, "function", "panel_energy_day must be exported");
  return fn(
    ...args.slice(0, 4),
    [args.slice(4, 10)],
    [args.slice(10, 14)],
    [args.slice(14, 18)],
    args[18],
  );
}

await test("Given summer, winter, coarse steps and polar night, when panel energy runs, then every cell matches native Rust bits", (): void => {
  assert.equal(records.length, 4);
  for (const record of records) {
    const actual = run(record.slice(0, 19));
    assert.equal(actual.length, 1);
    const expected = record.slice(19, 28).map((value) => (Number.isNaN(value) ? 0 : value));
    assert.deepEqual(actual.flat().map(bits), expected.map(bits));
  }
});

await test("Given invalid panel energy inputs, when called, then Excel NUM names the argument", (): void => {
  for (const [index, name, values] of [
    [1, "month", [13]],
    [12, "area_m2", [-1, NaN, Infinity]],
    [14, "linke_turbidity", [0, NaN, Infinity]],
    [18, "steps", [10]],
  ] as const) {
    for (const value of values) {
      const args = records[0]?.slice(0, 19);
      assert.ok(args);
      args[index] = value;
      assert.throws(() => run(args), { code: ExcelErrorCode.NUM, message: new RegExp(name) });
    }
  }
});

await test("Given a malformed panel range, when called, then Excel VALUE names the range", (): void => {
  assert.throws(() => run([2026, 6, 21, 1]), { code: ExcelErrorCode.VALUE, message: /range/ });
});
