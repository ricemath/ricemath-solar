// Given the DISC reference files of tests/data, the wasm functions agree with the oracle within k eps scale.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {load, SolarError} from "../js/solar.js";

const module = await load(await WebAssembly.compile(await readFile(process.argv[2] ?? "target/wasm/solar.wasm")));
const members = {airmass_kasten1966: "airmassKasten1966", disc_kn: "discKn", disc: "disc"};
const count = {airmass_kasten1966: 1, disc_kn: 2, disc: 4};
let rows = 0, errors = 0;
for (const [type, file, eps] of [["f64", "disc", 2 ** -52], ["f32", "disc_f32", 2 ** -23]]) {
  const lines = (await readFile(new URL(`../../tests/data/${file}.tsv`, import.meta.url), "utf8")).split("\n")
    .filter((line) => line && !line.startsWith("#"));
  const head = lines.shift().split("\t");
  for (const line of lines) {
    const cell = Object.fromEntries(line.split("\t").map((v, i) => [head[i], v]));
    const input = Array.from({length: count[cell.function]}, (_, i) => Number(cell[`a${i + 1}`]));
    let value, failure;
    try { value = module[type].call(cell.function, input); } catch (error) {
      if (!(error instanceof SolarError)) throw error;
      failure = error;
    }
    if (cell.error !== "-") {
      assert(failure, `${file} ${line}: an error is expected`);
      if (cell.error.startsWith("InvalidInput:")) assert.equal(failure.input, cell.error.slice(13), line);
      else assert.equal(failure.code, "no_value", line);
      errors++;
    } else {
      assert(!failure, `${file} ${line}: ${failure}`);
      const bound = Number(cell.k) * eps * Number(cell.scale);
      assert(Math.abs(value - Number(cell.o)) <= bound, `${file} ${line}: ${value}`);
      // The named member gives the same number as the generic call.
      assert.equal(module[type][members[cell.function]](...input), value, line);
    }
    rows++;
  }
}
assert.equal(rows, 2 * (14 + 88 + 215), "rows");
assert(errors > 20, "error rows");
// One invalid input from the named member.
assert.throws(() => module.f64.disc(100, 90, 1361, 5), (error) => error instanceof SolarError && error.input === "zenith");
console.log(`wasm disc: ${rows} reference rows agree, ${errors} error rows`);
