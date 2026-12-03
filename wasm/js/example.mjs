import {readFileSync} from "node:fs";
import {load, SolarError} from "./solar.js";

const solar = await load(readFileSync(process.argv[2]));
console.log("julianDay", solar.f64.julianDay(2000, 1, 1.5));
console.log("relativeAirMass", solar.f64.relativeAirMass(30));
console.log("haurwitzGhi", solar.f64.haurwitzGhi(30));
const components = solar.f32.erbs(500, 40, 1367);
console.log("erbs_f32", "ghi", components.ghi, "dni", components.dni, "dhi", components.dhi);
console.log("faimanTemperature", solar.f64.faimanTemperature(800, 20, 1, 25, 6.84));
try {
  solar.f64.relativeAirMass(-1);
} catch (error) {
  if (!(error instanceof SolarError)) throw error;
  console.log("error", "status", error.status, "code", error.code, "input", error.input, "reason", error.reason);
}
