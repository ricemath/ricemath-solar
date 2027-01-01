import {installNumberForms} from "./number-forms.js";
/** @typedef {Readonly<Record<string, number>>} RecordResult */
/** @typedef {import("./solar.js").MeasuredOutput} MeasuredOutput */
/** @typedef {import("./solar.js").BulkStats & {readonly handle: number}} OwnedStats */
/** @typedef {import("./solar.js").BulkStatsOptions} StatsOptions */
/** @typedef {number | readonly number[] | RecordResult | MeasuredOutput | readonly MeasuredOutput[] | Readonly<Record<string, MeasuredOutput>> | Readonly<Record<string, number | null>>} Result */
/** @typedef {number | boolean | readonly number[] | RecordResult} Argument */
/** @typedef {((...args: Argument[]) => Result)} Member */
/** @typedef {Record<string, Member> & {call: (name: string, args: ArrayLike<number>) => Result}} Functions */
/** @typedef {WebAssembly.Exports & {memory: WebAssembly.Memory} & Record<string, (...args: number[]) => number>} ABI */

export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100,
});

export class SolarError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input = "", reason = "") {
    super(`${code}${input ? ` (${input})` : ""}${reason ? `: ${reason}` : ""}`);
    this.name = "SolarError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

const fields = {
  site: "latitude longitude elevation pressure temperature atmospheric_refraction".split(" "),
  geocentric: "heliocentric_longitude heliocentric_latitude radius_vector nutation_longitude nutation_obliquity true_obliquity apparent_longitude apparent_sidereal_time right_ascension declination equation_of_time".split(" "),
  topocentric: "hour_angle right_ascension declination elevation_uncorrected elevation zenith azimuth".split(" "),
  components: ["ghi", "dni", "dhi"],
  sunTimes: ["transit", "sunrise", "sunset"],
  perezComponents: ["isotropic", "circumsolar", "horizon"],
  desotoParameters: ["il", "i0", "a", "rs", "rsh"],
  maxPowerPoint: ["v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor"],
  panel: ["tilt", "azimuth", "area_m2", "efficiency"],
  clearSky: ["linke_turbidity", "albedo", "solar_constant", "delta_t"],
  panelEnergyDay: ["beam", "sky_diffuse", "ground_reflected", "plane_energy", "horizontal_energy",
    "peak_irradiance", "peak_hour", "sun_hours", "output_kwh"],
};

// Member, module function name, positional argument names, optional result record.
/** @type {[string, string, string, (keyof typeof fields)?][]} */
const members = [
  ["deltaT", "delta_t", "year"],
  ["julianDay", "julian_day", "year month day"],
  ["unixToJulianDay", "unix_to_julian_day", "seconds"],
  ["spaGeocentric", "spa_geocentric", "jd delta_t", "geocentric"],
  ["spaTopocentric", "spa_topocentric", "geocentric site", "topocentric"],
  ["solarPosition", "solar_position", "jd delta_t site", "topocentric"],
  ["cosAngleOfIncidence", "cos_angle_of_incidence", "surface_tilt surface_azimuth solar_zenith solar_azimuth"],
  ["relativeAirMass", "relative_air_mass", "zenith"],
  ["absoluteAirMass", "absolute_air_mass", "relative_air_mass pressure"],
  ["extraterrestrialIrradiance", "extraterrestrial_irradiance", "day_of_year solar_constant"],
  ["haurwitzGhi", "haurwitz_ghi", "zenith"],
  ["ineichenPerez", "ineichen_perez", "zenith air_mass linke_turbidity altitude dni_extra", "components"],
  ["clearnessIndex", "clearness_index", "ghi zenith dni_extra"],
  ["erbsDiffuseFraction", "erbs_diffuse_fraction", "clearness_index"],
  ["erbs", "erbs", "ghi zenith dni_extra", "components"],
  ["isotropicSkyDiffuse", "isotropic_sky_diffuse", "surface_tilt dhi"],
  ["groundDiffuse", "ground_diffuse", "surface_tilt ghi albedo"],
  ["beamComponent", "beam_component", "surface_tilt surface_azimuth solar_zenith solar_azimuth dni"],
  ["hayDaviesSkyDiffuse", "hay_davies_sky_diffuse", "surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra"],
  ["ashraeIam", "ashrae_iam", "aoi b0"],
  ["martinRuizIam", "martin_ruiz_iam", "aoi a_r"],
  ["physicalIam", "physical_iam", "aoi n extinction thickness"],
  ["sandiaModuleTemperature", "sandia_module_temperature", "poa_global temp_air wind_speed a b"],
  ["sandiaCellTemperature", "sandia_cell_temperature", "poa_global temp_air wind_speed a b delta_t"],
  ["faimanTemperature", "faiman_temperature", "poa_global temp_air wind_speed u0 u1"],
  ["pvsystTemperature", "pvsyst_temperature", "poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption"],
  ["rossTemperature", "ross_temperature", "poa_global temp_air noct"],
  ["noctSimpleTemperature", "noct_simple_temperature", "poa_global temp_air noct module_efficiency transmittance_absorptance"],
  ["genericLinearTemperature", "generic_linear_temperature", "poa_global temp_air wind_speed u_const du_wind module_efficiency absorptance"],
  ["bolandDiffuseFraction", "boland_diffuse_fraction", "clearness_index a b"],
  ["boland", "boland", "ghi zenith dni_extra a b", "components"],
  ["orgillHollandsDiffuseFraction", "orgill_hollands_diffuse_fraction", "clearness_index"],
  ["orgillHollands", "orgill_hollands", "ghi zenith dni_extra", "components"],
  ["closureDni", "closure_dni", "ghi dhi zenith"],
  ["closureGhi", "closure_ghi", "dni dhi zenith"],
  ["closureDhi", "closure_dhi", "ghi dni zenith"],
  ["clearskyIndex", "clearsky_index", "ghi clearsky_ghi max_index"],
  ["trackerIdealRotation", "tracker_ideal_rotation", "solar_zenith solar_azimuth axis_tilt axis_azimuth"],
  ["trackerRotation", "tracker_rotation", "solar_zenith solar_azimuth axis_tilt axis_azimuth max_angle gcr backtrack"],
  ["trackerSurface", "tracker_surface", "rotation axis_tilt axis_azimuth"],
  ["profileAngle", "profile_angle", "solar_zenith solar_azimuth surface_azimuth"],
  ["maskingAngle", "masking_angle", "surface_tilt gcr slant_height"],
  ["rowShadedFraction", "row_shaded_fraction", "profile_angle surface_tilt gcr"],
  ["maskedSkyViewFactor", "masked_sky_view_factor", "surface_tilt masking_angle"],
  ["schlickIam", "schlick_iam", "aoi"],
  ["sapmIam", "sapm_iam", "aoi b"],
  ["tableIam", "table_iam", "aoi angles values"],
  ["sunRiseTransitSet", "sun_rise_transit_set", "jd_0h_ut delta_t site", "sunTimes"],
  ["hourAngle", "hour_angle", "hours_ut longitude equation_of_time"],
  ["analyticSunPosition", "analytic_sun_position", "latitude declination hour_angle"],
  ["sunsetHourAngle", "sunset_hour_angle", "latitude declination"],
  ["dailyExtraterrestrialHorizontal", "daily_extraterrestrial_horizontal", "latitude declination dni_extra"],
  ["reindlSkyDiffuse", "reindl_sky_diffuse", "surface_tilt surface_azimuth solar_zenith solar_azimuth dni ghi dhi dni_extra"],
  ["klucherSkyDiffuse", "klucher_sky_diffuse", "surface_tilt surface_azimuth solar_zenith solar_azimuth ghi dhi"],
  ["kingSkyDiffuse", "king_sky_diffuse", "surface_tilt solar_zenith ghi dhi"],
  ["perezSkyDiffuse", "perez_sky_diffuse", "surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra airmass_absolute"],
  ["perezComponents", "perez_components", "surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra airmass_absolute", "perezComponents"],
  ["desotoParameters", "desoto_parameters", "s t_cell alpha_sc a_ref il_ref i0_ref rsh_ref rs eg_ref deg_dt", "desotoParameters"],
  ["currentAtVoltage", "current_at_voltage", "v il i0 a rs rsh"],
  ["voltageAtCurrent", "voltage_at_current", "i il i0 a rs rsh"],
  ["openCircuitVoltage", "open_circuit_voltage", "il i0 a rs rsh"],
  ["shortCircuitCurrent", "short_circuit_current", "il i0 a rs rsh"],
  ["maxPowerPoint", "max_power_point", "il i0 a rs rsh", "maxPowerPoint"],
  ["airmassKasten1966", "airmass_kasten1966", "zenith"],
  ["discKn", "disc_kn", "kt airmass"],
  ["disc", "disc", "ghi zenith i0_normal airmass_absolute"],
];

/** @param {string} reason @returns {never} */
function badCall(reason) { throw new SolarError(STATUS.BAD_CALL, "bad_call", "", reason); }

/** File name of the module that the npm package ships next to this file. */
const WASM_FILE = "solar.wasm";

/**
 * Read the packaged module: from the file system in Node, with fetch elsewhere.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === "file:") {
    // Variable specifiers keep the Node modules out of browser bundles and out of the type check.
    const fsName = "node:fs/promises", urlName = "node:url";
    const [{readFile}, {fileURLToPath}] = await Promise.all([import(fsName), import(urlName)]);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate bytes or a compiled module without imports or network access.
 * With no argument, load the module packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  /** @type {WebAssembly.Instance} */
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, {})
    : (/** @type {WebAssembly.WebAssemblyInstantiatedSource} */ (
      /** @type {unknown} */ (await WebAssembly.instantiate(/** @type {BufferSource} */ (source), {})))).instance;
  const e = /** @type {ABI} */ (instance.exports);
  const decoder = new TextDecoder();
  // Each view is created after the export that supplies its pointer: memory can grow.
  /** @param {number} ptr @returns {string} */
  const text = (ptr) => {
    const bytes = new Uint8Array(e.memory.buffer);
    let end = ptr;
    while (end < bytes.length && bytes[end] !== 0) end++;
    return decoder.decode(bytes.subarray(ptr, end));
  };
  const functionNames = Object.freeze(Array.from(
    {length: e.rm_solar_wasm_function_count()}, (_, i) => text(e.rm_solar_wasm_function_name(i)),
  ));
  /** @param {boolean} narrow @returns {Functions} */
  const precision = (narrow) => {
    /** @param {string} name @param {ArrayLike<number>} args @returns {Result} */
    const call = (name, args) => {
      const index = functionNames.indexOf(name);
      if (index < 0) return badCall(`unknown function: ${name}`);
      if (!Number.isSafeInteger(args.length) || args.length < 0 || args.length > 16777216)
        return badCall("invalid argument count");
      const ptr = e.rm_solar_wasm_args(args.length);
      if (!ptr && args.length) return badCall("argument allocation failed");
      new Float64Array(e.memory.buffer, ptr, args.length).set(args);
      const status = narrow ? e.rm_solar_wasm_call_f32(index) : e.rm_solar_wasm_call(index);
      if (status !== STATUS.OK) {
        const detail = e.rm_solar_wasm_error_ptr();
        const input = text(detail + 48);
        const reason = text(detail + 80);
        const code = text(e.rm_solar_wasm_status_name(status));
        throw new SolarError(status, code, input, reason);
      }
      const resultPtr = e.rm_solar_wasm_result_ptr();
      const count = e.rm_solar_wasm_result_len();
      const values = Array.from(new Float64Array(e.memory.buffer, resultPtr, count));
      const record = members.find((row) => row[1] === name)?.[3];
      if (record) return Object.freeze(Object.fromEntries(fields[record].map((key, i) => [key, values[i]])));
      return values.length === 1 ? values[0] : Object.freeze(values);
    };
    /** @param {unknown} v @returns {boolean} */
    const isRecord = (v) => typeof v === "object" && v !== null && !Array.isArray(v)
      && "value" in v && ("stdDev" in v);
    /** @param {unknown} v @returns {boolean} */
    const isUncertain = (v) => typeof v === "object" && v !== null && !Array.isArray(v) && !isRecord(v)
      && (/** @type {object} */ (v).constructor?.name === "Uncertain"
        || ["nominal_value", "nominalValue", "nominal", "std_dev", "sigma"].some((k) => k in v));
    /**
     * Measured call: numbers and { value, stdDev } records in the plain order.
     * @param {string} member @param {string} name @param {string[]} parameters
     * @param {unknown[]} args @param {unknown[]} flat
     */
    const measuredCall = (member, name, parameters, args, flat) => {
      /** @type {number[]} */ const values = [];
      /** @type {number[]} */ const devs = [];
      /** @type {string[]} */ const names = [];
      /** @type {number[]} */ const extras = [];
      let measuredSeen = false;
      /** @param {unknown} v @param {string} key */
      const take = (v, key) => {
        if (typeof v === "number") { values.push(v); devs.push(0); names.push(key); return; }
        if (isUncertain(v)) {
          throw new SolarError(STATUS.INVALID_INPUT, "invalid_input", key,
            "a RiceMath Uncertain object is not accepted: its correlation with other inputs would be lost; pass { value, stdDev } records, or use the gradient with your own correlation");
        }
        if (!isRecord(v)) return badCall(`expected numeric ${key}`);
        const r = /** @type {{value: unknown, stdDev: unknown}} */ (v);
        if (typeof r.value !== "number") return badCall(`expected numeric ${key}`);
        if (typeof r.stdDev !== "number")
          throw new SolarError(STATUS.INVALID_INPUT, "invalid_input", "std_dev", `std_dev of ${key} must be a number`);
        measuredSeen = true;
        values.push(r.value); devs.push(r.stdDev); names.push(key);
      };
      args.forEach((value, i) => {
        const key = parameters[i];
        if (key === "site" || key === "geocentric") {
          const obj = /** @type {Record<string, unknown>} */ (value);
          for (const field of fields[key]) take(obj[field], field);
        } else if (typeof value === "boolean") extras.push(Number(value));
        else if (Array.isArray(value)) badCall(`${name} has no measured form`);
        else take(value, key);
      });
      // Without any record the call is a plain call with a bad argument.
      if (!measuredSeen) {
        const at = args.findIndex((v) => typeof v !== "number" && typeof v !== "boolean" && !Array.isArray(v)
          && !(typeof v === "object" && v !== null));
        if (at >= 0) return badCall(`expected numeric ${parameters[at]}`);
        return call(name, /** @type {number[]} */ (flat));
      }
      const index = functionNames.indexOf(name);
      const list = [...values, ...devs, ...extras];
      const ptr = e.rm_solar_wasm_args(list.length);
      if (!ptr && list.length) return badCall("argument allocation failed");
      new Float64Array(e.memory.buffer, ptr, list.length).set(list);
      const status = e.rm_solar_wasm_call_p(index, 0);
      if (status !== STATUS.OK) {
        if (status === STATUS.BAD_CALL) return badCall(`${name} has no measured form`);
        const detail = e.rm_solar_wasm_error_ptr();
        throw new SolarError(status, text(e.rm_solar_wasm_status_name(status)), text(detail + 48), text(detail + 80));
      }
      const n = values.length;
      const flatValues = Array.from(new Float64Array(e.memory.buffer, e.rm_solar_wasm_result_ptr(), e.rm_solar_wasm_result_len()));
      /** @type {MeasuredOutput[]} */
      const outputs = [];
      for (let at = 0; at + 3 + n <= flatValues.length; at += 3 + n) {
        const note = flatValues[at + 2];
        if (note === 2) {
          outputs.push(Object.freeze({value: null, stdDev: null, gradient: null, warnings: Object.freeze([]),
            unavailable: "a jump of the result lies within two standard deviations of an input"}));
          continue;
        }
        /** @type {import("./solar.js").Warning[]} */
        const warnings = [];
        if ((note & 255) === 1) {
          const input = names[(note >> 8) - 1] ?? "";
          warnings.push(Object.freeze({kind: "near_limit", input}));
          console.warn(`near_limit: ${name}${input ? ` (${input})` : ""}`);
        }
        outputs.push(Object.freeze({value: flatValues[at], stdDev: flatValues[at + 1],
          gradient: Object.freeze(flatValues.slice(at + 3, at + 3 + n)), warnings: Object.freeze(warnings)}));
      }
      const record = members.find((row) => row[0] === member)?.[3];
      if (record) return Object.freeze(Object.fromEntries(fields[record].map((key, i) => [key, outputs[i]])));
      return outputs.length === 1 ? outputs[0] : Object.freeze(outputs);
    };
    const functions = /** @type {Functions} */ ({call});
    for (const [member, name, names] of members) {
      const parameters = names.split(" ");
      functions[member] = (...args) => {
        if (args.length !== parameters.length) return badCall("wrong argument count");
        if (name === "table_iam" && (!Array.isArray(args[1]) || !Array.isArray(args[2]) || args[1].length !== args[2].length))
          return badCall("table arrays must have equal lengths");
        // The plain path meets a non-number only for a measured call or a bad call.
        let other = false;
        const flat = args.flatMap((value, i) => {
          const key = parameters[i];
          if (key === "site" || key === "geocentric") {
            if (!value || typeof value !== "object" || Array.isArray(value)) return badCall(`expected ${key} object`);
            return fields[key].map((field) => {
              const part = /** @type {RecordResult} */ (value)[field];
              if (typeof part !== "number") other = true;
              return part;
            });
          }
          if (Array.isArray(value)) return value;
          if (typeof value === "boolean") return [Number(value)];
          if (typeof value !== "number") { other = true; return [value]; }
          return [value];
        });
        if (other) return measuredCall(member, name, parameters, args, flat);
        return call(name, flat);
      };
    }
    /**
     * Clear-sky energy of a panel in one day, in one record. One object with named inputs.
     * An absent peak_hour (no sun all day) is null. There is no measured form.
     * @param {Argument} argument
     */
    functions.panelEnergyDay = (argument) => {
      const input = /** @type {Record<string, unknown>} */ (argument);
      if (!input || typeof input !== "object" || Array.isArray(input)) return badCall("expected an input object");
      /** @param {string} key @returns {Record<string, number>} */
      const part = (key) => {
        const value = input[key];
        if (!value || typeof value !== "object" || Array.isArray(value)) return badCall(`expected ${key} object`);
        return /** @type {Record<string, number>} */ (value);
      };
      const site = part("site"), panel = part("panel"), sky = part("sky");
      /** @type {number[]} */
      const flat = [];
      for (const key of ["year", "month", "day", "utc_offset_hours"]) flat.push(/** @type {number} */ (input[key]));
      for (const field of fields.site) flat.push(site[field]);
      for (const field of fields.panel) flat.push(panel[field]);
      for (const field of fields.clearSky) flat.push(sky[field]);
      flat.push(/** @type {number} */ (input.steps));
      if (flat.some((v) => typeof v !== "number")) return badCall("expected numeric inputs");
      const values = /** @type {readonly number[]} */ (call("panel_energy_day", flat));
      return Object.freeze(Object.fromEntries(fields.panelEnergyDay.map((key, i) =>
        [key, Number.isNaN(values[i]) ? null : values[i]])));
    };
    return functions;
  };
  /**
   * Bulk call: one function on a whole column, one boundary crossing for the calculation.
   * An input of length 1 is used for every row. A bad row has NaN and a status that is not 0.
   * @param {string} name @param {ArrayLike<number>[]} inputs
   * @returns {{values: Float64Array, status: Int32Array}}
   */
  const SUMMARY = 10;
  /** @param {Float64Array} w @param {number} at @returns {import("./solar.js").BulkSummary} */
  const summaryOf = (w, at) => {
    const hasMin = w[at + 4] === 1, hasMax = w[at + 5] === 1;
    return {count: w[at], failed: w[at + 1], mean: w[at + 2], stdDev: w[at + 3], hasMin, hasMax,
      minRow: w[at + 6], min: w[at + 7], maxRow: w[at + 8], max: w[at + 9]};
  };
  // Read the statistics of a handle; the handle stays inside the module so that a merge is exact.
  /** @param {number} handle @returns {OwnedStats} */
  const statsOf = (handle) => {
    const length = e.rm_solar_wasm_stats_wire(handle);
    const w = new Float64Array(new Float64Array(e.memory.buffer, e.rm_solar_wasm_stats_wire_ptr(), length));
    const [, nLimits, bins, nGroups, low, high, below, above] = w;
    let at = 8;
    const summary = summaryOf(w, at); at += SUMMARY;
    const limits = [];
    for (let k = 0; k < nLimits; k++, at += 3) limits.push({limit: w[at], below: w[at + 1], atOrAbove: w[at + 2]});
    const counts = Array.from(w.subarray(at, at + bins)); at += bins;
    const groups = [];
    for (let k = 0; k < nGroups; k++, at += SUMMARY) groups.push(summaryOf(w, at));
    const result = {summary, limits, histogram: {low, high, counts, below, above}, groups};
    Object.defineProperty(result, "handle", {value: handle});
    return /** @type {OwnedStats} */ (result);
  };
  /** @param {OwnedStats} stats */
  const freeStats = (stats) => { e.rm_solar_wasm_stats_free(stats.handle); };
  /** @param {OwnedStats} first @param {OwnedStats} second @returns {OwnedStats} */
  const mergeStats = (first, second) => {
    const handle = e.rm_solar_wasm_stats_merge(first?.handle ?? -1, second?.handle ?? -1);
    if (handle < 0) return badCall("statistics cannot be merged: other parts, limits, bins, edges or groups");
    return statsOf(handle);
  };
  /** @param {StatsOptions} options @param {number} rows @returns {number[] | null} */
  const statsConfig = (options, rows) => {
    const limits = Array.from(options.limits ?? []);
    const ids = Array.from(options.groupIds ?? []);
    const groups = options.groups ?? 0;
    const h = options.histogram;
    const parts = (options.summary ? 1 : 0) | (limits.length ? 2 : 0) | (h ? 4 : 0) | (groups ? 8 : 0);
    if (!parts) return null;
    if (groups && ids.length !== rows) return badCall("groupIds needs one group number for each row");
    return [parts, options.firstRow ?? 0, limits.length, h?.bins ?? 0, h?.low ?? 0, h?.high ?? 0, groups,
      ids.length, ...limits, ...ids];
  };
  /** @param {string} name @param {ArrayLike<number>[]} inputs @param {StatsOptions} [options] */
  const bulk = (name, inputs, options) => {
    const index = functionNames.indexOf(name);
    if (index < 0) return badCall(`unknown function: ${name}`);
    const id = e.rm_solar_wasm_bulk_id(index);
    if (!id) return badCall(`no bulk call for ${name}`);
    const count = e.rm_solar_wasm_bulk_input_count(id);
    if (!Array.isArray(inputs) || inputs.length !== count) return badCall("wrong argument count");
    const rows = Math.max(...inputs.map((column) => column.length));
    if (!inputs.every((column) => column.length === rows || column.length === 1)) return badCall("input lengths differ");
    if (rows === 0) return {values: new Float64Array(0), status: new Int32Array(0)};
    const config = options ? statsConfig(options, rows) : null;
    const ptr = e.rm_solar_wasm_bulk_alloc(id, rows);
    if (!ptr) return badCall("bulk allocation failed");
    const block = new Float64Array(e.memory.buffer, ptr, rows * count);
    inputs.forEach((column, k) => {
      const part = block.subarray(k * rows, (k + 1) * rows);
      if (column.length === 1) part.fill(column[0]); else part.set(column);
    });
    if (config) {
      const cfg = e.rm_solar_wasm_stats_cfg_alloc(config.length);
      new Float64Array(e.memory.buffer, cfg, config.length).set(config);
      const handle = e.rm_solar_wasm_bulk_call_stats(id);
      if (handle < 0) return badCall("bulk statistics call refused");
      return {
        values: new Float64Array(new Float64Array(e.memory.buffer, e.rm_solar_wasm_bulk_result_ptr(), rows)),
        status: new Int32Array(new Int32Array(e.memory.buffer, e.rm_solar_wasm_bulk_status_ptr(), rows)),
        stats: statsOf(handle),
      };
    }
    if (e.rm_solar_wasm_bulk_call(id) !== STATUS.OK) return badCall("bulk call refused");
    return {
      values: new Float64Array(new Float64Array(e.memory.buffer, e.rm_solar_wasm_bulk_result_ptr(), rows)),
      status: new Int32Array(new Int32Array(e.memory.buffer, e.rm_solar_wasm_bulk_status_ptr(), rows)),
    };
  };
  const f64 = precision(false), f32 = precision(true);
  installNumberForms(f64, f64, f32, badCall);
  installNumberForms(f32, f64, f32, badCall);
  return Object.freeze({version: text(e.rm_solar_wasm_version()), exports: e, functionNames,
    f64: Object.freeze(f64), f32: Object.freeze(f32), bulk, mergeStats, freeStats});
}
