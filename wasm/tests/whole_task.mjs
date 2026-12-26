// Given the worked examples of panelEnergyDay, the module agrees within the stated tolerance,
// an absent peak hour is null, and a bad input gives the error of the package with its name.
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {load, SolarError} from "../js/solar.js";

const module = await load(await WebAssembly.compile(await readFile(process.argv[2] ?? "target/wasm/solar.wasm")));
const site = {latitude: 48, longitude: 11, elevation: 500, pressure: 954.6, temperature: 12, atmospheric_refraction: 0.5667};
const sky = (linke_turbidity) => ({linke_turbidity, albedo: 0.2, solar_constant: 1361, delta_t: 69.2});
const input = (month, day, tilt, turbidity, steps = 1440) => ({
  year: 2026, month, day, utc_offset_hours: 1, site,
  panel: {tilt, azimuth: 180, area_m2: 10, efficiency: 0.2}, sky: sky(turbidity), steps,
});
// The worked values have 3 to 4 decimals: half of the last digit is also allowed.
const close = (got, want, rel) => assert(Math.abs(got - want) <= rel * Math.abs(want) || Math.abs(got - want) <= 6e-4, `${got} ${want}`);

const summer = module.f64.panelEnergyDay(input(6, 21, 30, 3));
close(summer.beam, 7152.971, 1e-6);
close(summer.sky_diffuse, 996.253, 1e-6);
close(summer.ground_reflected, 112.939, 1e-6);
close(summer.plane_energy, 8262.164, 1e-6);
close(summer.horizontal_energy, 8429.909, 1e-6);
close(summer.peak_irradiance, 1028.0986, 1e-6);
close(summer.peak_hour, 12.2917, 1e-4);
close(summer.output_kwh, 16.52433, 1e-6);
close(module.f64.panelEnergyDay(input(6, 21, 30, 3, 288)).plane_energy, 8262.233, 1e-6);
const winter = module.f64.panelEnergyDay(input(12, 21, 60, 2.5));
close(winter.beam, 4224.028, 1e-6);
close(winter.plane_energy, 4691.478, 1e-6);
close(winter.peak_hour, 12.2417, 1e-4);
close(winter.output_kwh, 9.382956, 1e-6);

// The same result as the call by name with the flat list (same bits).
const flat = [2026, 6, 21, 1, ...Object.values(site), 30, 180, 10, 0.2, 3, 0.2, 1361, 69.2, 1440];
assert.equal(module.f64.call("panel_energy_day", flat).length, 9);
assert.equal(module.f64.call("panel_energy_day", flat)[3], summer.plane_energy);

// Polar night: energies of 0 and an absent peak hour.
const night = module.f64.panelEnergyDay({...input(12, 21, 30, 3), site: {...site, latitude: 85}});
assert.equal(night.peak_hour, null);
assert.equal(night.plane_energy, 0);

for (const [bad, name] of [
  [{...input(6, 21, 30, 3), steps: 10}, "steps"],
  [{...input(6, 21, 30, 3), month: 13}, "month"],
  [{...input(6, 21, 30, 3), sky: sky(NaN)}, "linke_turbidity"],
  [{...input(6, 21, 30, 3), panel: {tilt: 30, azimuth: 180, area_m2: -1, efficiency: 0.2}}, "area_m2"],
]) {
  assert.throws(() => module.f64.panelEnergyDay(bad), (e) => e instanceof SolarError && e.code === "invalid_input" && e.input === name, name);
}
assert.throws(() => module.f64.panelEnergyDay({}), SolarError);
console.log("whole_task ok");
