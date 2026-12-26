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
  const exports = Object.fromEntries(Object.entries(instance.exports).map(([key, value]) => [key,
    typeof value !== "function" ? value : (...a) => { counts.set(key, (counts.get(key) ?? 0) + 1); return value(...a); }]));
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
assert.equal(module.bulk("ross_temperature", [[], [], []]).values.length, 0);

// Statistics in the same call: an options object; the named fields agree with the values of the plain call.
const good = Array.from(values).filter((v) => !Number.isNaN(v));
const options = {summary: true, limits: [40], histogram: {low: 0, high: 100, bins: 4}, groups: 2, groupIds: [0, 1, 0, 1]};
counts.clear();
const withStats = module.bulk("ross_temperature", [ghi, [20], [45]], options);
assert.equal(counts.get("rm_solar_wasm_bulk_call_stats"), 1);
assert(values.every((v, r) => Object.is(v, withStats.values[r])));
assert.deepEqual(Array.from(withStats.status), Array.from(status));
const sum = withStats.stats.summary;
assert.equal(sum.count, 3);
assert.equal(sum.failed, 1);
assert(Math.abs(sum.mean - good.reduce((a, b) => a + b, 0) / 3) < 1e-12);
assert.equal(sum.min, Math.min(...good));
assert.equal(sum.max, Math.max(...good));
assert.equal(withStats.stats.limits[0].below + withStats.stats.limits[0].atOrAbove, 3);
assert.equal(withStats.stats.limits[0].below, good.filter((v) => v < 40).length);
const hist = withStats.stats.histogram;
assert.equal(hist.counts.reduce((a, b) => a + b, 0) + hist.below + hist.above, 3);
assert.equal(withStats.stats.groups[0].count + withStats.stats.groups[1].count, 3);

// Merge: two parts give the statistics of the joined rows.
const part = (from, to) => module.bulk("ross_temperature", [ghi.slice(from, to), [20], [45]],
  {summary: true, limits: [40], histogram: {low: 0, high: 100, bins: 4}, firstRow: from}).stats;
const whole = module.bulk("ross_temperature", [ghi, [20], [45]],
  {summary: true, limits: [40], histogram: {low: 0, high: 100, bins: 4}}).stats;
const joined = module.mergeStats(part(0, 2), part(2, 4));
assert.equal(joined.summary.count, whole.summary.count);
assert.equal(joined.summary.failed, whole.summary.failed);
assert(Math.abs(joined.summary.mean - whole.summary.mean) < 1e-12);
assert(Math.abs(joined.summary.stdDev - whole.summary.stdDev) < 1e-12);
assert.deepEqual([joined.summary.minRow, joined.summary.maxRow], [whole.summary.minRow, whole.summary.maxRow]);
assert.deepEqual(joined.limits, whole.limits);
assert.deepEqual(joined.histogram, whole.histogram);
module.freeStats(joined);
assert.throws(() => module.mergeStats(part(0, 2), module.bulk("ross_temperature", [ghi, [20], [45]], {summary: true, limits: [1, 2]}).stats),
  (error) => error instanceof SolarError && error.status === STATUS.BAD_CALL);
assert.throws(() => module.bulk("ross_temperature", [ghi, [20], [45]], {groups: 2, groupIds: [0, 1]}),
  (error) => error instanceof SolarError && error.status === STATUS.BAD_CALL);

// An options object that asks for nothing gives the plain result.
const none = module.bulk("ross_temperature", [ghi, [20], [45]], {});
assert.equal(none.stats, undefined);
assert(values.every((v, r) => Object.is(v, none.values[r])));
console.log("bulk: ok");
