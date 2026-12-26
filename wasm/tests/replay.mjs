// Given native fixture records, every wasm result must have identical status and bits.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {load, SolarError} from "../js/solar.js";

const compiled = await WebAssembly.compile(await readFile(process.argv[2] ?? "target/wasm/solar.wasm"));
assert.deepEqual(WebAssembly.Module.imports(compiled), [], "module has no imports");
const module = await load(compiled);
const text = await readFile(process.argv[3] ?? "target/wasm/fixture_results.tsv", "utf8");
const buffer = new DataView(new ArrayBuffer(8));
const bits = (number) => {
  buffer.setFloat64(0, number, true);
  return buffer.getBigUint64(0, true).toString(16).padStart(16, "0");
};
const numbers = (hex) => hex === "-" ? [] : hex.split(",").map((value) => {
  assert.match(value, /^[0-9a-f]{16}$/u);
  buffer.setBigUint64(0, BigInt(`0x${value}`), true);
  return buffer.getFloat64(0, true);
});
const resultBits = (value) => (typeof value === "number" ? [value] : Object.values(value)).map(bits).join(",") || "-";
let count = 0, end = false, differences = 0;
const seen = new Set();
const examples = new Map();
for (const line of text.trimEnd().split("\n")) {
  assert(!end, "no data after END");
  if (line.startsWith("END ")) {
    assert.equal(line, `END ${count}`, "record count");
    end = true;
    continue;
  }
  const columns = line.split("\t");
  assert.equal(columns.length, 8, "record columns");
  const [tag, type, fn, caseName, args, expected, status, field] = columns;
  assert.equal(tag, "R");
  assert(["f32", "f64"].includes(type));
  const name = module.functionNames[Number(fn)];
  assert(name, "known function number");
  const input = numbers(args);
  let actual = "-", code = 0, detail = "-";
  try { actual = resultBits(module[type].call(name, input)); }
  catch (error) {
    if (!(error instanceof SolarError)) throw error;
    code = error.status;
    detail = error.input || "-";
  }
  if (actual !== expected || String(code) !== status || detail !== field) {
    if (differences++ < 20) console.error(`${type} ${name} ${caseName}: ${actual}/${code}/${detail} != ${expected}/${status}/${field}`);
  }
  seen.add(Number(fn));
  if (code === 0 && !examples.has(name)) examples.set(name, input);
  count++;
}
assert(end, "END record exists");
// The whole-task function takes sites, panels and skies: no shared fixture row has that shape.
// wasm/tests/whole_task.mjs and the Rust test in wasm/src/lib.rs check its bits instead.
const dedicated = new Set(["panel_energy_day"]);
const names = module.functionNames.filter((name) => !dedicated.has(name));
assert.equal(seen.size, names.length, "every function has a record");
for (const name of dedicated) assert(module.functionNames.includes(name), `${name} is exported`);
assert.equal(differences, 0, "native/wasm differences");
// Named scalar, record and tuple members must agree with the generic call.
for (const [member, name] of [["haurwitzGhi", "haurwitz_ghi"], ["erbs", "erbs"], ["trackerSurface", "tracker_surface"]]) {
  const args = examples.get(name);
  assert(args, `${name} has a successful fixture`);
  for (const type of ["f64", "f32"])
    assert.equal(resultBits(module[type][member](...args)), resultBits(module[type].call(name, args)), member);
}
console.log(`wasm replay: ${count} fixture rows with equal bits`);
