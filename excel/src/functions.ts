import { SolarError, STATUS } from "../../wasm/js/solar.js";
import type { Components, Geocentric, Site, Functions } from "../../wasm/js/solar.js";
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

function componentRow({ ghi, dni, dhi }: Components): number[][] {
  return [[ghi, dni, dhi]];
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
  call(() =>
    componentRow(
      engine().f64.ineichenPerez(zenith, air_mass, linke_turbidity, altitude, dni_extra),
    ),
  );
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
  call(() => componentRow(engine().f64.erbs(ghi, zenith, dni_extra)));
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
): number[][] => call(() => componentRow(engine().f64.boland(ghi, zenith, dni_extra, a, b)));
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
  call(() => componentRow(engine().f64.orgillHollands(ghi, zenith, dni_extra)));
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

const siteKeys = "latitude longitude elevation pressure temperature atmospheric_refraction".split(
  " ",
) as (keyof Site)[];
const geoKeys =
  "heliocentric_longitude heliocentric_latitude radius_vector nutation_longitude nutation_obliquity true_obliquity apparent_longitude apparent_sidereal_time right_ascension declination equation_of_time".split(
    " ",
  ) as (keyof Geocentric)[];
function resultRow(value: object): number[][] {
  return [Object.values(value) as number[]];
}
function rangeRecord<K extends string>(range: number[][], keys: readonly K[]): Record<K, number> {
  const values = range.flat();
  if (values.length !== keys.length)
    throw new SolarError(
      STATUS.BAD_CALL,
      "bad_call",
      "range",
      `expected ${String(keys.length)} cells`,
    );
  return Object.fromEntries(keys.map((key, i) => [key, values[i]])) as Record<K, number>;
}
/** Estimate clear-sky panel energy over one local calendar day.
 * @customfunction PANEL_ENERGY_DAY
 * @param year Calendar year in the SPA range.
 * @param month Calendar month in [1, 12].
 * @param day Valid day of the calendar month.
 * @param utc_offset_hours Local time minus UTC in hours, finite in [-14, 14].
 * @param site Six cells: latitude and longitude in degrees, elevation in m, pressure in hPa, temperature in °C, atmospheric_refraction in degrees.
 * @param panel Four cells: tilt and azimuth in degrees, area_m2 in m², efficiency as a fraction.
 * @param sky Four cells: linke_turbidity, albedo, solar_constant in W/m², delta_t in seconds.
 * @param steps Integer integration count in [24, 86400].
 * @returns One row: beam, sky_diffuse, ground_reflected, plane_energy, horizontal_energy in Wh/m², peak_irradiance in W/m², peak_hour in local hours (0 if absent), sun_hours in h, output_kwh in kWh. */
export const panel_energy_day = (
  year: number,
  month: number,
  day: number,
  utc_offset_hours: number,
  site: number[][],
  panel: number[][],
  sky: number[][],
  steps: number,
): number[][] =>
  call(() => {
    const result = engine().f64.panelEnergyDay({
      year,
      month,
      day,
      utc_offset_hours,
      site: rangeRecord(site, siteKeys),
      panel: rangeRecord(panel, ["tilt", "azimuth", "area_m2", "efficiency"]),
      sky: rangeRecord(sky, ["linke_turbidity", "albedo", "solar_constant", "delta_t"]),
      steps,
    });
    return [
      [
        result.beam,
        result.sky_diffuse,
        result.ground_reflected,
        result.plane_energy,
        result.horizontal_energy,
        result.peak_irradiance,
        result.peak_hour ?? 0,
        result.sun_hours,
        result.output_kwh,
      ],
    ];
  });
/** Calculate the shaded fraction of a row.
 * @customfunction ROW_SHADED_FRACTION
 * @param profile_angle Profile angle in degrees, finite in [0, 180].
 * @param surface_tilt Tilt in degrees, finite in [0, 90].
 * @param gcr Ground coverage ratio, finite in (0, 1].
 * @returns Dimensionless fraction in [0, 1]. */
export const row_shaded_fraction = (
  profile_angle: number,
  surface_tilt: number,
  gcr: number,
): number => call(() => engine().f64.rowShadedFraction(profile_angle, surface_tilt, gcr));
/** Calculate the masked sky view factor.
 * @customfunction MASKED_SKY_VIEW_FACTOR
 * @param surface_tilt Tilt in degrees, finite in [0, 90].
 * @param masking_angle Masking angle in degrees, finite in [0, 90].
 * @returns Dimensionless factor in [0, 1]. */
export const masked_sky_view_factor = (surface_tilt: number, masking_angle: number): number =>
  call(() => engine().f64.maskedSkyViewFactor(surface_tilt, masking_angle));
/** Calculate the ASHRAE incidence modifier.
 * @customfunction ASHRAE_IAM
 * @param aoi Incidence angle in degrees, finite in [0, 180].
 * @param b0 Dimensionless coefficient, finite >= 0.
 * @returns Dimensionless modifier. */
export const ashrae_iam = (aoi: number, b0: number): number =>
  call(() => engine().f64.ashraeIam(aoi, b0));
/** Calculate the Martin-Ruiz incidence modifier.
 * @customfunction MARTIN_RUIZ_IAM
 * @param aoi Incidence angle in degrees, finite in [0, 180].
 * @param a_r Dimensionless coefficient, finite > 0.
 * @returns Dimensionless modifier. */
export const martin_ruiz_iam = (aoi: number, a_r: number): number =>
  call(() => engine().f64.martinRuizIam(aoi, a_r));
/** Calculate the physical incidence modifier.
 * @customfunction PHYSICAL_IAM
 * @param aoi Incidence angle in degrees, finite in [0, 180].
 * @param n Refractive index, finite >= 1.
 * @param extinction Extinction in 1/m, finite >= 0.
 * @param thickness Thickness in metres, finite >= 0.
 * @returns Dimensionless modifier. */
export const physical_iam = (
  aoi: number,
  n: number,
  extinction: number,
  thickness: number,
): number => call(() => engine().f64.physicalIam(aoi, n, extinction, thickness));
/** Calculate the Schlick incidence modifier.
 * @customfunction SCHLICK_IAM
 * @param aoi Incidence angle in degrees, finite in [0, 180].
 * @returns Dimensionless modifier. */
export const schlick_iam = (aoi: number): number => call(() => engine().f64.schlickIam(aoi));
/** Calculate the SAPM incidence modifier.
 * @customfunction SAPM_IAM
 * @param aoi Incidence angle in degrees, finite in [0, 180].
 * @param b Six finite coefficients b0 to b5, row by row, units degree^-i.
 * @returns Dimensionless modifier. */
export const sapm_iam = (aoi: number, b: number[][]): number =>
  call(() =>
    engine().f64.sapmIam(aoi, b.flat() as [number, number, number, number, number, number]),
  );
/** Interpolate an incidence modifier table.
 * @customfunction TABLE_IAM
 * @param aoi Incidence angle in degrees, finite in [0, 180].
 * @param angles At least two strictly rising finite degrees in [0, 90], row by row.
 * @param values Matching finite dimensionless values >= 0, row by row.
 * @returns Dimensionless modifier. */
export const table_iam = (aoi: number, angles: number[][], values: number[][]): number =>
  call(() => engine().f64.tableIam(aoi, angles.flat(), values.flat()));
/** Calculate geocentric SPA coordinates.
 * @customfunction SPA_GEOCENTRIC
 * @param jd UT Julian day in days, finite in [990557.5, 3912880.5].
 * @param delta_t TT minus UT in seconds, finite in [-8000, 8000].
 * @returns One row: heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time; degrees, AU for radius_vector, minutes for equation_of_time. */
export const spa_geocentric = (jd: number, delta_t: number): number[][] =>
  call(() => resultRow(engine().f64.spaGeocentric(jd, delta_t)));
/** Calculate topocentric SPA coordinates.
 * @customfunction SPA_TOPOCENTRIC
 * @param geocentric Eleven cells in SPA field order: heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time; right_ascension and apparent_sidereal_time finite degrees, declination [-90,90] degrees, radius_vector > 0 AU; other fields unused.
 * @param site Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees.
 * @returns One row: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth in degrees. */
export const spa_topocentric = (geocentric: number[][], site: number[][]): number[][] =>
  call(() =>
    resultRow(
      engine().f64.spaTopocentric(rangeRecord(geocentric, geoKeys), rangeRecord(site, siteKeys)),
    ),
  );
/** Calculate apparent solar position.
 * @customfunction SOLAR_POSITION
 * @param jd UT Julian day in days, finite in [990557.5, 3912880.5].
 * @param delta_t TT minus UT in seconds, finite in [-8000, 8000].
 * @param site Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees.
 * @returns One row: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth in degrees. */
export const solar_position = (jd: number, delta_t: number, site: number[][]): number[][] =>
  call(() => resultRow(engine().f64.solarPosition(jd, delta_t, rangeRecord(site, siteKeys))));
/** Estimate sunrise, transit and sunset.
 * @customfunction SUN_RISE_TRANSIT_SET
 * @param jd_0h_ut Midnight UT Julian day ending in .5; neighbouring TT midnights in SPA range.
 * @param delta_t TT minus UT in seconds, finite in [-8000, 8000].
 * @param site Six finite cells: latitude [-90,90] degrees, longitude [-180,180] degrees, elevation >= -6500000 m, pressure (0,5000] mbar, temperature [-273,6000] °C, atmospheric_refraction [-5,5] degrees.
 * @returns One row: transit, sunrise, sunset as fractions of a UT day. */
export const sun_rise_transit_set = (
  jd_0h_ut: number,
  delta_t: number,
  site: number[][],
): number[][] =>
  call(() =>
    resultRow(engine().f64.sunRiseTransitSet(jd_0h_ut, delta_t, rangeRecord(site, siteKeys))),
  );
/** Calculate solar hour angle.
 * @customfunction HOUR_ANGLE
 * @param hours_ut UT hours, finite in [0, 24].
 * @param longitude East longitude in degrees, finite in [-180, 180].
 * @param equation_of_time Equation of time in minutes, finite in [-30, 30].
 * @returns Hour angle in degrees. */
export const hour_angle = (hours_ut: number, longitude: number, equation_of_time: number): number =>
  call(() => engine().f64.hourAngle(hours_ut, longitude, equation_of_time));
/** Calculate analytic solar coordinates.
 * @customfunction ANALYTIC_SUN_POSITION
 * @param latitude Latitude in degrees, finite in [-90, 90].
 * @param declination Declination in degrees, finite in [-24, 24].
 * @param hour_angle Hour angle in degrees, finite in [-180, 180].
 * @returns One row: zenith, azimuth in degrees. */
export const analytic_sun_position = (
  ...args: Parameters<Functions["analyticSunPosition"]>
): number[][] => call(() => [[...engine().f64.analyticSunPosition(...args)]]);
/** Calculate geometric sunset hour angle.
 * @customfunction SUNSET_HOUR_ANGLE
 * @param latitude Latitude in degrees, finite in [-90, 90].
 * @param declination Declination in degrees, finite in [-24, 24].
 * @returns Sunset hour angle in degrees. */
export const sunset_hour_angle = (latitude: number, declination: number): number =>
  call(() => engine().f64.sunsetHourAngle(latitude, declination));
/** Integrate daily extraterrestrial horizontal irradiation.
 * @customfunction DAILY_EXTRATERRESTRIAL_HORIZONTAL
 * @param latitude Latitude in degrees, finite in [-90, 90].
 * @param declination Declination in degrees, finite in [-24, 24].
 * @param dni_extra Extraterrestrial normal irradiance in W/m², finite >= 0.
 * @returns Daily irradiation in Wh/m². */
export const daily_extraterrestrial_horizontal = (
  ...args: Parameters<Functions["dailyExtraterrestrialHorizontal"]>
): number => call(() => engine().f64.dailyExtraterrestrialHorizontal(...args));
/** Convert a calendar date to Julian day.
 * @customfunction JULIAN_DAY
 * @param year Astronomical integer year in [-2000, 6000].
 * @param month Integer month in [1, 12].
 * @param day Day of month including fraction, finite in [1, 32).
 * @returns Julian day in days. */
export const julian_day = (year: number, month: number, day: number): number =>
  call(() => engine().f64.julianDay(year, month, day));
/** Convert a Unix timestamp to Julian day.
 * @customfunction UNIX_TO_JULIAN_DAY
 * @param seconds Seconds since Unix epoch UTC, finite.
 * @returns Julian day in days. */
export const unix_to_julian_day = (seconds: number): number =>
  call(() => engine().f64.unixToJulianDay(seconds));
/** Calculate isotropic sky diffuse irradiance.
 * @customfunction ISOTROPIC_SKY_DIFFUSE
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param dhi Diffuse horizontal irradiance in W/m², finite >= 0.
 * @returns Irradiance in W/m². */
export const isotropic_sky_diffuse = (surface_tilt: number, dhi: number): number =>
  call(() => engine().f64.isotropicSkyDiffuse(surface_tilt, dhi));
/** Calculate ground reflected irradiance.
 * @customfunction GROUND_DIFFUSE
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param ghi Global horizontal irradiance in W/m², finite >= 0.
 * @param albedo Dimensionless ground reflectance, finite in [0, 1].
 * @returns Irradiance in W/m². */
export const ground_diffuse = (surface_tilt: number, ghi: number, albedo: number): number =>
  call(() => engine().f64.groundDiffuse(surface_tilt, ghi, albedo));
/** Project direct beam irradiance.
 * @customfunction BEAM_COMPONENT
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param surface_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param dni Direct normal irradiance in W/m², finite >= 0.
 * @returns Irradiance in W/m². */
export const beam_component = (...args: Parameters<Functions["beamComponent"]>): number =>
  call(() => engine().f64.beamComponent(...args));
/** Calculate Hay-Davies sky diffuse irradiance.
 * @customfunction HAY_DAVIES_SKY_DIFFUSE
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param surface_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param dni Direct normal irradiance in W/m², finite >= 0.
 * @param dhi Diffuse horizontal irradiance in W/m², finite >= 0.
 * @param dni_extra Extraterrestrial normal irradiance in W/m², finite > 0.
 * @returns Irradiance in W/m². */
export const hay_davies_sky_diffuse = (
  ...args: Parameters<Functions["hayDaviesSkyDiffuse"]>
): number => call(() => engine().f64.hayDaviesSkyDiffuse(...args));
/** Calculate Reindl sky diffuse irradiance.
 * @customfunction REINDL_SKY_DIFFUSE
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param surface_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param dni Direct normal irradiance in W/m², finite >= 0.
 * @param ghi Global horizontal irradiance in W/m², finite >= 0.
 * @param dhi Diffuse horizontal irradiance in W/m², finite >= 0.
 * @param dni_extra Extraterrestrial normal irradiance in W/m², finite > 0.
 * @returns Irradiance in W/m². */
export const reindl_sky_diffuse = (...args: Parameters<Functions["reindlSkyDiffuse"]>): number =>
  call(() => engine().f64.reindlSkyDiffuse(...args));
/** Calculate Perez sky diffuse irradiance.
 * @customfunction PEREZ_SKY_DIFFUSE
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param surface_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param dni Direct normal irradiance in W/m², finite >= 0.
 * @param dhi Diffuse horizontal irradiance in W/m², finite >= 0.
 * @param dni_extra Extraterrestrial normal irradiance in W/m², finite > 0.
 * @param airmass_absolute Absolute air mass, dimensionless, finite >= 0.
 * @returns Irradiance in W/m². */
export const perez_sky_diffuse = (...args: Parameters<Functions["perezSkyDiffuse"]>): number =>
  call(() => engine().f64.perezSkyDiffuse(...args));
/** Calculate the three parts of Perez sky diffuse irradiance.
 * @customfunction PEREZ_COMPONENTS
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param surface_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param dni Direct normal irradiance in W/m², finite >= 0.
 * @param dhi Diffuse horizontal irradiance in W/m², finite >= 0.
 * @param dni_extra Extraterrestrial normal irradiance in W/m², finite > 0.
 * @param airmass_absolute Absolute air mass, dimensionless, finite >= 0.
 * @returns One row: isotropic, circumsolar, horizon in W/m². */
export const perez_components = (...args: Parameters<Functions["perezComponents"]>): number[][] =>
  call(() => {
    const { isotropic, circumsolar, horizon } = engine().f64.perezComponents(...args);
    return [[isotropic, circumsolar, horizon]];
  });
/** Calculate Klucher sky diffuse irradiance.
 * @customfunction KLUCHER_SKY_DIFFUSE
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param surface_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param solar_azimuth Azimuth east of north in degrees, finite in [-360, 360].
 * @param ghi Global horizontal irradiance in W/m², finite >= 0.
 * @param dhi Diffuse horizontal irradiance in W/m², finite >= 0.
 * @returns Irradiance in W/m². */
export const klucher_sky_diffuse = (...args: Parameters<Functions["klucherSkyDiffuse"]>): number =>
  call(() => engine().f64.klucherSkyDiffuse(...args));
/** Calculate King sky diffuse irradiance.
 * @customfunction KING_SKY_DIFFUSE
 * @param surface_tilt Tilt in degrees, finite in [0, 180].
 * @param solar_zenith Zenith in degrees, finite in [0, 180].
 * @param ghi Global horizontal irradiance in W/m², finite >= 0.
 * @param dhi Diffuse horizontal irradiance in W/m², finite >= 0.
 * @returns Irradiance in W/m². */
export const king_sky_diffuse = (
  surface_tilt: number,
  solar_zenith: number,
  ghi: number,
  dhi: number,
): number => call(() => engine().f64.kingSkyDiffuse(surface_tilt, solar_zenith, ghi, dhi));

/**
 * Estimate TT minus UT from a decimal year. Future values are predictions.
 * @customfunction DELTA_T
 * @param year Decimal year, finite in [-2000, 6000].
 * @returns TT minus UT in seconds.
 */
export function delta_t(year: number): number {
  return call(() => engine().f64.deltaT(year));
}
/** Calculate the five single-diode circuit values of a module (De Soto model).
 * @customfunction DESOTO_PARAMETERS
 * @param s Effective irradiance in W/m², finite >= 0.
 * @param t_cell Cell temperature in °C, finite and above -273.15.
 * @param alpha_sc Short-circuit current temperature coefficient in A/K, finite.
 * @param a_ref Modified ideality factor in V at 25 °C, finite > 0.
 * @param il_ref Photocurrent in A at 1000 W/m² and 25 °C, finite >= 0.
 * @param i0_ref Saturation current in A at 1000 W/m² and 25 °C, finite > 0.
 * @param rsh_ref Shunt resistance in ohm at 1000 W/m², > 0 (infinite allowed).
 * @param rs Series resistance in ohm, finite >= 0.
 * @param eg_ref Band gap in eV, finite > 0.
 * @param deg_dt Band gap temperature coefficient in 1/K, finite.
 * @returns One row: il (A), i0 (A), a (V), rs (ohm), rsh (ohm). */
export const desoto_parameters = (...args: Parameters<Functions["desotoParameters"]>): number[][] =>
  call(() => {
    const { il, i0, a, rs, rsh } = engine().f64.desotoParameters(...args);
    return [[il, i0, a, rs, rsh]];
  });
/** Calculate the current of a module at a terminal voltage.
 * @customfunction CURRENT_AT_VOLTAGE
 * @param v Voltage in V, finite >= 0.
 * @param il Photocurrent in A, finite >= 0.
 * @param i0 Saturation current in A, finite > 0.
 * @param a Modified ideality factor in V, finite > 0.
 * @param rs Series resistance in ohm, finite >= 0.
 * @param rsh Shunt resistance in ohm, > 0 (infinite allowed).
 * @returns Current in A. */
export const current_at_voltage = (...args: Parameters<Functions["currentAtVoltage"]>): number =>
  call(() => engine().f64.currentAtVoltage(...args));
/** Calculate the voltage of a module at a given current.
 * @customfunction VOLTAGE_AT_CURRENT
 * @param i Current in A, in [0, il].
 * @param il Photocurrent in A, finite >= 0.
 * @param i0 Saturation current in A, finite > 0.
 * @param a Modified ideality factor in V, finite > 0.
 * @param rs Series resistance in ohm, finite >= 0.
 * @param rsh Shunt resistance in ohm, > 0 (infinite allowed).
 * @returns Voltage in V. */
export const voltage_at_current = (...args: Parameters<Functions["voltageAtCurrent"]>): number =>
  call(() => engine().f64.voltageAtCurrent(...args));
/** Calculate the open-circuit voltage of a module.
 * @customfunction OPEN_CIRCUIT_VOLTAGE
 * @param il Photocurrent in A, finite >= 0.
 * @param i0 Saturation current in A, finite > 0.
 * @param a Modified ideality factor in V, finite > 0.
 * @param rs Series resistance in ohm, finite >= 0.
 * @param rsh Shunt resistance in ohm, > 0 (infinite allowed).
 * @returns Voltage in V. */
export const open_circuit_voltage = (
  ...args: Parameters<Functions["openCircuitVoltage"]>
): number => call(() => engine().f64.openCircuitVoltage(...args));
/** Calculate the short-circuit current of a module.
 * @customfunction SHORT_CIRCUIT_CURRENT
 * @param il Photocurrent in A, finite >= 0.
 * @param i0 Saturation current in A, finite > 0.
 * @param a Modified ideality factor in V, finite > 0.
 * @param rs Series resistance in ohm, finite >= 0.
 * @param rsh Shunt resistance in ohm, > 0 (infinite allowed).
 * @returns Current in A. */
export const short_circuit_current = (
  ...args: Parameters<Functions["shortCircuitCurrent"]>
): number => call(() => engine().f64.shortCircuitCurrent(...args));
/** Calculate the maximum power point of a module.
 * @customfunction MAX_POWER_POINT
 * @param il Photocurrent in A, finite >= 0.
 * @param i0 Saturation current in A, finite > 0.
 * @param a Modified ideality factor in V, finite > 0.
 * @param rs Series resistance in ohm, finite >= 0.
 * @param rsh Shunt resistance in ohm, > 0 (infinite allowed).
 * @returns One row: v_mp (V), i_mp (A), p_mp (W), i_sc (A), v_oc (V), fill_factor. */
export const max_power_point = (...args: Parameters<Functions["maxPowerPoint"]>): number[][] =>
  call(() => {
    const { v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor } = engine().f64.maxPowerPoint(...args);
    return [[v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor]];
  });
/** Calculate the relative air mass of the DISC report (Kasten 1966).
 * @customfunction AIRMASS_KASTEN1966
 * @param zenith Apparent zenith angle in degrees, finite and in [0, 90).
 * @returns Relative air mass, dimensionless, at least 1. */
export const airmass_kasten1966 = (...args: Parameters<Functions["airmassKasten1966"]>): number =>
  call(() => engine().f64.airmassKasten1966(...args));
/** Calculate the DISC direct beam transmittance Kn.
 * @customfunction DISC_KN
 * @param kt Clearness index, finite and in [0, 1].
 * @param airmass Absolute air mass, finite > 0 (above 12 is set to 12).
 * @returns Kn, dimensionless, at least 0. */
export const disc_kn = (...args: Parameters<Functions["discKn"]>): number =>
  call(() => engine().f64.discKn(...args));
/** Calculate direct normal irradiance from global horizontal irradiance with the DISC model.
 * @customfunction DISC
 * @param ghi Global horizontal irradiance in W/m², finite >= 0.
 * @param zenith Apparent zenith angle in degrees, finite and in [0, 90).
 * @param i0_normal Extraterrestrial normal irradiance in W/m², finite > 0.
 * @param airmass_absolute Absolute air mass, finite > 0 (above 12 is set to 12).
 * @returns Direct normal irradiance in W/m², at least 0. */
export const disc = (...args: Parameters<Functions["disc"]>): number =>
  call(() => engine().f64.disc(...args));
