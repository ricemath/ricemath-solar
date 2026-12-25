import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load } from "../../wasm/js/solar.js";
import { ExcelErrorCode, setEngine, setErrorFactory } from "../src/engine.ts";
import { airmass_kasten1966, disc, disc_kn } from "../src/functions.ts";

const wasm = process.env.RICEMATH_SOLAR_WASM;
assert.ok(wasm, "RICEMATH_SOLAR_WASM must name the wasm module");
const solar = await load(await readFile(wasm));
setEngine(solar);

await test("Given the DISC functions, when called, then the wasm results are returned", (): void => {
  assert.equal(airmass_kasten1966(40), solar.f64.airmassKasten1966(40));
  assert.equal(disc_kn(0.5, 1.5), solar.f64.discKn(0.5, 1.5));
  assert.equal(disc(600, 40, 1361, 1.3), solar.f64.disc(600, 40, 1361, 1.3));
  assert.ok(Math.abs(disc(600, 40, 1361, 1.3) - 333.36512267) < 1e-8);
});

await test("Given a zenith of 90 degrees, when DISC is called, then #NUM! names zenith", (): void => {
  setErrorFactory((code: ExcelErrorCode, message: string): Error => {
    assert.equal(code, ExcelErrorCode.NUM);
    return new Error(message);
  });
  assert.throws((): number => disc(600, 90, 1361, 1.3), /zenith/);
});
