package com.ricemath.solar;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** Solar calculations through the RiceMath C library. Angles are degrees,
 * irradiance is W/m² and temperature is degrees Celsius unless stated otherwise.
 * Every call owns a confined arena and releases it before returning.
 */
public final class Solar {
    private Solar() {}
    /** Value copied from the native rm_solar_site.
     * @param latitude latitude
     * @param longitude longitude
     * @param elevation elevation
     * @param pressure pressure
     * @param temperature temperature
     * @param atmosphericRefraction atmospheric refraction
     */
    public record Site(double latitude, double longitude, double elevation, double pressure, double temperature, double atmosphericRefraction) {}
    /** Value copied from the native rm_solar_geocentric.
     * @param heliocentricLongitude heliocentric longitude
     * @param heliocentricLatitude heliocentric latitude
     * @param radiusVector radius vector
     * @param nutationLongitude nutation longitude
     * @param nutationObliquity nutation obliquity
     * @param trueObliquity true obliquity
     * @param apparentLongitude apparent longitude
     * @param apparentSiderealTime apparent sidereal time
     * @param rightAscension right ascension
     * @param declination declination
     * @param equationOfTime equation of time
     */
    public record Geocentric(double heliocentricLongitude, double heliocentricLatitude, double radiusVector, double nutationLongitude, double nutationObliquity, double trueObliquity, double apparentLongitude, double apparentSiderealTime, double rightAscension, double declination, double equationOfTime) {}
    /** Value copied from the native rm_solar_topocentric.
     * @param hourAngle hour angle
     * @param rightAscension right ascension
     * @param declination declination
     * @param elevationUncorrected elevation uncorrected
     * @param elevation elevation
     * @param zenith zenith
     * @param azimuth azimuth
     */
    public record Topocentric(double hourAngle, double rightAscension, double declination, double elevationUncorrected, double elevation, double zenith, double azimuth) {}
    /** Value copied from the native rm_solar_components.
     * @param ghi ghi
     * @param dni dni
     * @param dhi dhi
     */
    public record Components(double ghi, double dni, double dhi) {}
    /** Value copied from the native rm_solar_components_f32.
     * @param ghi ghi
     * @param dni dni
     * @param dhi dhi
     */
    public record ComponentsF32(float ghi, float dni, float dhi) {}
    /** Value copied from the native rm_solar_desoto.
     * @param il il
     * @param i0 i0
     * @param a a
     * @param rs rs
     * @param rsh rsh
     */
    public record DesotoParameters(double il, double i0, double a, double rs, double rsh) {}
    /** Value copied from the native rm_solar_desoto_f32.
     * @param il il
     * @param i0 i0
     * @param a a
     * @param rs rs
     * @param rsh rsh
     */
    public record DesotoParametersF32(float il, float i0, float a, float rs, float rsh) {}
    /** Value copied from the native rm_solar_max_power.
     * @param vMp v_mp
     * @param iMp i_mp
     * @param pMp p_mp
     * @param iSc i_sc
     * @param vOc v_oc
     * @param fillFactor fill_factor
     */
    public record MaxPowerPoint(double vMp, double iMp, double pMp, double iSc, double vOc, double fillFactor) {}
    /** Value copied from the native rm_solar_max_power_f32.
     * @param vMp v_mp
     * @param iMp i_mp
     * @param pMp p_mp
     * @param iSc i_sc
     * @param vOc v_oc
     * @param fillFactor fill_factor
     */
    public record MaxPowerPointF32(float vMp, float iMp, float pMp, float iSc, float vOc, float fillFactor) {}
    /** Parts of the Perez sky diffuse irradiance in W/m2.
     * @param isotropic isotropic part
     * @param circumsolar circumsolar part
     * @param horizon horizon part
     */
    public record PerezParts(double isotropic, double circumsolar, double horizon) {}
    /** Single precision parts of the Perez sky diffuse irradiance in W/m2.
     * @param isotropic isotropic part
     * @param circumsolar circumsolar part
     * @param horizon horizon part
     */
    public record PerezPartsF32(float isotropic, float circumsolar, float horizon) {}
    /** Value copied from the native rm_solar_surface_orientation.
     * @param surfaceTilt surface tilt
     * @param surfaceAzimuth surface azimuth
     */
    public record SurfaceOrientation(double surfaceTilt, double surfaceAzimuth) {}
    /** Value copied from the native rm_solar_surface_orientation_f32.
     * @param surfaceTilt surface tilt
     * @param surfaceAzimuth surface azimuth
     */
    public record SurfaceOrientationF32(float surfaceTilt, float surfaceAzimuth) {}
    /** Value copied from the native rm_solar_sun_times.
     * @param transit transit
     * @param sunrise sunrise
     * @param sunset sunset
     */
    public record SunTimes(double transit, double sunrise, double sunset) {}
    /** Value copied from the native rm_solar_analytic_position.
     * @param zenith zenith
     * @param azimuth azimuth
     */
    public record AnalyticPosition(double zenith, double azimuth) {}
    /** Value copied from the native rm_solar_analytic_position_f32.
     * @param zenith zenith
     * @param azimuth azimuth
     */
    public record AnalyticPositionF32(float zenith, float azimuth) {}
    /** Calls rm_solar_julian_day.
     * @param year year; see the user page for units and ranges
     * @param month month; see the user page for units and ranges
     * @param day day; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double julianDay(int year, int month, double day) {
        return Native.scalar("rm_solar_julian_day", false, year, month, day).doubleValue();
    }
    /** Calls rm_solar_unix_to_julian_day.
     * @param seconds seconds; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double unixToJulianDay(double seconds) {
        return Native.scalar("rm_solar_unix_to_julian_day", false, seconds).doubleValue();
    }
    /** Calls rm_solar_spa_geocentric.
     * @param jd jd; see the user page for units and ranges
     * @param deltaT delta t; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static Geocentric spaGeocentric(double jd, double deltaT) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(88, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_spa_geocentric", jd, deltaT, out, detail), detail);
            return new Geocentric(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32), out.get(JAVA_DOUBLE, 40), out.get(JAVA_DOUBLE, 48), out.get(JAVA_DOUBLE, 56), out.get(JAVA_DOUBLE, 64), out.get(JAVA_DOUBLE, 72), out.get(JAVA_DOUBLE, 80));
        }
    }
    /** Calls rm_solar_spa_topocentric.
     * @param geocentric geocentric; see the user page for units and ranges
     * @param site site; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static Topocentric spaTopocentric(Geocentric geocentric, Site site) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment geocentricNative = arena.allocate(88, 8);
            geocentricNative.set(JAVA_DOUBLE, 0, geocentric.heliocentricLongitude());
            geocentricNative.set(JAVA_DOUBLE, 8, geocentric.heliocentricLatitude());
            geocentricNative.set(JAVA_DOUBLE, 16, geocentric.radiusVector());
            geocentricNative.set(JAVA_DOUBLE, 24, geocentric.nutationLongitude());
            geocentricNative.set(JAVA_DOUBLE, 32, geocentric.nutationObliquity());
            geocentricNative.set(JAVA_DOUBLE, 40, geocentric.trueObliquity());
            geocentricNative.set(JAVA_DOUBLE, 48, geocentric.apparentLongitude());
            geocentricNative.set(JAVA_DOUBLE, 56, geocentric.apparentSiderealTime());
            geocentricNative.set(JAVA_DOUBLE, 64, geocentric.rightAscension());
            geocentricNative.set(JAVA_DOUBLE, 72, geocentric.declination());
            geocentricNative.set(JAVA_DOUBLE, 80, geocentric.equationOfTime());
            MemorySegment siteNative = arena.allocate(48, 8);
            siteNative.set(JAVA_DOUBLE, 0, site.latitude());
            siteNative.set(JAVA_DOUBLE, 8, site.longitude());
            siteNative.set(JAVA_DOUBLE, 16, site.elevation());
            siteNative.set(JAVA_DOUBLE, 24, site.pressure());
            siteNative.set(JAVA_DOUBLE, 32, site.temperature());
            siteNative.set(JAVA_DOUBLE, 40, site.atmosphericRefraction());
            MemorySegment out = arena.allocate(56, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_spa_topocentric", geocentricNative, siteNative, out, detail), detail);
            return new Topocentric(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32), out.get(JAVA_DOUBLE, 40), out.get(JAVA_DOUBLE, 48));
        }
    }
    /** Calls rm_solar_solar_position.
     * @param jd jd; see the user page for units and ranges
     * @param deltaT delta t; see the user page for units and ranges
     * @param site site; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static Topocentric solarPosition(double jd, double deltaT, Site site) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment siteNative = arena.allocate(48, 8);
            siteNative.set(JAVA_DOUBLE, 0, site.latitude());
            siteNative.set(JAVA_DOUBLE, 8, site.longitude());
            siteNative.set(JAVA_DOUBLE, 16, site.elevation());
            siteNative.set(JAVA_DOUBLE, 24, site.pressure());
            siteNative.set(JAVA_DOUBLE, 32, site.temperature());
            siteNative.set(JAVA_DOUBLE, 40, site.atmosphericRefraction());
            MemorySegment out = arena.allocate(56, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_solar_position", jd, deltaT, siteNative, out, detail), detail);
            return new Topocentric(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32), out.get(JAVA_DOUBLE, 40), out.get(JAVA_DOUBLE, 48));
        }
    }
    /** A flat or tilted panel: tilt and azimuth in degrees, area in m^2, efficiency as a fraction.
     * @param tilt tilt from horizontal in degrees
     * @param azimuth azimuth in degrees
     * @param areaM2 area in m^2
     * @param efficiency efficiency as a fraction
     */
    public record Panel(double tilt, double azimuth, double areaM2, double efficiency) {}
    /** The clear sky of a day: Linke turbidity, albedo (fraction), solar constant (W/m^2), delta t (s).
     * @param linkeTurbidity Linke turbidity, dimensionless
     * @param albedo ground albedo as a fraction
     * @param solarConstant solar constant in W/m^2
     * @param deltaT delta t in seconds
     */
    public record ClearSky(double linkeTurbidity, double albedo, double solarConstant, double deltaT) {}
    /** The energy of a panel in one day: energies in Wh/m^2, peak irradiance in W/m^2, output in kWh.
     * peakHour is null when no step has sun.
     * @param beam beam energy on the plane in Wh/m^2
     * @param skyDiffuse sky-diffuse energy on the plane in Wh/m^2
     * @param groundReflected ground-reflected energy on the plane in Wh/m^2
     * @param planeEnergy total energy on the plane in Wh/m^2
     * @param horizontalEnergy energy on a horizontal plane in Wh/m^2
     * @param peakIrradiance peak plane irradiance in W/m^2
     * @param peakHour local hour of the peak, or null when no step has sun
     * @param sunHours hours with the sun above the horizon
     * @param outputKwh electrical output in kWh
     */
    public record PanelEnergyDay(double beam, double skyDiffuse, double groundReflected, double planeEnergy, double horizontalEnergy, double peakIrradiance, Double peakHour, double sunHours, double outputKwh) {}
    /** Calls rm_solar_panel_energy_day: the clear-sky energy of a panel in one local day, in one record.
     * @param year year; see the user page for units and ranges
     * @param month month; see the user page for units and ranges
     * @param day day; see the user page for units and ranges
     * @param utcOffsetHours local time minus UTC in hours
     * @param site site; see the user page for units and ranges
     * @param panel panel; see the user page for units and ranges
     * @param sky clear sky; see the user page for units and ranges
     * @param steps steps in the day, 24 to 86400
     *
     * @return the calculated record, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static PanelEnergyDay panelEnergyDay(int year, int month, int day, double utcOffsetHours, Site site, Panel panel, ClearSky sky, int steps) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment siteNative = arena.allocate(48, 8);
            siteNative.set(JAVA_DOUBLE, 0, site.latitude());
            siteNative.set(JAVA_DOUBLE, 8, site.longitude());
            siteNative.set(JAVA_DOUBLE, 16, site.elevation());
            siteNative.set(JAVA_DOUBLE, 24, site.pressure());
            siteNative.set(JAVA_DOUBLE, 32, site.temperature());
            siteNative.set(JAVA_DOUBLE, 40, site.atmosphericRefraction());
            MemorySegment panelNative = arena.allocate(32, 8);
            panelNative.set(JAVA_DOUBLE, 0, panel.tilt());
            panelNative.set(JAVA_DOUBLE, 8, panel.azimuth());
            panelNative.set(JAVA_DOUBLE, 16, panel.areaM2());
            panelNative.set(JAVA_DOUBLE, 24, panel.efficiency());
            MemorySegment skyNative = arena.allocate(32, 8);
            skyNative.set(JAVA_DOUBLE, 0, sky.linkeTurbidity());
            skyNative.set(JAVA_DOUBLE, 8, sky.albedo());
            skyNative.set(JAVA_DOUBLE, 16, sky.solarConstant());
            skyNative.set(JAVA_DOUBLE, 24, sky.deltaT());
            MemorySegment out = arena.allocate(80, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_panel_energy_day", year, month, day, utcOffsetHours, siteNative, panelNative, skyNative, steps, out, detail), detail);
            Double peak = out.get(java.lang.foreign.ValueLayout.JAVA_INT, 72) != 0 ? out.get(JAVA_DOUBLE, 48) : null;
            return new PanelEnergyDay(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32), out.get(JAVA_DOUBLE, 40), peak, out.get(JAVA_DOUBLE, 56), out.get(JAVA_DOUBLE, 64));
        }
    }
    /** Calls rm_solar_cos_angle_of_incidence.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double cosAngleOfIncidence(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth) {
        return Native.scalar("rm_solar_cos_angle_of_incidence", false, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth).doubleValue();
    }
    /** Calls rm_solar_cos_angle_of_incidence_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float cosAngleOfIncidence(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth) {
        return Native.scalar("rm_solar_cos_angle_of_incidence_f32", true, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth).floatValue();
    }
    /** Calls rm_solar_relative_air_mass.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double relativeAirMass(double zenith) {
        return Native.scalar("rm_solar_relative_air_mass", false, zenith).doubleValue();
    }
    /** Calls rm_solar_relative_air_mass_f32.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float relativeAirMass(float zenith) {
        return Native.scalar("rm_solar_relative_air_mass_f32", true, zenith).floatValue();
    }
    /** Calls rm_solar_absolute_air_mass.
     * @param relativeAirMass relative air mass; see the user page for units and ranges
     * @param pressure pressure; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double absoluteAirMass(double relativeAirMass, double pressure) {
        return Native.scalar("rm_solar_absolute_air_mass", false, relativeAirMass, pressure).doubleValue();
    }
    /** Calls rm_solar_absolute_air_mass_f32.
     * @param relativeAirMass relative air mass; see the user page for units and ranges
     * @param pressure pressure; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float absoluteAirMass(float relativeAirMass, float pressure) {
        return Native.scalar("rm_solar_absolute_air_mass_f32", true, relativeAirMass, pressure).floatValue();
    }
    /** Calls rm_solar_extraterrestrial_irradiance.
     * @param dayOfYear day of year; see the user page for units and ranges
     * @param solarConstant solar constant; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double extraterrestrialIrradiance(double dayOfYear, double solarConstant) {
        return Native.scalar("rm_solar_extraterrestrial_irradiance", false, dayOfYear, solarConstant).doubleValue();
    }
    /** Calls rm_solar_extraterrestrial_irradiance_f32.
     * @param dayOfYear day of year; see the user page for units and ranges
     * @param solarConstant solar constant; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float extraterrestrialIrradiance(float dayOfYear, float solarConstant) {
        return Native.scalar("rm_solar_extraterrestrial_irradiance_f32", true, dayOfYear, solarConstant).floatValue();
    }
    /** Calls rm_solar_haurwitz_ghi.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double haurwitzGhi(double zenith) {
        return Native.scalar("rm_solar_haurwitz_ghi", false, zenith).doubleValue();
    }
    /** Calls rm_solar_haurwitz_ghi_f32.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float haurwitzGhi(float zenith) {
        return Native.scalar("rm_solar_haurwitz_ghi_f32", true, zenith).floatValue();
    }
    /** Calls rm_solar_ineichen_perez.
     * @param zenith zenith; see the user page for units and ranges
     * @param airMass air mass; see the user page for units and ranges
     * @param linkeTurbidity linke turbidity; see the user page for units and ranges
     * @param altitude altitude; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static Components ineichenPerez(double zenith, double airMass, double linkeTurbidity, double altitude, double dniExtra) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_ineichen_perez", zenith, airMass, linkeTurbidity, altitude, dniExtra, out, detail), detail);
            return new Components(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16));
        }
    }
    /** Calls rm_solar_ineichen_perez_f32.
     * @param zenith zenith; see the user page for units and ranges
     * @param airMass air mass; see the user page for units and ranges
     * @param linkeTurbidity linke turbidity; see the user page for units and ranges
     * @param altitude altitude; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static ComponentsF32 ineichenPerez(float zenith, float airMass, float linkeTurbidity, float altitude, float dniExtra) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_ineichen_perez_f32", zenith, airMass, linkeTurbidity, altitude, dniExtra, out, detail), detail);
            return new ComponentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8));
        }
    }
    /** Calls rm_solar_clearness_index.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double clearnessIndex(double ghi, double zenith, double dniExtra) {
        return Native.scalar("rm_solar_clearness_index", false, ghi, zenith, dniExtra).doubleValue();
    }
    /** Calls rm_solar_clearness_index_f32.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float clearnessIndex(float ghi, float zenith, float dniExtra) {
        return Native.scalar("rm_solar_clearness_index_f32", true, ghi, zenith, dniExtra).floatValue();
    }
    /** Calls rm_solar_airmass_kasten1966.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double airmassKasten1966(double zenith) {
        return Native.scalar("rm_solar_airmass_kasten1966", false, zenith).doubleValue();
    }
    /** Calls rm_solar_airmass_kasten1966_f32.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float airmassKasten1966(float zenith) {
        return Native.scalar("rm_solar_airmass_kasten1966_f32", true, zenith).floatValue();
    }
    /** Calls rm_solar_disc_kn.
     * @param kt kt; see the user page for units and ranges
     * @param airmass airmass; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double discKn(double kt, double airmass) {
        return Native.scalar("rm_solar_disc_kn", false, kt, airmass).doubleValue();
    }
    /** Calls rm_solar_disc_kn_f32.
     * @param kt kt; see the user page for units and ranges
     * @param airmass airmass; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float discKn(float kt, float airmass) {
        return Native.scalar("rm_solar_disc_kn_f32", true, kt, airmass).floatValue();
    }
    /** Calls rm_solar_disc.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param i0Normal i0 normal; see the user page for units and ranges
     * @param airmassAbsolute airmass absolute; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double disc(double ghi, double zenith, double i0Normal, double airmassAbsolute) {
        return Native.scalar("rm_solar_disc", false, ghi, zenith, i0Normal, airmassAbsolute).doubleValue();
    }
    /** Calls rm_solar_disc_f32.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param i0Normal i0 normal; see the user page for units and ranges
     * @param airmassAbsolute airmass absolute; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float disc(float ghi, float zenith, float i0Normal, float airmassAbsolute) {
        return Native.scalar("rm_solar_disc_f32", true, ghi, zenith, i0Normal, airmassAbsolute).floatValue();
    }
    /** Calls rm_solar_erbs_diffuse_fraction.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double erbsDiffuseFraction(double clearnessIndex) {
        return Native.scalar("rm_solar_erbs_diffuse_fraction", false, clearnessIndex).doubleValue();
    }
    /** Calls rm_solar_erbs_diffuse_fraction_f32.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float erbsDiffuseFraction(float clearnessIndex) {
        return Native.scalar("rm_solar_erbs_diffuse_fraction_f32", true, clearnessIndex).floatValue();
    }
    /** Calls rm_solar_erbs.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static Components erbs(double ghi, double zenith, double dniExtra) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_erbs", ghi, zenith, dniExtra, out, detail), detail);
            return new Components(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16));
        }
    }
    /** Calls rm_solar_erbs_f32.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static ComponentsF32 erbs(float ghi, float zenith, float dniExtra) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_erbs_f32", ghi, zenith, dniExtra, out, detail), detail);
            return new ComponentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8));
        }
    }
    /** Calls rm_solar_isotropic_sky_diffuse.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double isotropicSkyDiffuse(double surfaceTilt, double dhi) {
        return Native.scalar("rm_solar_isotropic_sky_diffuse", false, surfaceTilt, dhi).doubleValue();
    }
    /** Calls rm_solar_isotropic_sky_diffuse_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float isotropicSkyDiffuse(float surfaceTilt, float dhi) {
        return Native.scalar("rm_solar_isotropic_sky_diffuse_f32", true, surfaceTilt, dhi).floatValue();
    }
    /** Calls rm_solar_ground_diffuse.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param ghi ghi; see the user page for units and ranges
     * @param albedo albedo; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double groundDiffuse(double surfaceTilt, double ghi, double albedo) {
        return Native.scalar("rm_solar_ground_diffuse", false, surfaceTilt, ghi, albedo).doubleValue();
    }
    /** Calls rm_solar_ground_diffuse_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param ghi ghi; see the user page for units and ranges
     * @param albedo albedo; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float groundDiffuse(float surfaceTilt, float ghi, float albedo) {
        return Native.scalar("rm_solar_ground_diffuse_f32", true, surfaceTilt, ghi, albedo).floatValue();
    }
    /** Calls rm_solar_beam_component.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param dni dni; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double beamComponent(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni) {
        return Native.scalar("rm_solar_beam_component", false, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni).doubleValue();
    }
    /** Calls rm_solar_beam_component_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param dni dni; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float beamComponent(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni) {
        return Native.scalar("rm_solar_beam_component_f32", true, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni).floatValue();
    }
    /** Calls rm_solar_hay_davies_sky_diffuse.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param dni dni; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double hayDaviesSkyDiffuse(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni, double dhi, double dniExtra) {
        return Native.scalar("rm_solar_hay_davies_sky_diffuse", false, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra).doubleValue();
    }
    /** Calls rm_solar_hay_davies_sky_diffuse_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param dni dni; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float hayDaviesSkyDiffuse(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni, float dhi, float dniExtra) {
        return Native.scalar("rm_solar_hay_davies_sky_diffuse_f32", true, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra).floatValue();
    }
    /** Calls rm_solar_ashrae_iam.
     * @param aoi aoi; see the user page for units and ranges
     * @param b0 b0; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double ashraeIam(double aoi, double b0) {
        return Native.scalar("rm_solar_ashrae_iam", false, aoi, b0).doubleValue();
    }
    /** Calls rm_solar_ashrae_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     * @param b0 b0; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float ashraeIam(float aoi, float b0) {
        return Native.scalar("rm_solar_ashrae_iam_f32", true, aoi, b0).floatValue();
    }
    /** Calls rm_solar_martin_ruiz_iam.
     * @param aoi aoi; see the user page for units and ranges
     * @param aR a r; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double martinRuizIam(double aoi, double aR) {
        return Native.scalar("rm_solar_martin_ruiz_iam", false, aoi, aR).doubleValue();
    }
    /** Calls rm_solar_martin_ruiz_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     * @param aR a r; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float martinRuizIam(float aoi, float aR) {
        return Native.scalar("rm_solar_martin_ruiz_iam_f32", true, aoi, aR).floatValue();
    }
    /** Calls rm_solar_physical_iam.
     * @param aoi aoi; see the user page for units and ranges
     * @param n n; see the user page for units and ranges
     * @param extinction extinction; see the user page for units and ranges
     * @param thickness thickness; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double physicalIam(double aoi, double n, double extinction, double thickness) {
        return Native.scalar("rm_solar_physical_iam", false, aoi, n, extinction, thickness).doubleValue();
    }
    /** Calls rm_solar_physical_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     * @param n n; see the user page for units and ranges
     * @param extinction extinction; see the user page for units and ranges
     * @param thickness thickness; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float physicalIam(float aoi, float n, float extinction, float thickness) {
        return Native.scalar("rm_solar_physical_iam_f32", true, aoi, n, extinction, thickness).floatValue();
    }
    /** Calls rm_solar_sandia_module_temperature.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double sandiaModuleTemperature(double poaGlobal, double tempAir, double windSpeed, double a, double b) {
        return Native.scalar("rm_solar_sandia_module_temperature", false, poaGlobal, tempAir, windSpeed, a, b).doubleValue();
    }
    /** Calls rm_solar_sandia_module_temperature_f32.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float sandiaModuleTemperature(float poaGlobal, float tempAir, float windSpeed, float a, float b) {
        return Native.scalar("rm_solar_sandia_module_temperature_f32", true, poaGlobal, tempAir, windSpeed, a, b).floatValue();
    }
    /** Calls rm_solar_sandia_cell_temperature.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     * @param deltaT delta t; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double sandiaCellTemperature(double poaGlobal, double tempAir, double windSpeed, double a, double b, double deltaT) {
        return Native.scalar("rm_solar_sandia_cell_temperature", false, poaGlobal, tempAir, windSpeed, a, b, deltaT).doubleValue();
    }
    /** Calls rm_solar_sandia_cell_temperature_f32.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     * @param deltaT delta t; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float sandiaCellTemperature(float poaGlobal, float tempAir, float windSpeed, float a, float b, float deltaT) {
        return Native.scalar("rm_solar_sandia_cell_temperature_f32", true, poaGlobal, tempAir, windSpeed, a, b, deltaT).floatValue();
    }
    /** Calls rm_solar_faiman_temperature.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param u0 u0; see the user page for units and ranges
     * @param u1 u1; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double faimanTemperature(double poaGlobal, double tempAir, double windSpeed, double u0, double u1) {
        return Native.scalar("rm_solar_faiman_temperature", false, poaGlobal, tempAir, windSpeed, u0, u1).doubleValue();
    }
    /** Calls rm_solar_faiman_temperature_f32.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param u0 u0; see the user page for units and ranges
     * @param u1 u1; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float faimanTemperature(float poaGlobal, float tempAir, float windSpeed, float u0, float u1) {
        return Native.scalar("rm_solar_faiman_temperature_f32", true, poaGlobal, tempAir, windSpeed, u0, u1).floatValue();
    }
    /** Calls rm_solar_pvsyst_temperature.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param uC u c; see the user page for units and ranges
     * @param uV u v; see the user page for units and ranges
     * @param moduleEfficiency module efficiency; see the user page for units and ranges
     * @param alphaAbsorption alpha absorption; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double pvsystTemperature(double poaGlobal, double tempAir, double windSpeed, double uC, double uV, double moduleEfficiency, double alphaAbsorption) {
        return Native.scalar("rm_solar_pvsyst_temperature", false, poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption).doubleValue();
    }
    /** Calls rm_solar_pvsyst_temperature_f32.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param uC u c; see the user page for units and ranges
     * @param uV u v; see the user page for units and ranges
     * @param moduleEfficiency module efficiency; see the user page for units and ranges
     * @param alphaAbsorption alpha absorption; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float pvsystTemperature(float poaGlobal, float tempAir, float windSpeed, float uC, float uV, float moduleEfficiency, float alphaAbsorption) {
        return Native.scalar("rm_solar_pvsyst_temperature_f32", true, poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption).floatValue();
    }
    /** Calls rm_solar_ross_temperature.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param noct noct; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double rossTemperature(double poaGlobal, double tempAir, double noct) {
        return Native.scalar("rm_solar_ross_temperature", false, poaGlobal, tempAir, noct).doubleValue();
    }
    /** Calls rm_solar_ross_temperature_f32.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param noct noct; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float rossTemperature(float poaGlobal, float tempAir, float noct) {
        return Native.scalar("rm_solar_ross_temperature_f32", true, poaGlobal, tempAir, noct).floatValue();
    }
    /** Calls rm_solar_noct_simple_temperature.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param noct noct; see the user page for units and ranges
     * @param moduleEfficiency module efficiency; see the user page for units and ranges
     * @param transmittanceAbsorptance transmittance absorptance; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double noctSimpleTemperature(double poaGlobal, double tempAir, double noct, double moduleEfficiency, double transmittanceAbsorptance) {
        return Native.scalar("rm_solar_noct_simple_temperature", false, poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance).doubleValue();
    }
    /** Calls rm_solar_noct_simple_temperature_f32.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param noct noct; see the user page for units and ranges
     * @param moduleEfficiency module efficiency; see the user page for units and ranges
     * @param transmittanceAbsorptance transmittance absorptance; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float noctSimpleTemperature(float poaGlobal, float tempAir, float noct, float moduleEfficiency, float transmittanceAbsorptance) {
        return Native.scalar("rm_solar_noct_simple_temperature_f32", true, poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance).floatValue();
    }
    /** Calls rm_solar_generic_linear_temperature.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param uConst u const; see the user page for units and ranges
     * @param duWind du wind; see the user page for units and ranges
     * @param moduleEfficiency module efficiency; see the user page for units and ranges
     * @param absorptance absorptance; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double genericLinearTemperature(double poaGlobal, double tempAir, double windSpeed, double uConst, double duWind, double moduleEfficiency, double absorptance) {
        return Native.scalar("rm_solar_generic_linear_temperature", false, poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance).doubleValue();
    }
    /** Calls rm_solar_generic_linear_temperature_f32.
     * @param poaGlobal poa global; see the user page for units and ranges
     * @param tempAir temp air; see the user page for units and ranges
     * @param windSpeed wind speed; see the user page for units and ranges
     * @param uConst u const; see the user page for units and ranges
     * @param duWind du wind; see the user page for units and ranges
     * @param moduleEfficiency module efficiency; see the user page for units and ranges
     * @param absorptance absorptance; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float genericLinearTemperature(float poaGlobal, float tempAir, float windSpeed, float uConst, float duWind, float moduleEfficiency, float absorptance) {
        return Native.scalar("rm_solar_generic_linear_temperature_f32", true, poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance).floatValue();
    }
    /** Calls rm_solar_boland_diffuse_fraction.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double bolandDiffuseFraction(double clearnessIndex, double a, double b) {
        return Native.scalar("rm_solar_boland_diffuse_fraction", false, clearnessIndex, a, b).doubleValue();
    }
    /** Calls rm_solar_boland_diffuse_fraction_f32.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float bolandDiffuseFraction(float clearnessIndex, float a, float b) {
        return Native.scalar("rm_solar_boland_diffuse_fraction_f32", true, clearnessIndex, a, b).floatValue();
    }
    /** Calls rm_solar_boland.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static Components boland(double ghi, double zenith, double dniExtra, double a, double b) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_boland", ghi, zenith, dniExtra, a, b, out, detail), detail);
            return new Components(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16));
        }
    }
    /** Calls rm_solar_boland_f32.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static ComponentsF32 boland(float ghi, float zenith, float dniExtra, float a, float b) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_boland_f32", ghi, zenith, dniExtra, a, b, out, detail), detail);
            return new ComponentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8));
        }
    }
    /** Calls rm_solar_orgill_hollands_diffuse_fraction.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double orgillHollandsDiffuseFraction(double clearnessIndex) {
        return Native.scalar("rm_solar_orgill_hollands_diffuse_fraction", false, clearnessIndex).doubleValue();
    }
    /** Calls rm_solar_orgill_hollands_diffuse_fraction_f32.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float orgillHollandsDiffuseFraction(float clearnessIndex) {
        return Native.scalar("rm_solar_orgill_hollands_diffuse_fraction_f32", true, clearnessIndex).floatValue();
    }
    /** Calls rm_solar_orgill_hollands.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static Components orgillHollands(double ghi, double zenith, double dniExtra) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_orgill_hollands", ghi, zenith, dniExtra, out, detail), detail);
            return new Components(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16));
        }
    }
    /** Calls rm_solar_orgill_hollands_f32.
     * @param ghi ghi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static ComponentsF32 orgillHollands(float ghi, float zenith, float dniExtra) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_orgill_hollands_f32", ghi, zenith, dniExtra, out, detail), detail);
            return new ComponentsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8));
        }
    }
    /** Calls rm_solar_closure_dni.
     * @param ghi ghi; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double closureDni(double ghi, double dhi, double zenith) {
        return Native.scalar("rm_solar_closure_dni", false, ghi, dhi, zenith).doubleValue();
    }
    /** Calls rm_solar_closure_dni_f32.
     * @param ghi ghi; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float closureDni(float ghi, float dhi, float zenith) {
        return Native.scalar("rm_solar_closure_dni_f32", true, ghi, dhi, zenith).floatValue();
    }
    /** Calls rm_solar_closure_ghi.
     * @param dni dni; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double closureGhi(double dni, double dhi, double zenith) {
        return Native.scalar("rm_solar_closure_ghi", false, dni, dhi, zenith).doubleValue();
    }
    /** Calls rm_solar_closure_ghi_f32.
     * @param dni dni; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float closureGhi(float dni, float dhi, float zenith) {
        return Native.scalar("rm_solar_closure_ghi_f32", true, dni, dhi, zenith).floatValue();
    }
    /** Calls rm_solar_closure_dhi.
     * @param ghi ghi; see the user page for units and ranges
     * @param dni dni; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double closureDhi(double ghi, double dni, double zenith) {
        return Native.scalar("rm_solar_closure_dhi", false, ghi, dni, zenith).doubleValue();
    }
    /** Calls rm_solar_closure_dhi_f32.
     * @param ghi ghi; see the user page for units and ranges
     * @param dni dni; see the user page for units and ranges
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float closureDhi(float ghi, float dni, float zenith) {
        return Native.scalar("rm_solar_closure_dhi_f32", true, ghi, dni, zenith).floatValue();
    }
    /** Calls rm_solar_clearsky_index.
     * @param ghi ghi; see the user page for units and ranges
     * @param clearskyGhi clearsky ghi; see the user page for units and ranges
     * @param maxIndex max index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double clearskyIndex(double ghi, double clearskyGhi, double maxIndex) {
        return Native.scalar("rm_solar_clearsky_index", false, ghi, clearskyGhi, maxIndex).doubleValue();
    }
    /** Calls rm_solar_clearsky_index_f32.
     * @param ghi ghi; see the user page for units and ranges
     * @param clearskyGhi clearsky ghi; see the user page for units and ranges
     * @param maxIndex max index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float clearskyIndex(float ghi, float clearskyGhi, float maxIndex) {
        return Native.scalar("rm_solar_clearsky_index_f32", true, ghi, clearskyGhi, maxIndex).floatValue();
    }
    /** Calls rm_solar_tracker_ideal_rotation.
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param axisTilt axis tilt; see the user page for units and ranges
     * @param axisAzimuth axis azimuth; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double trackerIdealRotation(double solarZenith, double solarAzimuth, double axisTilt, double axisAzimuth) {
        return Native.scalar("rm_solar_tracker_ideal_rotation", false, solarZenith, solarAzimuth, axisTilt, axisAzimuth).doubleValue();
    }
    /** Calls rm_solar_tracker_ideal_rotation_f32.
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param axisTilt axis tilt; see the user page for units and ranges
     * @param axisAzimuth axis azimuth; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float trackerIdealRotation(float solarZenith, float solarAzimuth, float axisTilt, float axisAzimuth) {
        return Native.scalar("rm_solar_tracker_ideal_rotation_f32", true, solarZenith, solarAzimuth, axisTilt, axisAzimuth).floatValue();
    }
    /** Calls rm_solar_profile_angle.
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double profileAngle(double solarZenith, double solarAzimuth, double surfaceAzimuth) {
        return Native.scalar("rm_solar_profile_angle", false, solarZenith, solarAzimuth, surfaceAzimuth).doubleValue();
    }
    /** Calls rm_solar_profile_angle_f32.
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float profileAngle(float solarZenith, float solarAzimuth, float surfaceAzimuth) {
        return Native.scalar("rm_solar_profile_angle_f32", true, solarZenith, solarAzimuth, surfaceAzimuth).floatValue();
    }
    /** Calls rm_solar_masking_angle.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param gcr gcr; see the user page for units and ranges
     * @param slantHeight slant height; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double maskingAngle(double surfaceTilt, double gcr, double slantHeight) {
        return Native.scalar("rm_solar_masking_angle", false, surfaceTilt, gcr, slantHeight).doubleValue();
    }
    /** Calls rm_solar_masking_angle_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param gcr gcr; see the user page for units and ranges
     * @param slantHeight slant height; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float maskingAngle(float surfaceTilt, float gcr, float slantHeight) {
        return Native.scalar("rm_solar_masking_angle_f32", true, surfaceTilt, gcr, slantHeight).floatValue();
    }
    /** Calls rm_solar_row_shaded_fraction.
     * @param profileAngle profile angle; see the user page for units and ranges
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param gcr gcr; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double rowShadedFraction(double profileAngle, double surfaceTilt, double gcr) {
        return Native.scalar("rm_solar_row_shaded_fraction", false, profileAngle, surfaceTilt, gcr).doubleValue();
    }
    /** Calls rm_solar_row_shaded_fraction_f32.
     * @param profileAngle profile angle; see the user page for units and ranges
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param gcr gcr; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float rowShadedFraction(float profileAngle, float surfaceTilt, float gcr) {
        return Native.scalar("rm_solar_row_shaded_fraction_f32", true, profileAngle, surfaceTilt, gcr).floatValue();
    }
    /** Calls rm_solar_masked_sky_view_factor.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param maskingAngle masking angle; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double maskedSkyViewFactor(double surfaceTilt, double maskingAngle) {
        return Native.scalar("rm_solar_masked_sky_view_factor", false, surfaceTilt, maskingAngle).doubleValue();
    }
    /** Calls rm_solar_masked_sky_view_factor_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param maskingAngle masking angle; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float maskedSkyViewFactor(float surfaceTilt, float maskingAngle) {
        return Native.scalar("rm_solar_masked_sky_view_factor_f32", true, surfaceTilt, maskingAngle).floatValue();
    }
    /** Calls rm_solar_tracker_rotation.
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param axisTilt axis tilt; see the user page for units and ranges
     * @param axisAzimuth axis azimuth; see the user page for units and ranges
     * @param maxAngle max angle; see the user page for units and ranges
     * @param gcr gcr; see the user page for units and ranges
     * @param backtrack backtrack; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double trackerRotation(double solarZenith, double solarAzimuth, double axisTilt, double axisAzimuth, double maxAngle, double gcr, int backtrack) {
        return Native.scalar("rm_solar_tracker_rotation", false, solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, backtrack).doubleValue();
    }
    /** Calls rm_solar_tracker_surface.
     * @param rotation rotation; see the user page for units and ranges
     * @param axisTilt axis tilt; see the user page for units and ranges
     * @param axisAzimuth axis azimuth; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static SurfaceOrientation trackerSurface(double rotation, double axisTilt, double axisAzimuth) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_tracker_surface", rotation, axisTilt, axisAzimuth, out, detail), detail);
            return new SurfaceOrientation(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Calls rm_solar_tracker_rotation_f32.
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param axisTilt axis tilt; see the user page for units and ranges
     * @param axisAzimuth axis azimuth; see the user page for units and ranges
     * @param maxAngle max angle; see the user page for units and ranges
     * @param gcr gcr; see the user page for units and ranges
     * @param backtrack backtrack; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float trackerRotation(float solarZenith, float solarAzimuth, float axisTilt, float axisAzimuth, float maxAngle, float gcr, int backtrack) {
        return Native.scalar("rm_solar_tracker_rotation_f32", true, solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, backtrack).floatValue();
    }
    /** Calls rm_solar_tracker_surface_f32.
     * @param rotation rotation; see the user page for units and ranges
     * @param axisTilt axis tilt; see the user page for units and ranges
     * @param axisAzimuth axis azimuth; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static SurfaceOrientationF32 trackerSurface(float rotation, float axisTilt, float axisAzimuth) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_tracker_surface_f32", rotation, axisTilt, axisAzimuth, out, detail), detail);
            return new SurfaceOrientationF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    /** Calls rm_solar_schlick_iam.
     * @param aoi aoi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double schlickIam(double aoi) {
        return Native.scalar("rm_solar_schlick_iam", false, aoi).doubleValue();
    }
    /** Calls rm_solar_schlick_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float schlickIam(float aoi) {
        return Native.scalar("rm_solar_schlick_iam_f32", true, aoi).floatValue();
    }
    /** Calls rm_solar_hour_angle.
     * @param hoursUt hours ut; see the user page for units and ranges
     * @param longitude longitude; see the user page for units and ranges
     * @param equationOfTime equation of time; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double hourAngle(double hoursUt, double longitude, double equationOfTime) {
        return Native.scalar("rm_solar_hour_angle", false, hoursUt, longitude, equationOfTime).doubleValue();
    }
    /** Calls rm_solar_hour_angle_f32.
     * @param hoursUt hours ut; see the user page for units and ranges
     * @param longitude longitude; see the user page for units and ranges
     * @param equationOfTime equation of time; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float hourAngle(float hoursUt, float longitude, float equationOfTime) {
        return Native.scalar("rm_solar_hour_angle_f32", true, hoursUt, longitude, equationOfTime).floatValue();
    }
    /** Calls rm_solar_sunset_hour_angle.
     * @param latitude latitude; see the user page for units and ranges
     * @param declination declination; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double sunsetHourAngle(double latitude, double declination) {
        return Native.scalar("rm_solar_sunset_hour_angle", false, latitude, declination).doubleValue();
    }
    /** Calls rm_solar_sunset_hour_angle_f32.
     * @param latitude latitude; see the user page for units and ranges
     * @param declination declination; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float sunsetHourAngle(float latitude, float declination) {
        return Native.scalar("rm_solar_sunset_hour_angle_f32", true, latitude, declination).floatValue();
    }
    /** Calls rm_solar_daily_extraterrestrial_horizontal.
     * @param latitude latitude; see the user page for units and ranges
     * @param declination declination; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double dailyExtraterrestrialHorizontal(double latitude, double declination, double dniExtra) {
        return Native.scalar("rm_solar_daily_extraterrestrial_horizontal", false, latitude, declination, dniExtra).doubleValue();
    }
    /** Calls rm_solar_daily_extraterrestrial_horizontal_f32.
     * @param latitude latitude; see the user page for units and ranges
     * @param declination declination; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float dailyExtraterrestrialHorizontal(float latitude, float declination, float dniExtra) {
        return Native.scalar("rm_solar_daily_extraterrestrial_horizontal_f32", true, latitude, declination, dniExtra).floatValue();
    }
    /** Calls rm_solar_reindl_sky_diffuse.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param dni dni; see the user page for units and ranges
     * @param ghi ghi; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double reindlSkyDiffuse(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni, double ghi, double dhi, double dniExtra) {
        return Native.scalar("rm_solar_reindl_sky_diffuse", false, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra).doubleValue();
    }
    /** Calls rm_solar_reindl_sky_diffuse_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param dni dni; see the user page for units and ranges
     * @param ghi ghi; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     * @param dniExtra dni extra; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float reindlSkyDiffuse(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni, float ghi, float dhi, float dniExtra) {
        return Native.scalar("rm_solar_reindl_sky_diffuse_f32", true, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra).floatValue();
    }
    /** Calls rm_solar_perez_sky_diffuse.
     * @param surfaceTilt surface tilt in degrees, 0 to 180
     * @param surfaceAzimuth surface azimuth in degrees, -360 to 360
     * @param solarZenith solar zenith in degrees, 0 to 180
     * @param solarAzimuth solar azimuth in degrees, -360 to 360
     * @param dni direct normal irradiance in W/m2, at least 0
     * @param dhi diffuse horizontal irradiance in W/m2, at least 0
     * @param dniExtra extraterrestrial irradiance in W/m2, above 0
     * @param airmassAbsolute absolute air mass, at least 0
     *
     * @return the sky diffuse irradiance on the tilted plane in W/m2
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double perezSkyDiffuse(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni, double dhi, double dniExtra, double airmassAbsolute) {
        return Native.scalar("rm_solar_perez_sky_diffuse", false, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute).doubleValue();
    }
    /** Calls rm_solar_perez_components.
     * @param surfaceTilt surface tilt in degrees, 0 to 180
     * @param surfaceAzimuth surface azimuth in degrees, -360 to 360
     * @param solarZenith solar zenith in degrees, 0 to 180
     * @param solarAzimuth solar azimuth in degrees, -360 to 360
     * @param dni direct normal irradiance in W/m2, at least 0
     * @param dhi diffuse horizontal irradiance in W/m2, at least 0
     * @param dniExtra extraterrestrial irradiance in W/m2, above 0
     * @param airmassAbsolute absolute air mass, at least 0
     *
     * @return the isotropic, circumsolar and horizon parts in W/m2, before the clamp at 0
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static PerezParts perezComponents(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni, double dhi, double dniExtra, double airmassAbsolute) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_perez_components", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, out, detail), detail);
            return new PerezParts(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16));
        }
    }
    /** Calls rm_solar_perez_sky_diffuse_f32.
     * @param surfaceTilt surface tilt in degrees, 0 to 180
     * @param surfaceAzimuth surface azimuth in degrees, -360 to 360
     * @param solarZenith solar zenith in degrees, 0 to 180
     * @param solarAzimuth solar azimuth in degrees, -360 to 360
     * @param dni direct normal irradiance in W/m2, at least 0
     * @param dhi diffuse horizontal irradiance in W/m2, at least 0
     * @param dniExtra extraterrestrial irradiance in W/m2, above 0
     * @param airmassAbsolute absolute air mass, at least 0
     *
     * @return the sky diffuse irradiance on the tilted plane in W/m2
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float perezSkyDiffuse(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni, float dhi, float dniExtra, float airmassAbsolute) {
        return Native.scalar("rm_solar_perez_sky_diffuse_f32", true, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute).floatValue();
    }
    /** Calls rm_solar_perez_components_f32.
     * @param surfaceTilt surface tilt in degrees, 0 to 180
     * @param surfaceAzimuth surface azimuth in degrees, -360 to 360
     * @param solarZenith solar zenith in degrees, 0 to 180
     * @param solarAzimuth solar azimuth in degrees, -360 to 360
     * @param dni direct normal irradiance in W/m2, at least 0
     * @param dhi diffuse horizontal irradiance in W/m2, at least 0
     * @param dniExtra extraterrestrial irradiance in W/m2, above 0
     * @param airmassAbsolute absolute air mass, at least 0
     *
     * @return the isotropic, circumsolar and horizon parts in W/m2, before the clamp at 0
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static PerezPartsF32 perezComponents(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni, float dhi, float dniExtra, float airmassAbsolute) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_perez_components_f32", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, out, detail), detail);
            return new PerezPartsF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8));
        }
    }
    /** Calls rm_solar_klucher_sky_diffuse.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param ghi ghi; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double klucherSkyDiffuse(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double ghi, double dhi) {
        return Native.scalar("rm_solar_klucher_sky_diffuse", false, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi).doubleValue();
    }
    /** Calls rm_solar_klucher_sky_diffuse_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param surfaceAzimuth surface azimuth; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param solarAzimuth solar azimuth; see the user page for units and ranges
     * @param ghi ghi; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float klucherSkyDiffuse(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float ghi, float dhi) {
        return Native.scalar("rm_solar_klucher_sky_diffuse_f32", true, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi).floatValue();
    }
    /** Calls rm_solar_king_sky_diffuse.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param ghi ghi; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double kingSkyDiffuse(double surfaceTilt, double solarZenith, double ghi, double dhi) {
        return Native.scalar("rm_solar_king_sky_diffuse", false, surfaceTilt, solarZenith, ghi, dhi).doubleValue();
    }
    /** Calls rm_solar_king_sky_diffuse_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param solarZenith solar zenith; see the user page for units and ranges
     * @param ghi ghi; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float kingSkyDiffuse(float surfaceTilt, float solarZenith, float ghi, float dhi) {
        return Native.scalar("rm_solar_king_sky_diffuse_f32", true, surfaceTilt, solarZenith, ghi, dhi).floatValue();
    }
    /** Calls rm_solar_sun_rise_transit_set.
     * @param jd0HUt jd 0h ut; see the user page for units and ranges
     * @param deltaT delta t; see the user page for units and ranges
     * @param site site; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static SunTimes sunRiseTransitSet(double jd0HUt, double deltaT, Site site) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment siteNative = arena.allocate(48, 8);
            siteNative.set(JAVA_DOUBLE, 0, site.latitude());
            siteNative.set(JAVA_DOUBLE, 8, site.longitude());
            siteNative.set(JAVA_DOUBLE, 16, site.elevation());
            siteNative.set(JAVA_DOUBLE, 24, site.pressure());
            siteNative.set(JAVA_DOUBLE, 32, site.temperature());
            siteNative.set(JAVA_DOUBLE, 40, site.atmosphericRefraction());
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sun_rise_transit_set", jd0HUt, deltaT, siteNative, out, detail), detail);
            return new SunTimes(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16));
        }
    }
    /** Calls rm_solar_analytic_sun_position.
     * @param latitude latitude; see the user page for units and ranges
     * @param declination declination; see the user page for units and ranges
     * @param hourAngle hour angle; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static AnalyticPosition analyticSunPosition(double latitude, double declination, double hourAngle) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_analytic_sun_position", latitude, declination, hourAngle, out, detail), detail);
            return new AnalyticPosition(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Calls rm_solar_sapm_iam.
     * @param aoi aoi; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double sapmIam(double aoi, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            if (b.length != 6) throw new IllegalArgumentException("SAPM needs six coefficients");
            MemorySegment bNative = arena.allocateFrom(JAVA_DOUBLE, b);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sapm_iam", aoi, bNative, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_table_iam.
     * @param aoi aoi; see the user page for units and ranges
     * @param angles angles; see the user page for units and ranges
     * @param values values; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double tableIam(double aoi, double[] angles, double[] values) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment anglesNative = arena.allocateFrom(JAVA_DOUBLE, angles);
            MemorySegment valuesNative = arena.allocateFrom(JAVA_DOUBLE, values);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_table_iam", aoi, anglesNative, angles.length, valuesNative, values.length, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_analytic_sun_position_f32.
     * @param latitude latitude; see the user page for units and ranges
     * @param declination declination; see the user page for units and ranges
     * @param hourAngle hour angle; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static AnalyticPositionF32 analyticSunPosition(float latitude, float declination, float hourAngle) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_analytic_sun_position_f32", latitude, declination, hourAngle, out, detail), detail);
            return new AnalyticPositionF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    /** Calls rm_solar_sapm_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     * @param b b; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float sapmIam(float aoi, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            if (b.length != 6) throw new IllegalArgumentException("SAPM needs six coefficients");
            MemorySegment bNative = arena.allocateFrom(JAVA_FLOAT, b);
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sapm_iam_f32", aoi, bNative, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_table_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     * @param angles angles; see the user page for units and ranges
     * @param values values; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float tableIam(float aoi, float[] angles, float[] values) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment anglesNative = arena.allocateFrom(JAVA_FLOAT, angles);
            MemorySegment valuesNative = arena.allocateFrom(JAVA_FLOAT, values);
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_table_iam_f32", aoi, anglesNative, angles.length, valuesNative, values.length, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Decode an existing C status without returning a numeric status.
     * @param code a C status
     *
     * @return the error kind
     */
    public static SolarException.Kind errorKind(int code) {
        return SolarException.Kind.fromCode(Native.call("rm_solar_error_kind", code));
    }
    /** Name an existing C status.
     * @param code a C status
     *
     * @return the native error kind name
     */
    public static String errorKindName(int code) { return Native.text("rm_solar_error_kind_name", code); }
    /** Calls rm_solar_delta_t.
     * @param year decimal year in [-2000, 6000]; see the user page
     *
     * @return delta-T (TT minus UT) in seconds
     * @throws SolarException if the year is out of range or not finite
     */
    public static double deltaT(double year) {
        return Native.scalar("rm_solar_delta_t", false, year).doubleValue();
    }
    /** Calls rm_solar_delta_t_f32.
     * @param year decimal year in [-2000, 6000]; see the user page
     *
     * @return delta-T (TT minus UT) in seconds
     * @throws SolarException if the year is out of range or not finite
     */
    public static float deltaT(float year) {
        return Native.scalar("rm_solar_delta_t_f32", true, year).floatValue();
    }
    /** Return the native library version.
     * @return version string */
    public static String version() { return Native.text("rm_solar_version"); }
    /** Calls unixToJulianDay with measured arguments and propagates their standard deviations.
     * @param seconds measured seconds, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult unixToJulianDay(Measured seconds) {
        return Seams.run("unixToJulianDay", Uncertain::unixToJulianDayPropagate, seconds);
    }
    /** Calls cosAngleOfIncidence with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
     * @param solarZenith measured solarZenith, value and standard deviation
     * @param solarAzimuth measured solarAzimuth, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult cosAngleOfIncidence(Measured surfaceTilt, Measured surfaceAzimuth, Measured solarZenith, Measured solarAzimuth) {
        return Seams.run("cosAngleOfIncidence", Uncertain::cosAngleOfIncidencePropagate, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth);
    }
    /** Calls relativeAirMass with measured arguments and propagates their standard deviations.
     * @param zenith measured zenith, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult relativeAirMass(Measured zenith) {
        return Seams.run("relativeAirMass", Uncertain::relativeAirMassPropagate, zenith);
    }
    /** Calls airmassKasten1966 with measured arguments and propagates their standard deviations.
     * @param zenith measured zenith, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult airmassKasten1966(Measured zenith) {
        return Seams.run("airmassKasten1966", Uncertain::airmassKasten1966Propagate, zenith);
    }
    /** Calls absoluteAirMass with measured arguments and propagates their standard deviations.
     * @param relativeAirMass measured relativeAirMass, value and standard deviation
     * @param pressure measured pressure, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult absoluteAirMass(Measured relativeAirMass, Measured pressure) {
        return Seams.run("absoluteAirMass", Uncertain::absoluteAirMassPropagate, relativeAirMass, pressure);
    }
    /** Calls extraterrestrialIrradiance with measured arguments and propagates their standard deviations.
     * @param dayOfYear measured dayOfYear, value and standard deviation
     * @param solarConstant measured solarConstant, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult extraterrestrialIrradiance(Measured dayOfYear, Measured solarConstant) {
        return Seams.run("extraterrestrialIrradiance", Uncertain::extraterrestrialIrradiancePropagate, dayOfYear, solarConstant);
    }
    /** Calls haurwitzGhi with measured arguments and propagates their standard deviations.
     * @param zenith measured zenith, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult haurwitzGhi(Measured zenith) {
        return Seams.run("haurwitzGhi", Uncertain::haurwitzGhiPropagate, zenith);
    }
    /** Calls clearnessIndex with measured arguments and propagates their standard deviations.
     * @param ghi measured ghi, value and standard deviation
     * @param zenith measured zenith, value and standard deviation
     * @param dniExtra measured dniExtra, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult clearnessIndex(Measured ghi, Measured zenith, Measured dniExtra) {
        return Seams.run("clearnessIndex", Uncertain::clearnessIndexPropagate, ghi, zenith, dniExtra);
    }
    /** Calls erbsDiffuseFraction with measured arguments and propagates their standard deviations.
     * @param clearnessIndex measured clearnessIndex, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult erbsDiffuseFraction(Measured clearnessIndex) {
        return Seams.run("erbsDiffuseFraction", Uncertain::erbsDiffuseFractionPropagate, clearnessIndex);
    }
    /** Calls isotropicSkyDiffuse with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param dhi measured dhi, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult isotropicSkyDiffuse(Measured surfaceTilt, Measured dhi) {
        return Seams.run("isotropicSkyDiffuse", Uncertain::isotropicSkyDiffusePropagate, surfaceTilt, dhi);
    }
    /** Calls groundDiffuse with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param ghi measured ghi, value and standard deviation
     * @param albedo measured albedo, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult groundDiffuse(Measured surfaceTilt, Measured ghi, Measured albedo) {
        return Seams.run("groundDiffuse", Uncertain::groundDiffusePropagate, surfaceTilt, ghi, albedo);
    }
    /** Calls beamComponent with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
     * @param solarZenith measured solarZenith, value and standard deviation
     * @param solarAzimuth measured solarAzimuth, value and standard deviation
     * @param dni measured dni, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult beamComponent(Measured surfaceTilt, Measured surfaceAzimuth, Measured solarZenith, Measured solarAzimuth, Measured dni) {
        return Seams.run("beamComponent", Uncertain::beamComponentPropagate, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni);
    }
    /** Calls hayDaviesSkyDiffuse with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
     * @param solarZenith measured solarZenith, value and standard deviation
     * @param solarAzimuth measured solarAzimuth, value and standard deviation
     * @param dni measured dni, value and standard deviation
     * @param dhi measured dhi, value and standard deviation
     * @param dniExtra measured dniExtra, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult hayDaviesSkyDiffuse(Measured surfaceTilt, Measured surfaceAzimuth, Measured solarZenith, Measured solarAzimuth, Measured dni, Measured dhi, Measured dniExtra) {
        return Seams.run("hayDaviesSkyDiffuse", Uncertain::hayDaviesSkyDiffusePropagate, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra);
    }
    /** Calls ashraeIam with measured arguments and propagates their standard deviations.
     * @param aoi measured aoi, value and standard deviation
     * @param b0 measured b0, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult ashraeIam(Measured aoi, Measured b0) {
        return Seams.run("ashraeIam", Uncertain::ashraeIamPropagate, aoi, b0);
    }
    /** Calls martinRuizIam with measured arguments and propagates their standard deviations.
     * @param aoi measured aoi, value and standard deviation
     * @param aR measured aR, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult martinRuizIam(Measured aoi, Measured aR) {
        return Seams.run("martinRuizIam", Uncertain::martinRuizIamPropagate, aoi, aR);
    }
    /** Calls physicalIam with measured arguments and propagates their standard deviations.
     * @param aoi measured aoi, value and standard deviation
     * @param n measured n, value and standard deviation
     * @param extinction measured extinction, value and standard deviation
     * @param thickness measured thickness, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult physicalIam(Measured aoi, Measured n, Measured extinction, Measured thickness) {
        return Seams.run("physicalIam", Uncertain::physicalIamPropagate, aoi, n, extinction, thickness);
    }
    /** Calls sandiaModuleTemperature with measured arguments and propagates their standard deviations.
     * @param poaGlobal measured poaGlobal, value and standard deviation
     * @param tempAir measured tempAir, value and standard deviation
     * @param windSpeed measured windSpeed, value and standard deviation
     * @param a measured a, value and standard deviation
     * @param b measured b, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult sandiaModuleTemperature(Measured poaGlobal, Measured tempAir, Measured windSpeed, Measured a, Measured b) {
        return Seams.run("sandiaModuleTemperature", Uncertain::sandiaModuleTemperaturePropagate, poaGlobal, tempAir, windSpeed, a, b);
    }
    /** Calls sandiaCellTemperature with measured arguments and propagates their standard deviations.
     * @param poaGlobal measured poaGlobal, value and standard deviation
     * @param tempAir measured tempAir, value and standard deviation
     * @param windSpeed measured windSpeed, value and standard deviation
     * @param a measured a, value and standard deviation
     * @param b measured b, value and standard deviation
     * @param deltaT measured deltaT, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult sandiaCellTemperature(Measured poaGlobal, Measured tempAir, Measured windSpeed, Measured a, Measured b, Measured deltaT) {
        return Seams.run("sandiaCellTemperature", Uncertain::sandiaCellTemperaturePropagate, poaGlobal, tempAir, windSpeed, a, b, deltaT);
    }
    /** Calls faimanTemperature with measured arguments and propagates their standard deviations.
     * @param poaGlobal measured poaGlobal, value and standard deviation
     * @param tempAir measured tempAir, value and standard deviation
     * @param windSpeed measured windSpeed, value and standard deviation
     * @param u0 measured u0, value and standard deviation
     * @param u1 measured u1, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult faimanTemperature(Measured poaGlobal, Measured tempAir, Measured windSpeed, Measured u0, Measured u1) {
        return Seams.run("faimanTemperature", Uncertain::faimanTemperaturePropagate, poaGlobal, tempAir, windSpeed, u0, u1);
    }
    /** Calls pvsystTemperature with measured arguments and propagates their standard deviations.
     * @param poaGlobal measured poaGlobal, value and standard deviation
     * @param tempAir measured tempAir, value and standard deviation
     * @param windSpeed measured windSpeed, value and standard deviation
     * @param uC measured uC, value and standard deviation
     * @param uV measured uV, value and standard deviation
     * @param moduleEfficiency measured moduleEfficiency, value and standard deviation
     * @param alphaAbsorption measured alphaAbsorption, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult pvsystTemperature(Measured poaGlobal, Measured tempAir, Measured windSpeed, Measured uC, Measured uV, Measured moduleEfficiency, Measured alphaAbsorption) {
        return Seams.run("pvsystTemperature", Uncertain::pvsystTemperaturePropagate, poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption);
    }
    /** Calls rossTemperature with measured arguments and propagates their standard deviations.
     * @param poaGlobal measured poaGlobal, value and standard deviation
     * @param tempAir measured tempAir, value and standard deviation
     * @param noct measured noct, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult rossTemperature(Measured poaGlobal, Measured tempAir, Measured noct) {
        return Seams.run("rossTemperature", Uncertain::rossTemperaturePropagate, poaGlobal, tempAir, noct);
    }
    /** Calls noctSimpleTemperature with measured arguments and propagates their standard deviations.
     * @param poaGlobal measured poaGlobal, value and standard deviation
     * @param tempAir measured tempAir, value and standard deviation
     * @param noct measured noct, value and standard deviation
     * @param moduleEfficiency measured moduleEfficiency, value and standard deviation
     * @param transmittanceAbsorptance measured transmittanceAbsorptance, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult noctSimpleTemperature(Measured poaGlobal, Measured tempAir, Measured noct, Measured moduleEfficiency, Measured transmittanceAbsorptance) {
        return Seams.run("noctSimpleTemperature", Uncertain::noctSimpleTemperaturePropagate, poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance);
    }
    /** Calls genericLinearTemperature with measured arguments and propagates their standard deviations.
     * @param poaGlobal measured poaGlobal, value and standard deviation
     * @param tempAir measured tempAir, value and standard deviation
     * @param windSpeed measured windSpeed, value and standard deviation
     * @param uConst measured uConst, value and standard deviation
     * @param duWind measured duWind, value and standard deviation
     * @param moduleEfficiency measured moduleEfficiency, value and standard deviation
     * @param absorptance measured absorptance, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult genericLinearTemperature(Measured poaGlobal, Measured tempAir, Measured windSpeed, Measured uConst, Measured duWind, Measured moduleEfficiency, Measured absorptance) {
        return Seams.run("genericLinearTemperature", Uncertain::genericLinearTemperaturePropagate, poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance);
    }
    /** Calls bolandDiffuseFraction with measured arguments and propagates their standard deviations.
     * @param clearnessIndex measured clearnessIndex, value and standard deviation
     * @param a measured a, value and standard deviation
     * @param b measured b, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult bolandDiffuseFraction(Measured clearnessIndex, Measured a, Measured b) {
        return Seams.run("bolandDiffuseFraction", Uncertain::bolandDiffuseFractionPropagate, clearnessIndex, a, b);
    }
    /** Calls orgillHollandsDiffuseFraction with measured arguments and propagates their standard deviations.
     * @param clearnessIndex measured clearnessIndex, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult orgillHollandsDiffuseFraction(Measured clearnessIndex) {
        return Seams.run("orgillHollandsDiffuseFraction", Uncertain::orgillHollandsDiffuseFractionPropagate, clearnessIndex);
    }
    /** Calls closureDni with measured arguments and propagates their standard deviations.
     * @param ghi measured ghi, value and standard deviation
     * @param dhi measured dhi, value and standard deviation
     * @param zenith measured zenith, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult closureDni(Measured ghi, Measured dhi, Measured zenith) {
        return Seams.run("closureDni", Uncertain::closureDniPropagate, ghi, dhi, zenith);
    }
    /** Calls closureGhi with measured arguments and propagates their standard deviations.
     * @param dni measured dni, value and standard deviation
     * @param dhi measured dhi, value and standard deviation
     * @param zenith measured zenith, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult closureGhi(Measured dni, Measured dhi, Measured zenith) {
        return Seams.run("closureGhi", Uncertain::closureGhiPropagate, dni, dhi, zenith);
    }
    /** Calls closureDhi with measured arguments and propagates their standard deviations.
     * @param ghi measured ghi, value and standard deviation
     * @param dni measured dni, value and standard deviation
     * @param zenith measured zenith, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult closureDhi(Measured ghi, Measured dni, Measured zenith) {
        return Seams.run("closureDhi", Uncertain::closureDhiPropagate, ghi, dni, zenith);
    }
    /** Calls clearskyIndex with measured arguments and propagates their standard deviations.
     * @param ghi measured ghi, value and standard deviation
     * @param clearskyGhi measured clearskyGhi, value and standard deviation
     * @param maxIndex measured maxIndex, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult clearskyIndex(Measured ghi, Measured clearskyGhi, Measured maxIndex) {
        return Seams.run("clearskyIndex", Uncertain::clearskyIndexPropagate, ghi, clearskyGhi, maxIndex);
    }
    /** Calls trackerIdealRotation with measured arguments and propagates their standard deviations.
     * @param solarZenith measured solarZenith, value and standard deviation
     * @param solarAzimuth measured solarAzimuth, value and standard deviation
     * @param axisTilt measured axisTilt, value and standard deviation
     * @param axisAzimuth measured axisAzimuth, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult trackerIdealRotation(Measured solarZenith, Measured solarAzimuth, Measured axisTilt, Measured axisAzimuth) {
        return Seams.run("trackerIdealRotation", Uncertain::trackerIdealRotationPropagate, solarZenith, solarAzimuth, axisTilt, axisAzimuth);
    }
    /** Calls profileAngle with measured arguments and propagates their standard deviations.
     * @param solarZenith measured solarZenith, value and standard deviation
     * @param solarAzimuth measured solarAzimuth, value and standard deviation
     * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult profileAngle(Measured solarZenith, Measured solarAzimuth, Measured surfaceAzimuth) {
        return Seams.run("profileAngle", Uncertain::profileAnglePropagate, solarZenith, solarAzimuth, surfaceAzimuth);
    }
    /** Calls maskingAngle with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param gcr measured gcr, value and standard deviation
     * @param slantHeight measured slantHeight, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult maskingAngle(Measured surfaceTilt, Measured gcr, Measured slantHeight) {
        return Seams.run("maskingAngle", Uncertain::maskingAnglePropagate, surfaceTilt, gcr, slantHeight);
    }
    /** Calls rowShadedFraction with measured arguments and propagates their standard deviations.
     * @param profileAngle measured profileAngle, value and standard deviation
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param gcr measured gcr, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult rowShadedFraction(Measured profileAngle, Measured surfaceTilt, Measured gcr) {
        return Seams.run("rowShadedFraction", Uncertain::rowShadedFractionPropagate, profileAngle, surfaceTilt, gcr);
    }
    /** Calls maskedSkyViewFactor with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param maskingAngle measured maskingAngle, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult maskedSkyViewFactor(Measured surfaceTilt, Measured maskingAngle) {
        return Seams.run("maskedSkyViewFactor", Uncertain::maskedSkyViewFactorPropagate, surfaceTilt, maskingAngle);
    }
    /** Calls schlickIam with measured arguments and propagates their standard deviations.
     * @param aoi measured aoi, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult schlickIam(Measured aoi) {
        return Seams.run("schlickIam", Uncertain::schlickIamPropagate, aoi);
    }
    /** Calls hourAngle with measured arguments and propagates their standard deviations.
     * @param hoursUt measured hoursUt, value and standard deviation
     * @param longitude measured longitude, value and standard deviation
     * @param equationOfTime measured equationOfTime, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult hourAngle(Measured hoursUt, Measured longitude, Measured equationOfTime) {
        return Seams.run("hourAngle", Uncertain::hourAnglePropagate, hoursUt, longitude, equationOfTime);
    }
    /** Calls sunsetHourAngle with measured arguments and propagates their standard deviations.
     * @param latitude measured latitude, value and standard deviation
     * @param declination measured declination, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult sunsetHourAngle(Measured latitude, Measured declination) {
        return Seams.run("sunsetHourAngle", Uncertain::sunsetHourAnglePropagate, latitude, declination);
    }
    /** Calls dailyExtraterrestrialHorizontal with measured arguments and propagates their standard deviations.
     * @param latitude measured latitude, value and standard deviation
     * @param declination measured declination, value and standard deviation
     * @param dniExtra measured dniExtra, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult dailyExtraterrestrialHorizontal(Measured latitude, Measured declination, Measured dniExtra) {
        return Seams.run("dailyExtraterrestrialHorizontal", Uncertain::dailyExtraterrestrialHorizontalPropagate, latitude, declination, dniExtra);
    }
    /** Calls reindlSkyDiffuse with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
     * @param solarZenith measured solarZenith, value and standard deviation
     * @param solarAzimuth measured solarAzimuth, value and standard deviation
     * @param dni measured dni, value and standard deviation
     * @param ghi measured ghi, value and standard deviation
     * @param dhi measured dhi, value and standard deviation
     * @param dniExtra measured dniExtra, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult reindlSkyDiffuse(Measured surfaceTilt, Measured surfaceAzimuth, Measured solarZenith, Measured solarAzimuth, Measured dni, Measured ghi, Measured dhi, Measured dniExtra) {
        return Seams.run("reindlSkyDiffuse", Uncertain::reindlSkyDiffusePropagate, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra);
    }
    /** Calls klucherSkyDiffuse with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param surfaceAzimuth measured surfaceAzimuth, value and standard deviation
     * @param solarZenith measured solarZenith, value and standard deviation
     * @param solarAzimuth measured solarAzimuth, value and standard deviation
     * @param ghi measured ghi, value and standard deviation
     * @param dhi measured dhi, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult klucherSkyDiffuse(Measured surfaceTilt, Measured surfaceAzimuth, Measured solarZenith, Measured solarAzimuth, Measured ghi, Measured dhi) {
        return Seams.run("klucherSkyDiffuse", Uncertain::klucherSkyDiffusePropagate, surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi);
    }
    /** Calls kingSkyDiffuse with measured arguments and propagates their standard deviations.
     * @param surfaceTilt measured surfaceTilt, value and standard deviation
     * @param solarZenith measured solarZenith, value and standard deviation
     * @param ghi measured ghi, value and standard deviation
     * @param dhi measured dhi, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult kingSkyDiffuse(Measured surfaceTilt, Measured solarZenith, Measured ghi, Measured dhi) {
        return Seams.run("kingSkyDiffuse", Uncertain::kingSkyDiffusePropagate, surfaceTilt, solarZenith, ghi, dhi);
    }
    /** Calls deltaT with measured arguments and propagates their standard deviations.
     * @param year measured year, value and standard deviation
     * @return the value of the plain call with its standard deviation, gradient and warnings
     * @throws SolarException if the native library rejects an input, or if a seam within 2 standard deviations makes the output unavailable
     */
    public static UncertainResult deltaT(Measured year) {
        return Seams.run("deltaT", Uncertain::deltaTPropagate, year);
    }
    /** Calls rm_solar_desoto_parameters.
     * @param s s; see the user page for units and ranges
     * @param tCell t_cell; see the user page for units and ranges
     * @param alphaSc alpha_sc; see the user page for units and ranges
     * @param aRef a_ref; see the user page for units and ranges
     * @param ilRef il_ref; see the user page for units and ranges
     * @param i0Ref i0_ref; see the user page for units and ranges
     * @param rshRef rsh_ref; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param egRef eg_ref; see the user page for units and ranges
     * @param degDt deg_dt; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static DesotoParameters desotoParameters(double s, double tCell, double alphaSc, double aRef, double ilRef, double i0Ref, double rshRef, double rs, double egRef, double degDt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_desoto_parameters", s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt, out, detail), detail);
            return new DesotoParameters(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32));
        }
    }
    /** Calls rm_solar_desoto_parameters_f32.
     * @param s s; see the user page for units and ranges
     * @param tCell t_cell; see the user page for units and ranges
     * @param alphaSc alpha_sc; see the user page for units and ranges
     * @param aRef a_ref; see the user page for units and ranges
     * @param ilRef il_ref; see the user page for units and ranges
     * @param i0Ref i0_ref; see the user page for units and ranges
     * @param rshRef rsh_ref; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param egRef eg_ref; see the user page for units and ranges
     * @param degDt deg_dt; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static DesotoParametersF32 desotoParameters(float s, float tCell, float alphaSc, float aRef, float ilRef, float i0Ref, float rshRef, float rs, float egRef, float degDt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_desoto_parameters_f32", s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt, out, detail), detail);
            return new DesotoParametersF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16));
        }
    }
    /** Calls rm_solar_current_at_voltage.
     * @param v v; see the user page for units and ranges
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double currentAtVoltage(double v, double il, double i0, double a, double rs, double rsh) {
        return Native.scalar("rm_solar_current_at_voltage", false, v, il, i0, a, rs, rsh).doubleValue();
    }
    /** Calls rm_solar_current_at_voltage_f32.
     * @param v v; see the user page for units and ranges
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float currentAtVoltage(float v, float il, float i0, float a, float rs, float rsh) {
        return Native.scalar("rm_solar_current_at_voltage_f32", true, v, il, i0, a, rs, rsh).floatValue();
    }
    /** Calls rm_solar_voltage_at_current.
     * @param i i; see the user page for units and ranges
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double voltageAtCurrent(double i, double il, double i0, double a, double rs, double rsh) {
        return Native.scalar("rm_solar_voltage_at_current", false, i, il, i0, a, rs, rsh).doubleValue();
    }
    /** Calls rm_solar_voltage_at_current_f32.
     * @param i i; see the user page for units and ranges
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float voltageAtCurrent(float i, float il, float i0, float a, float rs, float rsh) {
        return Native.scalar("rm_solar_voltage_at_current_f32", true, i, il, i0, a, rs, rsh).floatValue();
    }
    /** Calls rm_solar_open_circuit_voltage.
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double openCircuitVoltage(double il, double i0, double a, double rs, double rsh) {
        return Native.scalar("rm_solar_open_circuit_voltage", false, il, i0, a, rs, rsh).doubleValue();
    }
    /** Calls rm_solar_open_circuit_voltage_f32.
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float openCircuitVoltage(float il, float i0, float a, float rs, float rsh) {
        return Native.scalar("rm_solar_open_circuit_voltage_f32", true, il, i0, a, rs, rsh).floatValue();
    }
    /** Calls rm_solar_short_circuit_current.
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double shortCircuitCurrent(double il, double i0, double a, double rs, double rsh) {
        return Native.scalar("rm_solar_short_circuit_current", false, il, i0, a, rs, rsh).doubleValue();
    }
    /** Calls rm_solar_short_circuit_current_f32.
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float shortCircuitCurrent(float il, float i0, float a, float rs, float rsh) {
        return Native.scalar("rm_solar_short_circuit_current_f32", true, il, i0, a, rs, rsh).floatValue();
    }
    /** Calls rm_solar_max_power_point.
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static MaxPowerPoint maxPowerPoint(double il, double i0, double a, double rs, double rsh) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(48, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_max_power_point", il, i0, a, rs, rsh, out, detail), detail);
            return new MaxPowerPoint(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16), out.get(JAVA_DOUBLE, 24), out.get(JAVA_DOUBLE, 32), out.get(JAVA_DOUBLE, 40));
        }
    }
    /** Calls rm_solar_max_power_point_f32.
     * @param il il; see the user page for units and ranges
     * @param i0 i0; see the user page for units and ranges
     * @param a a; see the user page for units and ranges
     * @param rs rs; see the user page for units and ranges
     * @param rsh rsh; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static MaxPowerPointF32 maxPowerPoint(float il, float i0, float a, float rs, float rsh) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_max_power_point_f32", il, i0, a, rs, rsh, out, detail), detail);
            return new MaxPowerPointF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8), out.get(JAVA_FLOAT, 12), out.get(JAVA_FLOAT, 16), out.get(JAVA_FLOAT, 20));
        }
    }
}
