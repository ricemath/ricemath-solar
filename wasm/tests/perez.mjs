// Given the Perez reference files of tests/data, the wasm functions agree with the oracle within k eps scale.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {load, SolarError} from "../js/solar.js";

const module = await load(await WebAssembly.compile(await readFile(process.argv[2] ?? "target/wasm/solar.wasm")));
let rows = 0;
for (const [type, file, eps] of [["f64", "perez_sky_diffuse", 2 ** -52], ["f32", "perez_sky_diffuse_f32", 2 ** -23]]) {
  const lines = (await readFile(new URL(`../../tests/data/${file}.tsv`, import.meta.url), "utf8")).split("\n")
    .filter((line) => line && !line.startsWith("#"));
  const head = lines.shift().split("\t");
  for (const line of lines) {
    const cell = Object.fromEntries(line.split("\t").map((v, i) => [head[i], v]));
    const input = [1, 2, 3, 4, 5, 6, 7, 8].map((i) => Number(cell[`a${i}`]));
    let value, failure;
    try { value = module[type].call(cell.function, input); } catch (error) {
      if (!(error instanceof SolarError)) throw error;
      failure = error;
    }
    if (cell.error !== "-") {
      assert(failure, `${file} ${line}: an error is expected`);
      if (cell.error.startsWith("InvalidInput:")) assert.equal(failure.input, cell.error.slice(13), line);
      else assert.equal(failure.code, "no_value", line);
    } else {
      assert(!failure, `${file} ${line}: ${failure}`);
      const y = cell.function === "perez_components" ? Object.values(value)[Number(cell.part)] : value;
      const bound = Number(cell.k) * eps * Number(cell.scale);
      assert(Math.abs(y - Number(cell.o)) <= bound, `${file} ${line}: ${y}`);
    }
    rows++;
  }
}
assert(rows >= 1000, "rows");
console.log(`wasm perez: ${rows} reference rows agree`);
