/** @typedef {Readonly<Record<string, number>>} RecordResult */
/** @typedef {number | readonly number[] | RecordResult} Result */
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
    const functions = /** @type {Functions} */ ({call});
    for (const [member, name, names] of members) {
      const parameters = names.split(" ");
      functions[member] = (...args) => {
        if (args.length !== parameters.length) return badCall("wrong argument count");
        if (name === "table_iam" && (!Array.isArray(args[1]) || !Array.isArray(args[2]) || args[1].length !== args[2].length))
          return badCall("table arrays must have equal lengths");
        const flat = args.flatMap((value, i) => {
          const key = parameters[i];
          if (key === "site" || key === "geocentric") {
            if (!value || typeof value !== "object" || Array.isArray(value)) return badCall(`expected ${key} object`);
            return fields[key].map((field) => /** @type {RecordResult} */ (value)[field]);
          }
          if (Array.isArray(value)) return value;
          if (typeof value === "boolean") return [Number(value)];
          if (typeof value !== "number") return badCall(`expected numeric ${key}`);
          return [value];
        });
        return call(name, flat);
      };
    }
    return Object.freeze(functions);
  };
  return Object.freeze({version: text(e.rm_solar_wasm_version()), exports: e, functionNames,
    f64: precision(false), f32: precision(true)});
}
