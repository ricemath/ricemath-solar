import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load } from "../../wasm/js/solar.js";
import { ExcelErrorCode, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, numbers, results } from "./lib/fixtures.ts";
const wasm = process.env.RICEMATH_SOLAR_WASM;
const path = process.env.RICEMATH_SOLAR_RESULTS;
assert.ok(wasm && path);
const solar = await load(await readFile(wasm));
setEngine(solar);
const names = [
  ...solar.functionNames.slice(0, 5),
  ...solar.functionNames.slice(14, 21),
  ...solar.functionNames.slice(41),
];
const rows = results(path);
const bindings = new Map<string, (...args: never[]) => unknown>(Object.entries(functions));
const fields =
  "heliocentric_longitude heliocentric_latitude radius_vector nutation_longitude nutation_obliquity true_obliquity apparent_longitude apparent_sidereal_time right_ascension declination equation_of_time".split(
    " ",
  );
const siteFields = "latitude longitude elevation pressure temperature atmospheric_refraction".split(
  " ",
);
function argumentsFor(name: string, args: number[], excel: boolean): unknown[] {
  const record = (keys: string[], start: number): unknown =>
    excel
      ? args.slice(start, start + keys.length).map((v) => [v])
      : Object.fromEntries(keys.map((key, i) => [key, args[start + i]]));
  if (name === "spa_topocentric") return [record(fields, 0), record(siteFields, 11)];
  if (name === "solar_position" || name === "sun_rise_transit_set")
    return [...args.slice(0, 2), record(siteFields, 2)];
  if (name === "sapm_iam")
    return [args[0], excel ? [args.slice(1, 4), args.slice(4)] : args.slice(1)];
  if (name === "table_iam") {
    const n = (args.length - 1) / 2;
    return [
      args[0],
      ...[args.slice(1, n + 1), args.slice(n + 1)].map((a) => (excel ? a.map((v) => [v]) : a)),
    ];
  }
  return args;
}
for (const name of names) {
  await test(`Given two valid inputs, when ${name} runs, then named wrapper bits match`, (): void => {
    const fn = bindings.get(name);
    assert.ok(fn, name);
    const member = name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase());
    const seen = new Set<string>();
    for (const row of rows) {
      if (solar.functionNames[Number(row[2])] !== name || row[6] !== "0" || seen.has(row[4] ?? ""))
        continue;
      const args = numbers(row[4] ?? "");
      const expected: unknown = Reflect.apply(
        Reflect.get(solar.f64, member) as (...args: never[]) => unknown,
        solar.f64,
        argumentsFor(name, args, false),
      );
      const actual: unknown = Reflect.apply(fn, undefined, argumentsFor(name, args, true));
      const flat = (value: unknown): number[] =>
        typeof value === "number"
          ? [value]
          : Array.isArray(value)
            ? (value as number[][]).flat()
            : Object.values(value as Record<string, number>);
      assert.deepEqual(flat(actual).map(bits), flat(expected).map(bits), name);
      seen.add(row[4] ?? "");
      if (seen.size === 2) break;
    }
    assert.equal(seen.size, 2, name);
  });
}
await test("Given invalid inputs per module, when called, then Excel NUM is returned", (): void => {
  for (const name of "row_shaded_fraction ashrae_iam spa_geocentric spa_topocentric solar_position julian_day ground_diffuse".split(
    " ",
  )) {
    const row = rows.find((r) => solar.functionNames[Number(r[2])] === name && r[6] !== "0");
    assert.ok(row, name);
    const fn = bindings.get(name);
    assert.ok(fn, name);
    assert.throws(
      (): unknown => Reflect.apply(fn, undefined, argumentsFor(name, numbers(row[4] ?? ""), true)),
      { code: ExcelErrorCode.NUM },
      name,
    );
  }
});

await test("Given malformed ranges and calendar inputs, when called, then Excel errors result", (): void => {
  for (const run of [
    (): unknown => functions.spa_topocentric([[]], [[]]),
    (): unknown => functions.solar_position(2451545, 0, [[]]),
    (): unknown => functions.sapm_iam(0, [[1]]),
    (): unknown => functions.table_iam(0, [[0, 90]], [[1]]),
  ])
    assert.throws(run, { code: ExcelErrorCode.VALUE });
  for (const value of [NaN, Infinity, 1.5, 6001])
    assert.throws((): number => functions.julian_day(value, 1, 1), { code: ExcelErrorCode.NUM });
});
