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
// The DISC functions replay the files of tests/data (see the DISC test below), not the shared rows.
const discNames = ["airmass_kasten1966", "disc_kn", "disc"];
const names = [
  ...solar.functionNames.slice(0, 5),
  ...solar.functionNames.slice(14, 21),
  ...solar.functionNames.slice(41),
].filter((name) => !name.startsWith("perez_") && !discNames.includes(name));
const rows = results(path);
const bindings = new Map<string, (...args: never[]) => unknown>(Object.entries(functions));
const fields = Object.keys(solar.f64.spaGeocentric(2451545, 0));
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
  for (const name of "delta_t row_shaded_fraction ashrae_iam spa_geocentric spa_topocentric solar_position julian_day ground_diffuse".split(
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

await test("Given malformed ranges, when called, then Excel VALUE results", (): void => {
  for (const run of [
    (): unknown => functions.spa_topocentric([[]], [[]]),
    (): unknown => functions.table_iam(0, [[0, 90]], [[1]]),
  ])
    assert.throws(run, { code: ExcelErrorCode.VALUE });
});

await test("Given delta-T years, when both JavaScript precisions run, then references and errors agree", (): void => {
  const years = [-1000, 0, 1700, 1950.5, 2000, 2024.5, 2100, 3000];
  for (const year of years) {
    const expected = solar.f64.deltaT(year);
    assert.ok(Math.abs(solar.f32.deltaT(year) - expected) <= 1e-4 * (1 + Math.abs(expected)));
  }
  for (const year of [-2001, 6001, NaN, Infinity, -Infinity]) {
    for (const precision of [solar.f64, solar.f32]) {
      assert.throws(() => precision.deltaT(year), { input: "year" });
    }
    assert.throws(() => functions.delta_t(year), { code: ExcelErrorCode.NUM });
  }
  assert.equal(solar.f64.deltaT(2000).toFixed(2), "63.86");
  assert.equal(functions.delta_t(2000).toFixed(2), "63.86");
});

await test("Given valid Perez inputs, when the Excel wrappers run, then bits match the engine and a bad input is NUM", (): void => {
  const args = [30, 180, 40, 180, 800, 100, 1361, 1.3] as const;
  const sum = functions.perez_sky_diffuse(...args);
  assert.equal(bits(sum), bits(solar.f64.perezSkyDiffuse(...args)));
  const row = functions.perez_components(...args);
  const parts = solar.f64.perezComponents(...args);
  assert.deepEqual(row, [[parts.isotropic, parts.circumsolar, parts.horizon]]);
  assert.throws(() => functions.perez_sky_diffuse(-1, 180, 40, 180, 800, 100, 1361, 1.3), {
    code: ExcelErrorCode.NUM,
  });
  assert.throws(() => functions.perez_components(-1, 180, 40, 180, 800, 100, 1361, 1.3), {
    code: ExcelErrorCode.NUM,
  });
});

await test("Given the DISC reference files, when the Excel wrappers run, then values match within the file tolerance and a bad input is NUM", async (): Promise<void> => {
  const bound: Record<string, (...args: number[]) => number> = {
    airmass_kasten1966: functions.airmass_kasten1966,
    disc_kn: functions.disc_kn,
    disc: functions.disc,
  };
  const count: Record<string, number> = { airmass_kasten1966: 1, disc_kn: 2, disc: 4 };
  let checked = 0;
  let errors = 0;
  const text = await readFile("tests/data/disc.tsv", "utf8");
  const lines = text.split("\n").filter((line) => line !== "" && !line.startsWith("#"));
  const head = (lines.shift() ?? "").split("\t");
  for (const line of lines) {
    const cell = Object.fromEntries(line.split("\t").map((v, i) => [head[i] ?? "", v]));
    const name = cell["function"] ?? "";
    const input = Array.from({ length: count[name] ?? 0 }, (_, i) => Number(cell[`a${String(i + 1)}`]));
    const fn = bound[name];
    assert.ok(fn, name);
    if (cell["error"] !== "-") {
      assert.throws(() => fn(...input), { code: ExcelErrorCode.NUM }, line);
      errors++;
    } else {
      const limit = Number(cell["k"]) * 2 ** -52 * Number(cell["scale"]);
      assert.ok(Math.abs(fn(...input) - Number(cell["o"])) <= limit, line);
      checked++;
    }
  }
  assert.ok(checked > 0 && errors > 0);
  assert.throws(() => functions.disc(600, 90, 1361, 1.3), { code: ExcelErrorCode.NUM });
  assert.equal(bits(functions.disc(600, 40, 1361, 1.3)), bits(solar.f64.disc(600, 40, 1361, 1.3)));
});
