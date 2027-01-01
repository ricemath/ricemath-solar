// Given the register, when forms are loaded, then every supported form exists and exclusions explain why.
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {load, SolarError} from "../js/solar.js";
const solar = await load(readFileSync(process.argv[2] ?? "target/wasm/solar.wasm"));
const rows = readFileSync("docs/number-forms.tsv", "utf8").trim().split("\n").map(line => line.split("\t"));
const keys = rows.shift();
const page = readFileSync("wasm/js/number-form-exclusions.md", "utf8");
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
for (const cells of rows) {
  const row = Object.fromEntries(keys.map((key, i) => [key, cells[i]]));
  for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"]]) {
    const member = camel(row.function) + suffix;
    if (row[column] === "-") {
      assert.equal(member in solar.f64, false, member + " is absent as registered");
      continue;
    }
    assert.equal(typeof solar.f64[member] === "function" || page.includes(`\`${row.function}\``), true, member);
  }
}
// Given an exact form, when a large integer is used, then its low bit is retained.
assert.deepEqual(solar.f64.absoluteAirMassRatio(9007199254740993n, 101325n), {num: 9007199254740993n, den: 1n});
assert.deepEqual(solar.f64.absoluteAirMassRatio({num: 4n, den: 2n}, 101325n), {num: 2n, den: 1n});
for (const invalid of [{num: 1n, den: 0n}, 1n << 63n, -(1n << 63n) - 1n, 1, {num: 1, den: 2n}]) {
  assert.throws(() => solar.f64.absoluteAirMassRatio(invalid, 101325n), SolarError);
}
// Given a single-precision form, when an argument overflows, then it reports an error.
assert.throws(() => solar.f64.absoluteAirMassF32(1e40, 101325), SolarError);
assert.equal(solar.f64.absoluteAirMassF32(2, 101325), 2);

assert.deepEqual(solar.f64.absoluteAirMassRatio({num: -3n, den: -2n}, 101325n), {num: 3n, den: 2n});
assert.deepEqual(solar.f64.rossTemperatureRatio(0n, 0n, 45n), {num: 0n, den: 1n});
assert.deepEqual(solar.f64.absoluteAirMassRatio((1n << 63n) - 1n, 101325n), {num: (1n << 63n) - 1n, den: 1n});
assert.throws(() => solar.f64.absoluteAirMassRatio(-1n, 101325n), SolarError);
assert.throws(() => solar.f64.absoluteAirMassRatio(1n), SolarError);
assert.throws(() => solar.f64.absoluteAirMassF32(1), SolarError);
assert.throws(() => solar.f64.absoluteAirMassF32(NaN, 101325), SolarError);
assert.throws(() => solar.f64.absoluteAirMassF32(Infinity, 101325), SolarError);

// The register currently exposes rounded ratios only on excluded batches. Exercise
// their shared conversion guard directly so a future rounded binding cannot lose a bit.
const runtime = readFileSync("wasm/js/number-forms.js", "utf8");
const {asNumber} = await import("data:text/javascript;base64," + Buffer.from(runtime + "\nexport {asNumber};").toString("base64"));
assert.throws(() => asNumber({num: 9007199254740993n, den: 1n}, false), /losing integer precision/);
assert.throws(() => asNumber({num: 1n, den: 9007199254740993n}, false), /losing integer precision/);
assert.equal(asNumber({num: 1n, den: 2n}, false), 0.5);
console.log("number forms: coverage, exact large integers, invalid ratios, f32 overflow passed");
