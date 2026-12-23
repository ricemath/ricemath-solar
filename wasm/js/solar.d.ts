export const STATUS: Readonly<{OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100}>;
export class SolarError extends Error {
  constructor(status: number, code: string, input?: string, reason?: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export interface Site { readonly latitude: number; readonly longitude: number; readonly elevation: number; readonly pressure: number; readonly temperature: number; readonly atmospheric_refraction: number }
export interface Geocentric { readonly heliocentric_longitude: number; readonly heliocentric_latitude: number; readonly radius_vector: number; readonly nutation_longitude: number; readonly nutation_obliquity: number; readonly true_obliquity: number; readonly apparent_longitude: number; readonly apparent_sidereal_time: number; readonly right_ascension: number; readonly declination: number; readonly equation_of_time: number }
export interface Topocentric { readonly hour_angle: number; readonly right_ascension: number; readonly declination: number; readonly elevation_uncorrected: number; readonly elevation: number; readonly zenith: number; readonly azimuth: number }
export interface Components { readonly ghi: number; readonly dni: number; readonly dhi: number }
export interface SunTimes { readonly transit: number; readonly sunrise: number; readonly sunset: number }
export type Result = number | readonly number[] | Geocentric | Topocentric | Components | SunTimes;
export interface Functions {
  call(name: string, args: ArrayLike<number>): Result;
  deltaT(year: number): number;
  julianDay(year: number, month: number, day: number): number;
  unixToJulianDay(seconds: number): number;
  spaGeocentric(jd: number, delta_t: number): Geocentric;
  spaTopocentric(geocentric: Geocentric, site: Site): Topocentric;
  solarPosition(jd: number, delta_t: number, site: Site): Topocentric;
  cosAngleOfIncidence(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number): number;
  relativeAirMass(zenith: number): number;
  absoluteAirMass(relative_air_mass: number, pressure: number): number;
  extraterrestrialIrradiance(day_of_year: number, solar_constant: number): number;
  haurwitzGhi(zenith: number): number;
  ineichenPerez(zenith: number, air_mass: number, linke_turbidity: number, altitude: number, dni_extra: number): Components;
  clearnessIndex(ghi: number, zenith: number, dni_extra: number): number;
  erbsDiffuseFraction(clearness_index: number): number;
  erbs(ghi: number, zenith: number, dni_extra: number): Components;
  isotropicSkyDiffuse(surface_tilt: number, dhi: number): number;
  groundDiffuse(surface_tilt: number, ghi: number, albedo: number): number;
  beamComponent(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number): number;
  hayDaviesSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, dhi: number, dni_extra: number): number;
  ashraeIam(aoi: number, b0: number): number;
  martinRuizIam(aoi: number, a_r: number): number;
  physicalIam(aoi: number, n: number, extinction: number, thickness: number): number;
  sandiaModuleTemperature(poa_global: number, temp_air: number, wind_speed: number, a: number, b: number): number;
  sandiaCellTemperature(poa_global: number, temp_air: number, wind_speed: number, a: number, b: number, delta_t: number): number;
  faimanTemperature(poa_global: number, temp_air: number, wind_speed: number, u0: number, u1: number): number;
  pvsystTemperature(poa_global: number, temp_air: number, wind_speed: number, u_c: number, u_v: number, module_efficiency: number, alpha_absorption: number): number;
  rossTemperature(poa_global: number, temp_air: number, noct: number): number;
  noctSimpleTemperature(poa_global: number, temp_air: number, noct: number, module_efficiency: number, transmittance_absorptance: number): number;
  genericLinearTemperature(poa_global: number, temp_air: number, wind_speed: number, u_const: number, du_wind: number, module_efficiency: number, absorptance: number): number;
  bolandDiffuseFraction(clearness_index: number, a: number, b: number): number;
  boland(ghi: number, zenith: number, dni_extra: number, a: number, b: number): Components;
  orgillHollandsDiffuseFraction(clearness_index: number): number;
  orgillHollands(ghi: number, zenith: number, dni_extra: number): Components;
  closureDni(ghi: number, dhi: number, zenith: number): number;
  closureGhi(dni: number, dhi: number, zenith: number): number;
  closureDhi(ghi: number, dni: number, zenith: number): number;
  clearskyIndex(ghi: number, clearsky_ghi: number, max_index: number): number;
  trackerIdealRotation(solar_zenith: number, solar_azimuth: number, axis_tilt: number, axis_azimuth: number): number;
  trackerRotation(solar_zenith: number, solar_azimuth: number, axis_tilt: number, axis_azimuth: number, max_angle: number, gcr: number, backtrack: boolean | number): number;
  trackerSurface(rotation: number, axis_tilt: number, axis_azimuth: number): readonly [number, number];
  profileAngle(solar_zenith: number, solar_azimuth: number, surface_azimuth: number): number;
  maskingAngle(surface_tilt: number, gcr: number, slant_height: number): number;
  rowShadedFraction(profile_angle: number, surface_tilt: number, gcr: number): number;
  maskedSkyViewFactor(surface_tilt: number, masking_angle: number): number;
  schlickIam(aoi: number): number;
  sapmIam(aoi: number, b: readonly [number, number, number, number, number, number]): number;
  tableIam(aoi: number, angles: readonly number[], values: readonly number[]): number;
  sunRiseTransitSet(jd_0h_ut: number, delta_t: number, site: Site): SunTimes;
  hourAngle(hours_ut: number, longitude: number, equation_of_time: number): number;
  analyticSunPosition(latitude: number, declination: number, hour_angle: number): readonly [number, number];
  sunsetHourAngle(latitude: number, declination: number): number;
  dailyExtraterrestrialHorizontal(latitude: number, declination: number, dni_extra: number): number;
  reindlSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, ghi: number, dhi: number, dni_extra: number): number;
  klucherSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, ghi: number, dhi: number): number;
  kingSkyDiffuse(surface_tilt: number, solar_zenith: number, ghi: number, dhi: number): number;
}
export interface SolarModule {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}
/** With no argument, load the `solar.wasm` file packaged next to `solar.js`. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<SolarModule>;
