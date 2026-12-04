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
