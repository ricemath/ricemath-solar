import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load } from "../../wasm/js/solar.js";
import { setEngine, ExcelErrorCode } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixture, numbers, results } from "./lib/fixtures.ts";
const path = process.env.RICEMATH_SOLAR_RESULTS;
assert.ok(path, "RICEMATH_SOLAR_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_SOLAR_WASM;
assert.ok(wasm, "RICEMATH_SOLAR_WASM must name the wasm module");
const solar = await load(await readFile(wasm));
setEngine(solar);
const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
const customIds = [...source.matchAll(/@customfunction (\w+)/g)].map((match) => match[1]);
const bindings = new Map<string, (...args: never[]) => number | number[][]>(
  Object.entries(functions),
);
function checkBindings(available: typeof bindings): void {
  const source = new Map(Object.entries(solar.f64));
  source.delete("call");
  // Excel cells have doubles; suffix number forms require a separate custom-function API.
  for (const member of source.keys()) {
    if (/F32$|Ratio$/.test(member)) source.delete(member);
  }
  for (const member of source.keys()) {
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    assert.ok(available.has(name), `Missing custom function for ${member}`);
  }
  assert.equal(available.size, source.size);
}
await test("Given wrapper members, when inspected, then every member has a custom function", (): void => {
  checkBindings(bindings);
  assert.deepEqual(customIds.sort(), [...bindings.keys()].map((name) => name.toUpperCase()).sort());
});
await test("Given a missing binding, when checked, then the failure names its member", (): void => {
  for (const name of bindings.keys()) {
    const missing = new Map(bindings);
    missing.delete(name);
    const member = name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase());
    assert.throws(
      (): void => {
        checkBindings(missing);
      },
      {
        message: `Missing custom function for ${member}`,
      },
    );
  }
});
function invoke(name: string, args: number[]): number | number[][] {
  if (name === "spa_topocentric")
    return functions.spa_topocentric([args.slice(0, 11)], [args.slice(11)]);
  if (name === "solar_position" || name === "sun_rise_transit_set")
    return functions[name](args[0] ?? NaN, args[1] ?? NaN, [args.slice(2)]);
  if (name === "sapm_iam") return functions.sapm_iam(args[0] ?? NaN, [args.slice(1)]);
  if (name === "table_iam") {
    const n = (args.length - 1) / 2;
    return functions.table_iam(args[0] ?? NaN, [args.slice(1, n + 1)], [args.slice(n + 1)]);
  }
  const fn = bindings.get(name);
  assert.ok(fn, `Missing custom function for ${name}`);
  return Reflect.apply(fn, undefined, args) as number | number[][];
}
await test("Given native results, when bound functions replay, then bits and Excel errors match", (): void => {
  let replayed = 0;
  let errors = 0;
  const rows = results(path);
  const covered = new Set<string>();
  for (const row of rows) {
    const [, , index = "", id = "", args = "", values = "", status = "", field = ""] = row;
    const name = solar.functionNames[Number(index)];
    assert.ok(name, id);
    const original = (fixture(id)[0] ?? "").replace(/_azimuth$/, "");
    assert.equal(original === "azimuth" ? "analytic_sun_position" : original, name, id);
    covered.add(name);
    const run = (): number | number[][] => invoke(name, numbers(args));
    if (Number(status) !== 0) {
      const kind = Number(status) & 255;
      assert.throws(
        run,
        {
          code: kind === 1 || kind === 2 ? ExcelErrorCode.NUM : ExcelErrorCode.VALUE,
          ...(field === "-" ? {} : { message: new RegExp(field) }),
        },
        id,
      );
      errors++;
    } else {
      const actual = run();
      if (Array.isArray(actual)) assert.equal(actual.length, 1, id);
      const flat = typeof actual === "number" ? [actual] : actual.flat();
      assert.deepEqual(flat.map(bits), numbers(values).map(bits), id);
    }
    replayed++;
  }
  assert.equal(replayed, rows.length);
  // DISC replays from tests/data; panel energy compares native records in whole_task.test.ts.
  assert.deepEqual(
    [...covered].sort(),
    solar.functionNames
      .filter((n) => !["airmass_kasten1966", "disc_kn", "disc", "panel_energy_day"].includes(n))
      .sort(),
  );
  console.log(`Excel replay: ${String(replayed)} f64 rows, ${String(errors)} mapped errors`);
});
