import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { load, SolarError, STATUS } from "../../wasm/js/solar.js";
import { call, engine, ExcelErrorCode, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  sandia_module_temperature,
  sandia_cell_temperature,
  faiman_temperature,
  pvsyst_temperature,
} from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization is required", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const wasm = process.env.RICEMATH_SOLAR_WASM;
assert.ok(wasm, "RICEMATH_SOLAR_WASM must name the wasm module");
const solar = await load(await readFile(wasm));
setEngine(solar);

await test("Given wasm, when temperatures dispatch, then f64 bits match", (): void => {
  for (const poa of [0, 800, 1000]) {
    assert.equal(
      sandia_module_temperature(poa, 25, 2, -3.56, -0.075),
      solar.f64.sandiaModuleTemperature(poa, 25, 2, -3.56, -0.075),
    );
    assert.equal(
      sandia_cell_temperature(poa, 25, 2, -3.56, -0.075, 3),
      solar.f64.sandiaCellTemperature(poa, 25, 2, -3.56, -0.075, 3),
    );
    assert.equal(
      faiman_temperature(poa, 25, 2, 25, 6.84),
      solar.f64.faimanTemperature(poa, 25, 2, 25, 6.84),
    );
    assert.equal(
      pvsyst_temperature(poa, 25, 2, 29, 0, 0.1, 0.9),
      solar.f64.pvsystTemperature(poa, 25, 2, 29, 0, 0.1, 0.9),
    );
  }
});

await test("Given invalid input, when called, then NUM names the input", (): void => {
  for (const poa of [-1, NaN, Infinity]) {
    assert.throws((): number => faiman_temperature(poa, 25, 2, 25, 6.84), {
      code: ExcelErrorCode.NUM,
      message: /poa_global/,
    });
  }
});

await test("Given overflow, when called, then no value maps to NUM", (): void => {
  assert.throws((): number => sandia_module_temperature(1000, 25, 2, 1000, 0), {
    code: ExcelErrorCode.NUM,
  });
});

await test("Given other failures, when called, then mapping preserves exceptions", (): void => {
  const original = new Error("outside wasm");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
  for (const status of [STATUS.NULL_POINTER, STATUS.PANIC, STATUS.UNKNOWN_ERROR, STATUS.BAD_CALL]) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new SolarError(status, "failure", "input", "reason");
        }),
      { code: ExcelErrorCode.VALUE, message: /input.*reason/ },
    );
  }
});

await test("Given an Office error factory, when mapped, then its error is thrown", (): void => {
  const custom = new Error("Office error");
  setErrorFactory((code: ExcelErrorCode, message: string): Error => {
    assert.equal(code, ExcelErrorCode.NUM);
    assert.match(message, /wind_speed/);
    return custom;
  });
  assert.throws(
    (): number => faiman_temperature(800, 25, -1, 25, 6.84),
    (error: unknown): boolean => error === custom,
  );
});
