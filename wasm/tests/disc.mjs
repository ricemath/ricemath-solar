// Given the DISC reference files of tests/data, the wasm functions agree with the oracle within k eps scale.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {load, SolarError} from "../js/solar.js";

const module = await load(await WebAssembly.compile(await readFile(process.argv[2] ?? "target/wasm/solar.wasm")));
const member = {airmass_kasten1966: "airmassKasten1966", disc_kn: "discKn", disc: "disc"};
let rows = 0, errors = 0;
for (const [type, file, eps] of [["f64", "disc", 2 ** -52], ["f32", "disc_f32", 2 ** -23]]) {
  const lines = (await readFile(new URL(`../../tests/data/${file}.tsv`, import.meta.url), "utf8")).split("\n")
    .filter((line) => line && !line.startsWith("#"));
  const head = lines.shift().split("\t");
  for (const line of lines) {
    const cell = Object.fromEntries(line.split("\t").map((v, i) => [head[i], v]));
    const input = [1, 2, 3, 4].map((i) => cell[`a${i}`]).filter((v) => v !== "-").map(Number);
    let value, failure;
    try { value = module[type][member[cell.function]](...input); } catch (error) {
      if (!(error instanceof SolarError)) throw error;
      failure = error;
    }
    if (cell.error !== "-") {
      assert(failure, `${file} ${line}: an error is expected`);
      assert.equal(failure.input, cell.error.slice(13), line);
      errors++;
    } else {
      assert(!failure, `${file} ${line}: ${failure}`);
      const bound = Number(cell.k) * eps * Number(cell.scale);
      assert(Math.abs(value - Number(cell.o)) <= bound, `${file} ${line}: ${value}`);
    }
    rows++;
  }
}
assert.equal(rows, 634, "rows");
assert(errors > 50, "error rows");
// The generic call and the named member give the same value, and an invalid input names its argument.
assert.equal(module.f64.call("disc", [600, 40, 1361, 1.3]), module.f64.disc(600, 40, 1361, 1.3));
assert.throws(() => module.f64.disc(100, 90, 1361, 5), (error) => error instanceof SolarError && error.input === "zenith");
console.log(`wasm disc: ${rows} reference rows agree`);
