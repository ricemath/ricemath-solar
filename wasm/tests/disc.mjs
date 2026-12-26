// Given the DISC reference files, every wasm result is within the tolerance of the Rust test.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {load, SolarError} from "../js/solar.js";

const module = await load(await readFile(process.argv[2] ?? "target/wasm/solar.wasm"));
const members = {airmass_kasten1966: "airmassKasten1966", disc_kn: "discKn", disc: "disc"};
const num = (t) => (/^[+-]?inf/iu.test(t) ? (t.startsWith("-") ? -Infinity : Infinity) : Number(t));
const eps = {f64: 2 ** -52, f32: 2 ** -23};
let rows = 0, errors = 0;
for (const [file, type] of [["disc.tsv", "f64"], ["disc_f32.tsv", "f32"]]) {
  const path = new URL(`../../tests/data/${file}`, import.meta.url);
  let head = [];
  for (const line of (await readFile(path, "utf8")).split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const c = line.split("\t");
    if (c[0] === "function") { head = c; continue; }
    const col = (n) => c[head.indexOf(n)];
    const args = [];
    for (let i = 1; i <= 10; i++) if (col(`a${i}`) !== undefined && col(`a${i}`) !== "-") args.push(num(col(`a${i}`)));
    const member = members[c[0]];
    if (col("error") !== "-") {
      assert.throws(() => module[type][member](...args), (e) => e instanceof SolarError && col("error") === `InvalidInput:${e.input}`, line);
      errors++;
    } else {
      const y = module[type][member](...args);
      const o = num(col("o")), bound = num(col("k")) * eps[type] * num(col("scale"));
      assert(Math.abs(y - o) <= bound, `${line}: ${y}`);
      if (col("x") !== "-") assert(Math.abs(y - num(col("x"))) <= bound + Math.abs(num(col("x")) - o), `${line}: route X`);
    }
    rows++;
  }
}
assert(rows > 400 && errors > 20, "rows");
// An invalid input is an error of the wasm call, not a crash.
assert.throws(() => module.f64.disc(100, 90, 1361, 5), (e) => e instanceof SolarError && e.input === "zenith");
const dni = module.f64.disc(600, 40, 1361, 1.3);
assert(dni > 0 && dni < 1361);
console.log(`disc: ${rows} reference rows, ${errors} invalid inputs`);
