// Given reference rows with one bad row, the wasm bulk call agrees with the plain call, marks the bad row,
// crosses the boundary one time for 1000 rows and uses a constant input for every row.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {load, SolarError, STATUS} from "../js/solar.js";

const compiled = await WebAssembly.compile(await readFile(process.argv[2] ?? "target/wasm/solar.wasm"));
const counts = new Map();
const instantiate = WebAssembly.instantiate;
WebAssembly.instantiate = async (...args) => {
  const instance = await instantiate(...args);
  const exports = new Proxy(instance.exports, {
    get(target, key) {
      const value = target[key];
      if (typeof value !== "function") return value;
      return (...a) => { counts.set(key, (counts.get(key) ?? 0) + 1); return value(...a); };
    },
  });
  return {exports};
};
const module = await load(compiled);
WebAssembly.instantiate = instantiate;

const ghi = Float64Array.from([800, -1, 400, 600]);
const {values, status} = module.bulk("ross_temperature", [ghi, [20], [45]]);
assert.deepEqual(Array.from(status), [0, STATUS.INVALID_INPUT, 0, 0]);
assert(Number.isNaN(values[1]));
for (const r of [0, 2, 3]) assert.equal(values[r], module.f64.rossTemperature(ghi[r], 20, 45));

// Constant input: a column of length 1 gives the same result as a full column.
const full = module.bulk("ross_temperature", [ghi, new Float64Array(4).fill(20), new Float64Array(4).fill(45)]);
assert.deepEqual(Array.from(full.status), Array.from(status));
assert(values.every((v, r) => Object.is(v, full.values[r])));

// One column of 1000 rows: the calculation crosses the boundary one time.
const column = Float64Array.from({length: 1000}, (_, r) => 100 + (r % 900));
counts.clear();
const big = module.bulk("ross_temperature", [column, [20], [45]]);
assert.equal(counts.get("rm_solar_wasm_bulk_call"), 1);
assert.equal(counts.has("rm_solar_wasm_call"), false);
assert.equal(big.values.length, 1000);
assert.equal(big.values[999], module.f64.rossTemperature(column[999], 20, 45));

for (const bad of [() => module.bulk("nope", []), () => module.bulk("julian_day", [[1]]),
  () => module.bulk("ross_temperature", [[1]]), () => module.bulk("ross_temperature", [[1, 2], [1, 2, 3], [1]])]) {
  assert.throws(bad, (error) => error instanceof SolarError && error.status === STATUS.BAD_CALL);
}
assert.equal(module.bulk("ross_temperature", [[], [20], [45]]).values.length, 0);
console.log("bulk: ok");
