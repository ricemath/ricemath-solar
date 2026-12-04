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
const bindings = new Map<string, (...args: number[]) => number | number[][]>(
  Object.entries(functions),
);
await test("Given part 2, when bindings are inspected, then all 29 functions exist", (): void => {
  for (const name of [...solar.functionNames.slice(5, 14), ...solar.functionNames.slice(21, 41)]) {
    assert.ok(bindings.has(name), name);
  }
});
await test("Given native results, when bound functions replay, then bits and Excel errors match", (): void => {
  let replayed = 0;
  let errors = 0;
  const unbound = new Map<string, number>();
  for (const row of results(path)) {
    const [, , index = "", id = "", args = "", values = "", status = "", field = ""] = row;
    const name = solar.functionNames[Number(index)];
    assert.ok(name, id);
    const source = fixture(id);
    const original = source[0] ?? "";
    assert.equal(
      original.replace(/_azimuth$/, "").replace(/^azimuth$/, "analytic_sun_position"),
      name,
      id,
    );
    const fn = bindings.get(name);
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const invoke = (): number | number[][] => fn(...numbers(args));
    if (Number(status) !== 0) {
      const kind = Number(status) & 255;
      assert.throws(
        invoke,
        {
          code: kind === 1 || kind === 2 ? ExcelErrorCode.NUM : ExcelErrorCode.VALUE,
          ...(field === "-" ? {} : { message: new RegExp(field) }),
        },
        id,
      );
      errors++;
    } else {
      const actual = invoke();
      if (Array.isArray(actual)) assert.equal(actual.length, 1, id);
      const flat = typeof actual === "number" ? [actual] : actual.flat();
      assert.deepEqual(flat.map(bits), numbers(values).map(bits), id);
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${String(replayed)} f64 rows, ${String(errors)} mapped errors; unbound:`,
    Object.fromEntries(unbound),
  );
});
