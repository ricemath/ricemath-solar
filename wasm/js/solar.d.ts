import type {NumberForms} from "./number-forms.js";
export type {Ratio, RatioInput} from "./number-forms.js";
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
export interface PerezComponents { readonly isotropic: number; readonly circumsolar: number; readonly horizon: number }
export interface DesotoParameters { readonly il: number; readonly i0: number; readonly a: number; readonly rs: number; readonly rsh: number }
export interface MaxPowerPoint { readonly v_mp: number; readonly i_mp: number; readonly p_mp: number; readonly i_sc: number; readonly v_oc: number; readonly fill_factor: number }
export interface SunTimes { readonly transit: number; readonly sunrise: number; readonly sunset: number }
export interface Panel { readonly tilt: number; readonly azimuth: number; readonly area_m2: number; readonly efficiency: number }
export interface ClearSky { readonly linke_turbidity: number; readonly albedo: number; readonly solar_constant: number; readonly delta_t: number }
export interface PanelEnergyDayInput { readonly year: number; readonly month: number; readonly day: number; readonly utc_offset_hours: number; readonly site: Site; readonly panel: Panel; readonly sky: ClearSky; readonly steps: number }
/** Energies in Wh/m2, peak_irradiance in W/m2, sun_hours in hours, output_kwh in kWh; peak_hour is null when no step has sun. */
export interface PanelEnergyDay { readonly beam: number; readonly sky_diffuse: number; readonly ground_reflected: number; readonly plane_energy: number; readonly horizontal_energy: number; readonly peak_irradiance: number; readonly peak_hour: number | null; readonly sun_hours: number; readonly output_kwh: number }
export interface Measure { readonly value: number; readonly stdDev: number }
export type Measurable = number | Measure;
export interface Warning { readonly kind: "near_limit"; readonly input: string }
export interface MeasuredOutput { readonly value: number | null; readonly stdDev: number | null; readonly gradient: readonly number[] | null; readonly warnings: readonly Warning[]; readonly unavailable?: string }
export type MeasuredRecord<K extends string> = { readonly [P in K]: MeasuredOutput };
export type MeasurableSite = { readonly [P in keyof Site]: Measurable };
export type Result = number | readonly number[] | Geocentric | Topocentric | Components | PerezComponents | DesotoParameters | MaxPowerPoint | SunTimes;
export interface Functions extends NumberForms {
  call(name: string, args: ArrayLike<number>): Result;
  deltaT(year: number): number;
  deltaT(year: Measurable): MeasuredOutput;
  julianDay(year: number, month: number, day: number): number;
  unixToJulianDay(seconds: number): number;
  unixToJulianDay(seconds: Measurable): MeasuredOutput;
  spaGeocentric(jd: number, delta_t: number): Geocentric;
  spaGeocentric(jd: Measurable, delta_t: Measurable): MeasuredRecord<keyof Geocentric>;
  spaTopocentric(geocentric: Geocentric, site: Site): Topocentric;
  solarPosition(jd: number, delta_t: number, site: Site): Topocentric;
  solarPosition(jd: Measurable, delta_t: Measurable, site: MeasurableSite): MeasuredRecord<keyof Topocentric>;
  cosAngleOfIncidence(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number): number;
  cosAngleOfIncidence(surface_tilt: Measurable, surface_azimuth: Measurable, solar_zenith: Measurable, solar_azimuth: Measurable): MeasuredOutput;
  relativeAirMass(zenith: number): number;
  relativeAirMass(zenith: Measurable): MeasuredOutput;
  absoluteAirMass(relative_air_mass: number, pressure: number): number;
  absoluteAirMass(relative_air_mass: Measurable, pressure: Measurable): MeasuredOutput;
  extraterrestrialIrradiance(day_of_year: number, solar_constant: number): number;
  extraterrestrialIrradiance(day_of_year: Measurable, solar_constant: Measurable): MeasuredOutput;
  haurwitzGhi(zenith: number): number;
  haurwitzGhi(zenith: Measurable): MeasuredOutput;
  ineichenPerez(zenith: number, air_mass: number, linke_turbidity: number, altitude: number, dni_extra: number): Components;
  ineichenPerez(zenith: Measurable, air_mass: Measurable, linke_turbidity: Measurable, altitude: Measurable, dni_extra: Measurable): MeasuredRecord<"ghi" | "dni" | "dhi">;
  clearnessIndex(ghi: number, zenith: number, dni_extra: number): number;
  clearnessIndex(ghi: Measurable, zenith: Measurable, dni_extra: Measurable): MeasuredOutput;
  erbsDiffuseFraction(clearness_index: number): number;
  erbsDiffuseFraction(clearness_index: Measurable): MeasuredOutput;
  erbs(ghi: number, zenith: number, dni_extra: number): Components;
  erbs(ghi: Measurable, zenith: Measurable, dni_extra: Measurable): MeasuredRecord<"ghi" | "dni" | "dhi">;
  isotropicSkyDiffuse(surface_tilt: number, dhi: number): number;
  isotropicSkyDiffuse(surface_tilt: Measurable, dhi: Measurable): MeasuredOutput;
  groundDiffuse(surface_tilt: number, ghi: number, albedo: number): number;
  groundDiffuse(surface_tilt: Measurable, ghi: Measurable, albedo: Measurable): MeasuredOutput;
  beamComponent(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number): number;
  beamComponent(surface_tilt: Measurable, surface_azimuth: Measurable, solar_zenith: Measurable, solar_azimuth: Measurable, dni: Measurable): MeasuredOutput;
  hayDaviesSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, dhi: number, dni_extra: number): number;
  hayDaviesSkyDiffuse(surface_tilt: Measurable, surface_azimuth: Measurable, solar_zenith: Measurable, solar_azimuth: Measurable, dni: Measurable, dhi: Measurable, dni_extra: Measurable): MeasuredOutput;
  ashraeIam(aoi: number, b0: number): number;
  ashraeIam(aoi: Measurable, b0: Measurable): MeasuredOutput;
  martinRuizIam(aoi: number, a_r: number): number;
  martinRuizIam(aoi: Measurable, a_r: Measurable): MeasuredOutput;
  physicalIam(aoi: number, n: number, extinction: number, thickness: number): number;
  physicalIam(aoi: Measurable, n: Measurable, extinction: Measurable, thickness: Measurable): MeasuredOutput;
  sandiaModuleTemperature(poa_global: number, temp_air: number, wind_speed: number, a: number, b: number): number;
  sandiaModuleTemperature(poa_global: Measurable, temp_air: Measurable, wind_speed: Measurable, a: Measurable, b: Measurable): MeasuredOutput;
  sandiaCellTemperature(poa_global: number, temp_air: number, wind_speed: number, a: number, b: number, delta_t: number): number;
  sandiaCellTemperature(poa_global: Measurable, temp_air: Measurable, wind_speed: Measurable, a: Measurable, b: Measurable, delta_t: Measurable): MeasuredOutput;
  faimanTemperature(poa_global: number, temp_air: number, wind_speed: number, u0: number, u1: number): number;
  faimanTemperature(poa_global: Measurable, temp_air: Measurable, wind_speed: Measurable, u0: Measurable, u1: Measurable): MeasuredOutput;
  pvsystTemperature(poa_global: number, temp_air: number, wind_speed: number, u_c: number, u_v: number, module_efficiency: number, alpha_absorption: number): number;
  pvsystTemperature(poa_global: Measurable, temp_air: Measurable, wind_speed: Measurable, u_c: Measurable, u_v: Measurable, module_efficiency: Measurable, alpha_absorption: Measurable): MeasuredOutput;
  rossTemperature(poa_global: number, temp_air: number, noct: number): number;
  rossTemperature(poa_global: Measurable, temp_air: Measurable, noct: Measurable): MeasuredOutput;
  noctSimpleTemperature(poa_global: number, temp_air: number, noct: number, module_efficiency: number, transmittance_absorptance: number): number;
  noctSimpleTemperature(poa_global: Measurable, temp_air: Measurable, noct: Measurable, module_efficiency: Measurable, transmittance_absorptance: Measurable): MeasuredOutput;
  genericLinearTemperature(poa_global: number, temp_air: number, wind_speed: number, u_const: number, du_wind: number, module_efficiency: number, absorptance: number): number;
  genericLinearTemperature(poa_global: Measurable, temp_air: Measurable, wind_speed: Measurable, u_const: Measurable, du_wind: Measurable, module_efficiency: Measurable, absorptance: Measurable): MeasuredOutput;
  bolandDiffuseFraction(clearness_index: number, a: number, b: number): number;
  bolandDiffuseFraction(clearness_index: Measurable, a: Measurable, b: Measurable): MeasuredOutput;
  boland(ghi: number, zenith: number, dni_extra: number, a: number, b: number): Components;
  boland(ghi: Measurable, zenith: Measurable, dni_extra: Measurable, a: Measurable, b: Measurable): MeasuredRecord<"ghi" | "dni" | "dhi">;
  orgillHollandsDiffuseFraction(clearness_index: number): number;
  orgillHollandsDiffuseFraction(clearness_index: Measurable): MeasuredOutput;
  orgillHollands(ghi: number, zenith: number, dni_extra: number): Components;
  orgillHollands(ghi: Measurable, zenith: Measurable, dni_extra: Measurable): MeasuredRecord<"ghi" | "dni" | "dhi">;
  closureDni(ghi: number, dhi: number, zenith: number): number;
  closureDni(ghi: Measurable, dhi: Measurable, zenith: Measurable): MeasuredOutput;
  closureGhi(dni: number, dhi: number, zenith: number): number;
  closureGhi(dni: Measurable, dhi: Measurable, zenith: Measurable): MeasuredOutput;
  closureDhi(ghi: number, dni: number, zenith: number): number;
  closureDhi(ghi: Measurable, dni: Measurable, zenith: Measurable): MeasuredOutput;
  clearskyIndex(ghi: number, clearsky_ghi: number, max_index: number): number;
  clearskyIndex(ghi: Measurable, clearsky_ghi: Measurable, max_index: Measurable): MeasuredOutput;
  trackerIdealRotation(solar_zenith: number, solar_azimuth: number, axis_tilt: number, axis_azimuth: number): number;
  trackerIdealRotation(solar_zenith: Measurable, solar_azimuth: Measurable, axis_tilt: Measurable, axis_azimuth: Measurable): MeasuredOutput;
  trackerRotation(solar_zenith: number, solar_azimuth: number, axis_tilt: number, axis_azimuth: number, max_angle: number, gcr: number, backtrack: boolean | number): number;
  trackerRotation(solar_zenith: Measurable, solar_azimuth: Measurable, axis_tilt: Measurable, axis_azimuth: Measurable, max_angle: Measurable, gcr: Measurable, backtrack: boolean | number): MeasuredOutput;
  trackerSurface(rotation: number, axis_tilt: number, axis_azimuth: number): readonly [number, number];
  trackerSurface(rotation: Measurable, axis_tilt: Measurable, axis_azimuth: Measurable): readonly MeasuredOutput[];
  profileAngle(solar_zenith: number, solar_azimuth: number, surface_azimuth: number): number;
  profileAngle(solar_zenith: Measurable, solar_azimuth: Measurable, surface_azimuth: Measurable): MeasuredOutput;
  maskingAngle(surface_tilt: number, gcr: number, slant_height: number): number;
  maskingAngle(surface_tilt: Measurable, gcr: Measurable, slant_height: Measurable): MeasuredOutput;
  rowShadedFraction(profile_angle: number, surface_tilt: number, gcr: number): number;
  rowShadedFraction(profile_angle: Measurable, surface_tilt: Measurable, gcr: Measurable): MeasuredOutput;
  maskedSkyViewFactor(surface_tilt: number, masking_angle: number): number;
  maskedSkyViewFactor(surface_tilt: Measurable, masking_angle: Measurable): MeasuredOutput;
  schlickIam(aoi: number): number;
  schlickIam(aoi: Measurable): MeasuredOutput;
  sapmIam(aoi: number, b: readonly [number, number, number, number, number, number]): number;
  tableIam(aoi: number, angles: readonly number[], values: readonly number[]): number;
  sunRiseTransitSet(jd_0h_ut: number, delta_t: number, site: Site): SunTimes;
  sunRiseTransitSet(jd_0h_ut: Measurable, delta_t: Measurable, site: MeasurableSite): MeasuredRecord<keyof SunTimes>;
  hourAngle(hours_ut: number, longitude: number, equation_of_time: number): number;
  hourAngle(hours_ut: Measurable, longitude: Measurable, equation_of_time: Measurable): MeasuredOutput;
  analyticSunPosition(latitude: number, declination: number, hour_angle: number): readonly [number, number];
  analyticSunPosition(latitude: Measurable, declination: Measurable, hour_angle: Measurable): readonly MeasuredOutput[];
  sunsetHourAngle(latitude: number, declination: number): number;
  sunsetHourAngle(latitude: Measurable, declination: Measurable): MeasuredOutput;
  dailyExtraterrestrialHorizontal(latitude: number, declination: number, dni_extra: number): number;
  dailyExtraterrestrialHorizontal(latitude: Measurable, declination: Measurable, dni_extra: Measurable): MeasuredOutput;
  reindlSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, ghi: number, dhi: number, dni_extra: number): number;
  reindlSkyDiffuse(surface_tilt: Measurable, surface_azimuth: Measurable, solar_zenith: Measurable, solar_azimuth: Measurable, dni: Measurable, ghi: Measurable, dhi: Measurable, dni_extra: Measurable): MeasuredOutput;
  klucherSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, ghi: number, dhi: number): number;
  klucherSkyDiffuse(surface_tilt: Measurable, surface_azimuth: Measurable, solar_zenith: Measurable, solar_azimuth: Measurable, ghi: Measurable, dhi: Measurable): MeasuredOutput;
  kingSkyDiffuse(surface_tilt: number, solar_zenith: number, ghi: number, dhi: number): number;
  kingSkyDiffuse(surface_tilt: Measurable, solar_zenith: Measurable, ghi: Measurable, dhi: Measurable): MeasuredOutput;
  perezSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, dhi: number, dni_extra: number, airmass_absolute: number): number;
  airmassKasten1966(zenith: number): number;
  discKn(kt: number, airmass: number): number;
  disc(ghi: number, zenith: number, i0_normal: number, airmass_absolute: number): number;
  perezComponents(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, dhi: number, dni_extra: number, airmass_absolute: number): PerezComponents;
  desotoParameters(s: number, t_cell: number, alpha_sc: number, a_ref: number, il_ref: number, i0_ref: number, rsh_ref: number, rs: number, eg_ref: number, deg_dt: number): DesotoParameters;
  currentAtVoltage(v: number, il: number, i0: number, a: number, rs: number, rsh: number): number;
  voltageAtCurrent(i: number, il: number, i0: number, a: number, rs: number, rsh: number): number;
  openCircuitVoltage(il: number, i0: number, a: number, rs: number, rsh: number): number;
  shortCircuitCurrent(il: number, i0: number, a: number, rs: number, rsh: number): number;
  maxPowerPoint(il: number, i0: number, a: number, rs: number, rsh: number): MaxPowerPoint;
  airmassKasten1966(zenith: number): number;
  discKn(kt: number, airmass: number): number;
  disc(ghi: number, zenith: number, i0_normal: number, airmass_absolute: number): number;
  panelEnergyDay(input: PanelEnergyDayInput): PanelEnergyDay;
}
/**
 * These plain overloads repeat the ones above and merge in last. A type that takes the parameters of one
 * function (Parameters<...>) reads the last overload and so sees the plain signature. Calls still
 * resolve to the plain overload first.
 */
export interface Functions extends NumberForms {
  beamComponent(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number): number;
  hayDaviesSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, dhi: number, dni_extra: number): number;
  analyticSunPosition(latitude: number, declination: number, hour_angle: number): readonly [number, number];
  dailyExtraterrestrialHorizontal(latitude: number, declination: number, dni_extra: number): number;
  reindlSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, ghi: number, dhi: number, dni_extra: number): number;
  klucherSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, ghi: number, dhi: number): number;
}
/** The plain signatures only: for code that takes the parameters of one function. */
export interface PlainFunctions {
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
  perezSkyDiffuse(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, dhi: number, dni_extra: number, airmass_absolute: number): number;
  airmassKasten1966(zenith: number): number;
  discKn(kt: number, airmass: number): number;
  disc(ghi: number, zenith: number, i0_normal: number, airmass_absolute: number): number;
  perezComponents(surface_tilt: number, surface_azimuth: number, solar_zenith: number, solar_azimuth: number, dni: number, dhi: number, dni_extra: number, airmass_absolute: number): PerezComponents;
  desotoParameters(s: number, t_cell: number, alpha_sc: number, a_ref: number, il_ref: number, i0_ref: number, rsh_ref: number, rs: number, eg_ref: number, deg_dt: number): DesotoParameters;
  currentAtVoltage(v: number, il: number, i0: number, a: number, rs: number, rsh: number): number;
  voltageAtCurrent(i: number, il: number, i0: number, a: number, rs: number, rsh: number): number;
  openCircuitVoltage(il: number, i0: number, a: number, rs: number, rsh: number): number;
  shortCircuitCurrent(il: number, i0: number, a: number, rs: number, rsh: number): number;
  maxPowerPoint(il: number, i0: number, a: number, rs: number, rsh: number): MaxPowerPoint;
  airmassKasten1966(zenith: number): number;
  discKn(kt: number, airmass: number): number;
  disc(ghi: number, zenith: number, i0_normal: number, airmass_absolute: number): number;
  panelEnergyDay(input: PanelEnergyDayInput): PanelEnergyDay;
}
export interface SolarModule {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
  /** One function on a whole column of Float64Array values; an input of length 1 is used for every row. */
  bulk(name: string, inputs: ArrayLike<number>[]): BulkResult;
  /** The same call with an options object: the module calculates the statistics in the same pass. */
  bulk(name: string, inputs: ArrayLike<number>[], options: BulkStatsOptions): BulkResult;
  /** Join the statistics of two parts of a table (the same parts, limits, bins, edges and groups). */
  mergeStats(first: BulkStats, second: BulkStats): BulkStats;
  /** Free the module memory of the statistics of a result. */
  freeStats(stats: BulkStats): void;
}
export interface BulkStatsOptions {
  summary?: boolean;
  limits?: ArrayLike<number>;
  histogram?: { low: number; high: number; bins: number };
  /** The number of groups; `groupIds` has one group number for each row of the call. */
  groups?: number;
  groupIds?: ArrayLike<number>;
  /** The number of the first row of the call in the whole table. */
  firstRow?: number;
}
export interface BulkSummary {
  count: number; failed: number; mean: number; stdDev: number; hasMin: boolean; hasMax: boolean;
  minRow: number; min: number; maxRow: number; max: number;
}
export interface BulkStats {
  readonly summary: BulkSummary;
  readonly limits: { limit: number; below: number; atOrAbove: number }[];
  readonly histogram: { low: number; high: number; counts: number[]; below: number; above: number };
  readonly groups: BulkSummary[];
}
export interface BulkResult { readonly values: Float64Array; readonly status: Int32Array; readonly stats?: BulkStats }
/** With no argument, load the `solar.wasm` file packaged next to `solar.js`. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<SolarModule>;
