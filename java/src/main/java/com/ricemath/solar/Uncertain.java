package com.ricemath.solar;

import java.lang.System.Logger.Level;
import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.util.ArrayList;
import java.util.List;
import static java.lang.foreign.ValueLayout.*;

/** Lower-level calls that carry a standard deviation through the C _propagate functions.
 * The output variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]; the C library computes it. */
public final class Uncertain {
    private Uncertain() {}
    private static final System.Logger LOG = System.getLogger("com.ricemath.solar");
    // One shared runner keeps every Propagate method a one-line call.
    private static UncertainResult run(String name, double[] v, double[] u, double[] corr, String... inputs) {
        int n = inputs.length;
        if (v == null || u == null || v.length != n || u.length != n)
            throw new IllegalArgumentException("values and stdDevs need " + n + " items");
        if (corr != null && corr.length != n * n) throw new IllegalArgumentException("corr needs " + n * n + " items");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment value = arena.allocateFrom(JAVA_DOUBLE, v);
            MemorySegment std = arena.allocateFrom(JAVA_DOUBLE, u);
            MemorySegment matrix = corr == null ? MemorySegment.NULL : arena.allocateFrom(JAVA_DOUBLE, corr);
            MemorySegment outValue = arena.allocate(JAVA_DOUBLE);
            MemorySegment outStd = arena.allocate(JAVA_DOUBLE);
            MemorySegment outNote = arena.allocate(JAVA_INT);
            MemorySegment grad = arena.allocate(JAVA_DOUBLE, n);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_" + name + "_propagate", value, std, matrix, outValue, outStd,
                outNote, grad, detail), detail);
            int note = outNote.get(JAVA_INT, 0);
            List<String> warnings = new ArrayList<>();
            String reason = null;
            if ((note & 255) == 1) {
                int at = (note >>> 8) - 1;
                String text = "near_limit: input " + (at >= 0 && at < n ? inputs[at] : "unknown")
                    + " is within 2 standard deviations of its limit";
                warnings.add(text);
                LOG.log(Level.WARNING, name + ": " + text);
            } else if ((note & 255) == 2) {
                reason = Native.text("rm_solar_note_text", note);
            }
            return new UncertainResult(outValue.get(JAVA_DOUBLE, 0), outStd.get(JAVA_DOUBLE, 0),
                grad.toArray(JAVA_DOUBLE), warnings, reason);
        }
    }
    /** Propagates uncertainty through unixToJulianDay with rm_solar_unix_to_julian_day_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult unixToJulianDayPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("unix_to_julian_day", values, stdDevs, corr, "seconds");
    }
    /** Propagates uncertainty through cosAngleOfIncidence with rm_solar_cos_angle_of_incidence_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult cosAngleOfIncidencePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("cos_angle_of_incidence", values, stdDevs, corr, "surfaceTilt", "surfaceAzimuth", "solarZenith", "solarAzimuth");
    }
    /** Propagates uncertainty through relativeAirMass with rm_solar_relative_air_mass_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult relativeAirMassPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("relative_air_mass", values, stdDevs, corr, "zenith");
    }
    /** Propagates uncertainty through airmassKasten1966 with rm_solar_airmass_kasten1966_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult airmassKasten1966Propagate(double[] values, double[] stdDevs, double[] corr) {
        return run("airmass_kasten1966", values, stdDevs, corr, "zenith");
    }
    /** Propagates uncertainty through absoluteAirMass with rm_solar_absolute_air_mass_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult absoluteAirMassPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("absolute_air_mass", values, stdDevs, corr, "relativeAirMass", "pressure");
    }
    /** Propagates uncertainty through extraterrestrialIrradiance with rm_solar_extraterrestrial_irradiance_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult extraterrestrialIrradiancePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("extraterrestrial_irradiance", values, stdDevs, corr, "dayOfYear", "solarConstant");
    }
    /** Propagates uncertainty through haurwitzGhi with rm_solar_haurwitz_ghi_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult haurwitzGhiPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("haurwitz_ghi", values, stdDevs, corr, "zenith");
    }
    /** Propagates uncertainty through clearnessIndex with rm_solar_clearness_index_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult clearnessIndexPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("clearness_index", values, stdDevs, corr, "ghi", "zenith", "dniExtra");
    }
    /** Propagates uncertainty through erbsDiffuseFraction with rm_solar_erbs_diffuse_fraction_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult erbsDiffuseFractionPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("erbs_diffuse_fraction", values, stdDevs, corr, "clearnessIndex");
    }
    /** Propagates uncertainty through isotropicSkyDiffuse with rm_solar_isotropic_sky_diffuse_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult isotropicSkyDiffusePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("isotropic_sky_diffuse", values, stdDevs, corr, "surfaceTilt", "dhi");
    }
    /** Propagates uncertainty through groundDiffuse with rm_solar_ground_diffuse_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult groundDiffusePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("ground_diffuse", values, stdDevs, corr, "surfaceTilt", "ghi", "albedo");
    }
    /** Propagates uncertainty through beamComponent with rm_solar_beam_component_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult beamComponentPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("beam_component", values, stdDevs, corr, "surfaceTilt", "surfaceAzimuth", "solarZenith", "solarAzimuth", "dni");
    }
    /** Propagates uncertainty through hayDaviesSkyDiffuse with rm_solar_hay_davies_sky_diffuse_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult hayDaviesSkyDiffusePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("hay_davies_sky_diffuse", values, stdDevs, corr, "surfaceTilt", "surfaceAzimuth", "solarZenith", "solarAzimuth", "dni", "dhi", "dniExtra");
    }
    /** Propagates uncertainty through ashraeIam with rm_solar_ashrae_iam_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult ashraeIamPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("ashrae_iam", values, stdDevs, corr, "aoi", "b0");
    }
    /** Propagates uncertainty through martinRuizIam with rm_solar_martin_ruiz_iam_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult martinRuizIamPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("martin_ruiz_iam", values, stdDevs, corr, "aoi", "aR");
    }
    /** Propagates uncertainty through physicalIam with rm_solar_physical_iam_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult physicalIamPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("physical_iam", values, stdDevs, corr, "aoi", "n", "extinction", "thickness");
    }
    /** Propagates uncertainty through sandiaModuleTemperature with rm_solar_sandia_module_temperature_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult sandiaModuleTemperaturePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("sandia_module_temperature", values, stdDevs, corr, "poaGlobal", "tempAir", "windSpeed", "a", "b");
    }
    /** Propagates uncertainty through sandiaCellTemperature with rm_solar_sandia_cell_temperature_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult sandiaCellTemperaturePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("sandia_cell_temperature", values, stdDevs, corr, "poaGlobal", "tempAir", "windSpeed", "a", "b", "deltaT");
    }
    /** Propagates uncertainty through faimanTemperature with rm_solar_faiman_temperature_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult faimanTemperaturePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("faiman_temperature", values, stdDevs, corr, "poaGlobal", "tempAir", "windSpeed", "u0", "u1");
    }
    /** Propagates uncertainty through pvsystTemperature with rm_solar_pvsyst_temperature_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult pvsystTemperaturePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("pvsyst_temperature", values, stdDevs, corr, "poaGlobal", "tempAir", "windSpeed", "uC", "uV", "moduleEfficiency", "alphaAbsorption");
    }
    /** Propagates uncertainty through rossTemperature with rm_solar_ross_temperature_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult rossTemperaturePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("ross_temperature", values, stdDevs, corr, "poaGlobal", "tempAir", "noct");
    }
    /** Propagates uncertainty through noctSimpleTemperature with rm_solar_noct_simple_temperature_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult noctSimpleTemperaturePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("noct_simple_temperature", values, stdDevs, corr, "poaGlobal", "tempAir", "noct", "moduleEfficiency", "transmittanceAbsorptance");
    }
    /** Propagates uncertainty through genericLinearTemperature with rm_solar_generic_linear_temperature_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult genericLinearTemperaturePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("generic_linear_temperature", values, stdDevs, corr, "poaGlobal", "tempAir", "windSpeed", "uConst", "duWind", "moduleEfficiency", "absorptance");
    }
    /** Propagates uncertainty through bolandDiffuseFraction with rm_solar_boland_diffuse_fraction_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult bolandDiffuseFractionPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("boland_diffuse_fraction", values, stdDevs, corr, "clearnessIndex", "a", "b");
    }
    /** Propagates uncertainty through orgillHollandsDiffuseFraction with rm_solar_orgill_hollands_diffuse_fraction_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult orgillHollandsDiffuseFractionPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("orgill_hollands_diffuse_fraction", values, stdDevs, corr, "clearnessIndex");
    }
    /** Propagates uncertainty through closureDni with rm_solar_closure_dni_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult closureDniPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("closure_dni", values, stdDevs, corr, "ghi", "dhi", "zenith");
    }
    /** Propagates uncertainty through closureGhi with rm_solar_closure_ghi_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult closureGhiPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("closure_ghi", values, stdDevs, corr, "dni", "dhi", "zenith");
    }
    /** Propagates uncertainty through closureDhi with rm_solar_closure_dhi_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult closureDhiPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("closure_dhi", values, stdDevs, corr, "ghi", "dni", "zenith");
    }
    /** Propagates uncertainty through clearskyIndex with rm_solar_clearsky_index_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult clearskyIndexPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("clearsky_index", values, stdDevs, corr, "ghi", "clearskyGhi", "maxIndex");
    }
    /** Propagates uncertainty through trackerIdealRotation with rm_solar_tracker_ideal_rotation_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult trackerIdealRotationPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("tracker_ideal_rotation", values, stdDevs, corr, "solarZenith", "solarAzimuth", "axisTilt", "axisAzimuth");
    }
    /** Propagates uncertainty through profileAngle with rm_solar_profile_angle_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult profileAnglePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("profile_angle", values, stdDevs, corr, "solarZenith", "solarAzimuth", "surfaceAzimuth");
    }
    /** Propagates uncertainty through maskingAngle with rm_solar_masking_angle_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult maskingAnglePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("masking_angle", values, stdDevs, corr, "surfaceTilt", "gcr", "slantHeight");
    }
    /** Propagates uncertainty through rowShadedFraction with rm_solar_row_shaded_fraction_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult rowShadedFractionPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("row_shaded_fraction", values, stdDevs, corr, "profileAngle", "surfaceTilt", "gcr");
    }
    /** Propagates uncertainty through maskedSkyViewFactor with rm_solar_masked_sky_view_factor_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult maskedSkyViewFactorPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("masked_sky_view_factor", values, stdDevs, corr, "surfaceTilt", "maskingAngle");
    }
    /** Propagates uncertainty through schlickIam with rm_solar_schlick_iam_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult schlickIamPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("schlick_iam", values, stdDevs, corr, "aoi");
    }
    /** Propagates uncertainty through hourAngle with rm_solar_hour_angle_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult hourAnglePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("hour_angle", values, stdDevs, corr, "hoursUt", "longitude", "equationOfTime");
    }
    /** Propagates uncertainty through sunsetHourAngle with rm_solar_sunset_hour_angle_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult sunsetHourAnglePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("sunset_hour_angle", values, stdDevs, corr, "latitude", "declination");
    }
    /** Propagates uncertainty through dailyExtraterrestrialHorizontal with rm_solar_daily_extraterrestrial_horizontal_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult dailyExtraterrestrialHorizontalPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("daily_extraterrestrial_horizontal", values, stdDevs, corr, "latitude", "declination", "dniExtra");
    }
    /** Propagates uncertainty through reindlSkyDiffuse with rm_solar_reindl_sky_diffuse_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult reindlSkyDiffusePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("reindl_sky_diffuse", values, stdDevs, corr, "surfaceTilt", "surfaceAzimuth", "solarZenith", "solarAzimuth", "dni", "ghi", "dhi", "dniExtra");
    }
    /** Propagates uncertainty through klucherSkyDiffuse with rm_solar_klucher_sky_diffuse_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult klucherSkyDiffusePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("klucher_sky_diffuse", values, stdDevs, corr, "surfaceTilt", "surfaceAzimuth", "solarZenith", "solarAzimuth", "ghi", "dhi");
    }
    /** Propagates uncertainty through kingSkyDiffuse with rm_solar_king_sky_diffuse_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult kingSkyDiffusePropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("king_sky_diffuse", values, stdDevs, corr, "surfaceTilt", "solarZenith", "ghi", "dhi");
    }
    /** Propagates uncertainty through deltaT with rm_solar_delta_t_propagate.
     * @param values nominal inputs in plain order
     * @param stdDevs standard deviations, 0 for an exact input
     * @param corr row-major correlation matrix, or null for the identity
     * @return the measured result */
    public static UncertainResult deltaTPropagate(double[] values, double[] stdDevs, double[] corr) {
        return run("delta_t", values, stdDevs, corr, "year");
    }
}
