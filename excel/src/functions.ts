import type { Components } from "../../wasm/js/solar.js";
import { call, engine } from "./engine.ts";

/**
 * Estimate module temperature with caller-supplied Sandia coefficients.
 * @customfunction SANDIA_MODULE_TEMPERATURE
 * @param poa_global Plane-of-array irradiance in W/m², finite and >= 0.
 * @param temp_air Air temperature in °C, finite.
 * @param wind_speed Wind speed in m/s, finite and >= 0.
 * @param a Dimensionless empirical coefficient, finite.
 * @param b Empirical coefficient in s/m, finite.
 * @returns Module temperature in °C.
 */
export function sandia_module_temperature(
  poa_global: number,
  temp_air: number,
  wind_speed: number,
  a: number,
  b: number,
): number {
  return call(() => engine().f64.sandiaModuleTemperature(poa_global, temp_air, wind_speed, a, b));
}

/**
 * Estimate cell temperature with caller-supplied Sandia coefficients.
 * @customfunction SANDIA_CELL_TEMPERATURE
 * @param poa_global Plane-of-array irradiance in W/m², finite and >= 0.
 * @param temp_air Air temperature in °C, finite.
 * @param wind_speed Wind speed in m/s, finite and >= 0.
 * @param a Dimensionless empirical coefficient, finite.
 * @param b Empirical coefficient in s/m, finite.
 * @param delta_t Cell-minus-module temperature at 1000 W/m² in °C, finite.
 * @returns Cell temperature in °C.
 */
export function sandia_cell_temperature(
  poa_global: number,
  temp_air: number,
  wind_speed: number,
  a: number,
  b: number,
  delta_t: number,
): number {
  return call(() =>
    engine().f64.sandiaCellTemperature(poa_global, temp_air, wind_speed, a, b, delta_t),
  );
}

/**
 * Estimate module temperature with Faiman heat-loss coefficients.
 * @customfunction FAIMAN_TEMPERATURE
 * @param poa_global Plane-of-array irradiance in W/m², finite and >= 0.
 * @param temp_air Air temperature in °C, finite.
 * @param wind_speed Wind speed in m/s, finite and >= 0.
 * @param u0 Still-air heat-loss coefficient in W/(m²·K), finite and > 0.
 * @param u1 Wind heat-loss coefficient in W/(m²·K) per m/s, finite and >= 0.
 * @returns Temperature in °C.
 */
export function faiman_temperature(
  poa_global: number,
  temp_air: number,
  wind_speed: number,
  u0: number,
  u1: number,
): number {
  return call(() => engine().f64.faimanTemperature(poa_global, temp_air, wind_speed, u0, u1));
}

/**
 * Estimate temperature with the PVsyst thermal balance.
 * @customfunction PVSYST_TEMPERATURE
 * @param poa_global Plane-of-array irradiance in W/m², finite and >= 0.
 * @param temp_air Air temperature in °C, finite.
 * @param wind_speed Wind speed in m/s, finite and >= 0.
 * @param u_c Still-air heat-loss coefficient in W/(m²·K), finite and > 0.
 * @param u_v Wind heat-loss coefficient in W/(m²·K) per m/s, finite and >= 0.
 * @param module_efficiency Dimensionless electrical efficiency, finite in [0, 1).
 * @param alpha_absorption Dimensionless absorption fraction, finite in [0, 1].
 * @returns Temperature in °C.
 */
export function pvsyst_temperature(
  poa_global: number,
  temp_air: number,
  wind_speed: number,
  u_c: number,
  u_v: number,
  module_efficiency: number,
  alpha_absorption: number,
): number {
  return call(() =>
    engine().f64.pvsystTemperature(
      poa_global,
      temp_air,
      wind_speed,
      u_c,
      u_v,
      module_efficiency,
      alpha_absorption,
    ),
  );
}

function componentRow({ ghi, dni, dhi }: Components): number[] {
  return [ghi, dni, dhi];
}
/** Estimate Ross cell temperature.
 * @customfunction ROSS_TEMPERATURE
 * @param poa_global Irradiance in W/m², finite >= 0.
 * @param temp_air Air temperature in °C, finite.
 * @param noct Nominal cell temperature in °C, finite > 20.
 * @returns Cell temperature in °C. */
export const ross_temperature = (poa_global: number, temp_air: number, noct: number): number =>
  call(() => engine().f64.rossTemperature(poa_global, temp_air, noct));
/** Estimate corrected NOCT cell temperature.
 * @customfunction NOCT_SIMPLE_TEMPERATURE
 * @param poa_global Irradiance in W/m², finite >= 0.
 * @param temp_air Air temperature in °C, finite.
 * @param noct Nominal cell temperature in °C, finite > 20.
 * @param module_efficiency Efficiency fraction, finite in [0, 1).
 * @param transmittance_absorptance Optical fraction, finite in [2^-1022, 1].
 * @returns Cell temperature in °C. */
export const noct_simple_temperature = (
  poa_global: number,
  temp_air: number,
  noct: number,
  module_efficiency: number,
  transmittance_absorptance: number,
): number =>
  call(() =>
    engine().f64.noctSimpleTemperature(
      poa_global,
      temp_air,
      noct,
      module_efficiency,
      transmittance_absorptance,
    ),
  );
/** Estimate cell temperature with linear heat loss.
 * @customfunction GENERIC_LINEAR_TEMPERATURE
 * @param poa_global Irradiance in W/m², finite >= 0.
 * @param temp_air Air temperature in °C, finite.
 * @param wind_speed Wind speed in m/s, finite >= 0.
 * @param u_const Heat loss in W/(m²·K), finite > 0.
 * @param du_wind Wind heat loss in W/(m²·K) per m/s, finite >= 0.
 * @param module_efficiency Efficiency fraction, finite in [0, 1).
 * @param absorptance Absorption fraction, finite in [2^-1022, 1].
 * @returns Cell temperature in °C. */
export const generic_linear_temperature = (
  poa_global: number,
  temp_air: number,
  wind_speed: number,
  u_const: number,
  du_wind: number,
  module_efficiency: number,
  absorptance: number,
): number =>
  call(() =>
    engine().f64.genericLinearTemperature(
      poa_global,
      temp_air,
      wind_speed,
      u_const,
      du_wind,
      module_efficiency,
      absorptance,
    ),
  );
/** Estimate Haurwitz clear-sky global irradiance.
 * @customfunction HAURWITZ_GHI
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @returns Global irradiance in W/m². */
export const haurwitz_ghi = (zenith: number): number =>
  call(() => engine().f64.haurwitzGhi(zenith));
/** Estimate Ineichen-Perez clear-sky components.
 * @customfunction INEICHEN_PEREZ
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @param air_mass Absolute air mass, dimensionless, finite > 0.
 * @param linke_turbidity Turbidity, dimensionless, finite >= 1.
 * @param altitude Altitude in metres, finite in [-1000, 10000].
 * @param dni_extra Normal irradiance in W/m², finite > 0.
 * @returns One row: ghi, dni, dhi in W/m². */
export const ineichen_perez = (
  zenith: number,
  air_mass: number,
  linke_turbidity: number,
  altitude: number,
  dni_extra: number,
): number[][] =>
  call(() => [
    componentRow(
      engine().f64.ineichenPerez(zenith, air_mass, linke_turbidity, altitude, dni_extra),
    ),
  ]);
/** Normalize GHI to the clearness index.
 * @customfunction CLEARNESS_INDEX
 * @param ghi Global irradiance in W/m², finite >= 0.
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @param dni_extra Normal irradiance in W/m², finite > 0.
 * @returns Dimensionless index. */
export const clearness_index = (ghi: number, zenith: number, dni_extra: number): number =>
  call(() => engine().f64.clearnessIndex(ghi, zenith, dni_extra));
/** Estimate the Erbs diffuse fraction.
 * @customfunction ERBS_DIFFUSE_FRACTION
 * @param clearness_index Index, dimensionless, finite in [0, 1].
 * @returns Dimensionless fraction. */
export const erbs_diffuse_fraction = (clearness_index: number): number =>
  call(() => engine().f64.erbsDiffuseFraction(clearness_index));
/** Decompose GHI with the Erbs model.
 * @customfunction ERBS
 * @param ghi Global irradiance in W/m², finite >= 0.
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @param dni_extra Normal irradiance in W/m², finite > 0.
 * @returns One row: ghi, dni, dhi in W/m². */
export const erbs = (ghi: number, zenith: number, dni_extra: number): number[][] =>
  call(() => [componentRow(engine().f64.erbs(ghi, zenith, dni_extra))]);
/** Estimate the Boland diffuse fraction.
 * @customfunction BOLAND_DIFFUSE_FRACTION
 * @param clearness_index Index, dimensionless, finite in [0, 1].
 * @param a Fit coefficient, dimensionless, finite.
 * @param b Fit coefficient, dimensionless, finite.
 * @returns Dimensionless fraction. */
export const boland_diffuse_fraction = (clearness_index: number, a: number, b: number): number =>
  call(() => engine().f64.bolandDiffuseFraction(clearness_index, a, b));
/** Decompose GHI with the Boland model.
 * @customfunction BOLAND
 * @param ghi Global irradiance in W/m², finite >= 0.
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @param dni_extra Normal irradiance in W/m², finite > 0.
 * @param a Fit coefficient, dimensionless, finite.
 * @param b Fit coefficient, dimensionless, finite.
 * @returns One row: ghi, dni, dhi in W/m². */
export const boland = (
  ghi: number,
  zenith: number,
  dni_extra: number,
  a: number,
  b: number,
): number[][] => call(() => [componentRow(engine().f64.boland(ghi, zenith, dni_extra, a, b))]);
/** Estimate the Orgill-Hollands diffuse fraction.
 * @customfunction ORGILL_HOLLANDS_DIFFUSE_FRACTION
 * @param clearness_index Index, dimensionless, finite in [0, 1].
 * @returns Dimensionless fraction. */
export const orgill_hollands_diffuse_fraction = (clearness_index: number): number =>
  call(() => engine().f64.orgillHollandsDiffuseFraction(clearness_index));
/** Decompose GHI with the Orgill-Hollands model.
 * @customfunction ORGILL_HOLLANDS
 * @param ghi Global irradiance in W/m², finite >= 0.
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @param dni_extra Normal irradiance in W/m², finite > 0.
 * @returns One row: ghi, dni, dhi in W/m². */
export const orgill_hollands = (ghi: number, zenith: number, dni_extra: number): number[][] =>
  call(() => [componentRow(engine().f64.orgillHollands(ghi, zenith, dni_extra))]);
/** Recover direct normal irradiance by closure.
 * @customfunction CLOSURE_DNI
 * @param ghi Global irradiance in W/m², finite >= 0.
 * @param dhi Diffuse irradiance in W/m², finite in [0, ghi].
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @returns Direct normal irradiance in W/m². */
export const closure_dni = (ghi: number, dhi: number, zenith: number): number =>
  call(() => engine().f64.closureDni(ghi, dhi, zenith));
/** Recover global horizontal irradiance by closure.
 * @customfunction CLOSURE_GHI
 * @param dni Direct normal irradiance in W/m², finite >= 0.
 * @param dhi Diffuse irradiance in W/m², finite >= 0.
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @returns Global horizontal irradiance in W/m². */
export const closure_ghi = (dni: number, dhi: number, zenith: number): number =>
  call(() => engine().f64.closureGhi(dni, dhi, zenith));
/** Recover diffuse horizontal irradiance by closure.
 * @customfunction CLOSURE_DHI
 * @param ghi Global irradiance in W/m², finite >= 0.
 * @param dni Direct normal irradiance in W/m², finite >= 0.
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @returns Diffuse horizontal irradiance in W/m². */
export const closure_dhi = (ghi: number, dni: number, zenith: number): number =>
  call(() => engine().f64.closureDhi(ghi, dni, zenith));
/** Normalize GHI to a capped clear-sky index.
 * @customfunction CLEARSKY_INDEX
 * @param ghi Global irradiance in W/m², finite >= 0.
 * @param clearsky_ghi Clear-sky irradiance in W/m², finite >= 0.
 * @param max_index Index cap, dimensionless, finite > 0.
 * @returns Dimensionless index. */
export const clearsky_index = (ghi: number, clearsky_ghi: number, max_index: number): number =>
  call(() => engine().f64.clearskyIndex(ghi, clearsky_ghi, max_index));
/** Project the sun direction onto a surface normal.
 * @customfunction COS_ANGLE_OF_INCIDENCE
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param surface_azimuth Azimuth in degrees east of north, finite in [-360, 360].
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth in degrees east of north, finite in [-360, 360].
 * @returns Dimensionless cosine in [-1, 1]. */
export const cos_angle_of_incidence = (
  surface_tilt: number,
  surface_azimuth: number,
  solar_zenith: number,
  solar_azimuth: number,
): number =>
  call(() =>
    engine().f64.cosAngleOfIncidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth),
  );
/** Estimate relative optical air mass.
 * @customfunction RELATIVE_AIR_MASS
 * @param zenith Zenith in degrees, finite in [0, 180].
 * @returns Dimensionless air mass. */
export const relative_air_mass = (zenith: number): number =>
  call(() => engine().f64.relativeAirMass(zenith));
/** Correct air mass for atmospheric pressure.
 * @customfunction ABSOLUTE_AIR_MASS
 * @param relative_air_mass Relative air mass, dimensionless, finite > 0.
 * @param pressure Pressure in Pa, finite > 0.
 * @returns Dimensionless air mass. */
export const absolute_air_mass = (relative_air_mass: number, pressure: number): number =>
  call(() => engine().f64.absoluteAirMass(relative_air_mass, pressure));
/** Estimate normal extraterrestrial irradiance.
 * @customfunction EXTRATERRESTRIAL_IRRADIANCE
 * @param day_of_year Day of year, finite in [1, 367); fractions allowed.
 * @param solar_constant Solar constant in W/m², finite > 0.
 * @returns Normal irradiance in W/m². */
export const extraterrestrial_irradiance = (day_of_year: number, solar_constant: number): number =>
  call(() => engine().f64.extraterrestrialIrradiance(day_of_year, solar_constant));
/** Calculate ideal single-axis tracker rotation.
 * @customfunction TRACKER_IDEAL_ROTATION
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth in degrees east of north, finite in [-360, 360].
 * @param axis_tilt Axis tilt in degrees, finite in [0, 90).
 * @param axis_azimuth Axis azimuth in degrees east of north, finite in [-360, 360].
 * @returns Rotation in degrees. */
export const tracker_ideal_rotation = (
  solar_zenith: number,
  solar_azimuth: number,
  axis_tilt: number,
  axis_azimuth: number,
): number =>
  call(() =>
    engine().f64.trackerIdealRotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth),
  );
/** Calculate limited tracker rotation with optional backtracking.
 * @customfunction TRACKER_ROTATION
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth in degrees east of north, finite in [-360, 360].
 * @param axis_tilt Axis tilt in degrees, finite in [0, 90).
 * @param axis_azimuth Axis azimuth in degrees east of north, finite in [-360, 360].
 * @param max_angle Travel limit in degrees, finite in (0, 90].
 * @param gcr Ground coverage fraction, finite in (0, 1].
 * @param backtrack TRUE or nonzero enables backtracking; FALSE or zero disables it.
 * @returns Rotation in degrees. */
export const tracker_rotation = (
  solar_zenith: number,
  solar_azimuth: number,
  axis_tilt: number,
  axis_azimuth: number,
  max_angle: number,
  gcr: number,
  backtrack: boolean | number,
): number =>
  call(() =>
    engine().f64.trackerRotation(
      solar_zenith,
      solar_azimuth,
      axis_tilt,
      axis_azimuth,
      max_angle,
      gcr,
      backtrack,
    ),
  );
/** Calculate the tracker surface orientation.
 * @customfunction TRACKER_SURFACE
 * @param rotation Rotation in degrees, finite in [-180, 180].
 * @param axis_tilt Axis tilt in degrees, finite in [0, 90).
 * @param axis_azimuth Axis azimuth in degrees east of north, finite in [-360, 360].
 * @returns One row: surface_tilt, surface_azimuth in degrees. */
export const tracker_surface = (
  rotation: number,
  axis_tilt: number,
  axis_azimuth: number,
): number[][] => call(() => [[...engine().f64.trackerSurface(rotation, axis_tilt, axis_azimuth)]]);
/** Calculate sun elevation perpendicular to rows.
 * @customfunction PROFILE_ANGLE
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth in degrees east of north, finite in [-360, 360].
 * @param surface_azimuth Azimuth in degrees east of north, finite in [-360, 360].
 * @returns Profile angle in degrees. */
export const profile_angle = (
  solar_zenith: number,
  solar_azimuth: number,
  surface_azimuth: number,
): number => call(() => engine().f64.profileAngle(solar_zenith, solar_azimuth, surface_azimuth));
/** Calculate the obstruction angle of the adjacent row.
 * @customfunction MASKING_ANGLE
 * @param surface_tilt Tilt in degrees, finite in [0, 90].
 * @param gcr Ground coverage fraction, finite in (0, 1].
 * @param slant_height Fractional slant height, finite in [0, 1].
 * @returns Masking angle in degrees. */
export const masking_angle = (surface_tilt: number, gcr: number, slant_height: number): number =>
  call(() => engine().f64.maskingAngle(surface_tilt, gcr, slant_height));
