// Given the single-diode reference files, every wasm result is within the tolerance of the Rust test.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {load, SolarError} from "../js/solar.js";

const module = await load(await readFile(process.argv[2] ?? "target/wasm/solar.wasm"));
const members = {
  desoto_parameters: ["desotoParameters", 10], current_at_voltage: ["currentAtVoltage", 6],
  voltage_at_current: ["voltageAtCurrent", 6], open_circuit_voltage: ["openCircuitVoltage", 5],
  short_circuit_current: ["shortCircuitCurrent", 5], max_power_point: ["maxPowerPoint", 5],
};
const num = (t) => (/^[+-]?inf/iu.test(t) ? (t.startsWith("-") ? -Infinity : Infinity) : Number(t));
let rows = 0;
for (const [file, type] of [["single_diode.tsv", "f64"], ["single_diode_f32.tsv", "f32"]]) {
  const path = new URL(`../../tests/data/${file}`, import.meta.url);
  for (const line of (await readFile(path, "utf8")).split("\n")) {
    if (!line || line.startsWith("#") || line.startsWith("function\t")) continue;
    const c = line.split("\t");
    const [member, count] = members[c[0]];
    const args = c.slice(1, 1 + count).map(num);
    if (c[11] !== "-") {
      assert.throws(() => module[type][member](...args), (e) => e instanceof SolarError && c[11] === `InvalidInput:${e.input}`, line);
    } else {
      const r = module[type][member](...args);
      const y = typeof r === "number" ? r : r[c[15]];
      const o = num(c[12]), tol = num(c[13]);
      assert(Math.abs(y - o) <= tol, `${line}: ${y}`);
      if (c[14] !== "-") assert(Math.abs(y - num(c[14])) <= tol + Math.abs(num(c[14]) - o), `${line}: route X`);
    }
    rows++;
  }
}
assert(rows > 400, "rows");
console.log(`single diode: ${rows} reference rows`);
