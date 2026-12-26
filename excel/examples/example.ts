import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/solar.js";
import { setEngine } from "../src/engine.ts";
import * as solar from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <solar.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, evaluate: () => number): void {
  try {
    console.log(`${formula} | ${evaluate().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error) || typeof error.code !== "string") {
      throw error;
    }
    console.log(`${formula} | ${error.code} | ${error.message}`);
  }
}

console.log("Formula | Value | Hover message (errors only)");
cell("=SOLAR.JULIAN_DAY(2000,1,1.5)", (): number => solar.julian_day(2000, 1, 1.5));
cell("=SOLAR.RELATIVE_AIR_MASS(30)", (): number => solar.relative_air_mass(30));
cell("=SOLAR.HAURWITZ_GHI(30)", (): number => solar.haurwitz_ghi(30));
cell("=SOLAR.ERBS_DIFFUSE_FRACTION(0.5)", (): number => solar.erbs_diffuse_fraction(0.5));
cell("=SOLAR.FAIMAN_TEMPERATURE(800,25,2,25,6.84)", (): number =>
  solar.faiman_temperature(800, 25, 2, 25, 6.84),
);
cell("=SOLAR.RELATIVE_AIR_MASS(-1)", (): number => solar.relative_air_mass(-1));
cell("=SOLAR.SAPM_IAM(30,{1,0})", (): number => solar.sapm_iam(30, [[1, 0]]));
cell("=SOLAR.AIRMASS_KASTEN1966(30)", (): number => solar.airmass_kasten1966(30));
cell("=SOLAR.DISC_KN(0.5,1.5)", (): number => solar.disc_kn(0.5, 1.5));
cell("=SOLAR.DISC(600,40,1361,1.3)", (): number => solar.disc(600, 40, 1361, 1.3));
cell("=SOLAR.DISC(600,90,1361,1.3)", (): number => solar.disc(600, 90, 1361, 1.3));
