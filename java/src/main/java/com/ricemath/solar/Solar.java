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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_julian_day", year, month, day, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_unix_to_julian_day.
     * @param seconds seconds; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double unixToJulianDay(double seconds) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_unix_to_julian_day", seconds, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_cos_angle_of_incidence", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_cos_angle_of_incidence_f32", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_relative_air_mass.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double relativeAirMass(double zenith) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_relative_air_mass", zenith, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_relative_air_mass_f32.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float relativeAirMass(float zenith) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_relative_air_mass_f32", zenith, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_absolute_air_mass.
     * @param relativeAirMass relative air mass; see the user page for units and ranges
     * @param pressure pressure; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double absoluteAirMass(double relativeAirMass, double pressure) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_absolute_air_mass", relativeAirMass, pressure, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_absolute_air_mass_f32.
     * @param relativeAirMass relative air mass; see the user page for units and ranges
     * @param pressure pressure; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float absoluteAirMass(float relativeAirMass, float pressure) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_absolute_air_mass_f32", relativeAirMass, pressure, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_extraterrestrial_irradiance.
     * @param dayOfYear day of year; see the user page for units and ranges
     * @param solarConstant solar constant; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double extraterrestrialIrradiance(double dayOfYear, double solarConstant) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_extraterrestrial_irradiance", dayOfYear, solarConstant, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_extraterrestrial_irradiance_f32.
     * @param dayOfYear day of year; see the user page for units and ranges
     * @param solarConstant solar constant; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float extraterrestrialIrradiance(float dayOfYear, float solarConstant) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_extraterrestrial_irradiance_f32", dayOfYear, solarConstant, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_haurwitz_ghi.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double haurwitzGhi(double zenith) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_haurwitz_ghi", zenith, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_haurwitz_ghi_f32.
     * @param zenith zenith; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float haurwitzGhi(float zenith) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_haurwitz_ghi_f32", zenith, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_clearness_index", ghi, zenith, dniExtra, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_clearness_index_f32", ghi, zenith, dniExtra, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_erbs_diffuse_fraction.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double erbsDiffuseFraction(double clearnessIndex) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_erbs_diffuse_fraction", clearnessIndex, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_erbs_diffuse_fraction_f32.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float erbsDiffuseFraction(float clearnessIndex) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_erbs_diffuse_fraction_f32", clearnessIndex, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_isotropic_sky_diffuse", surfaceTilt, dhi, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_isotropic_sky_diffuse_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param dhi dhi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float isotropicSkyDiffuse(float surfaceTilt, float dhi) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_isotropic_sky_diffuse_f32", surfaceTilt, dhi, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_ground_diffuse", surfaceTilt, ghi, albedo, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_ground_diffuse_f32", surfaceTilt, ghi, albedo, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_beam_component", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_beam_component_f32", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_hay_davies_sky_diffuse", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_hay_davies_sky_diffuse_f32", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_ashrae_iam.
     * @param aoi aoi; see the user page for units and ranges
     * @param b0 b0; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double ashraeIam(double aoi, double b0) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_ashrae_iam", aoi, b0, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_ashrae_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     * @param b0 b0; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float ashraeIam(float aoi, float b0) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_ashrae_iam_f32", aoi, b0, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_martin_ruiz_iam.
     * @param aoi aoi; see the user page for units and ranges
     * @param aR a r; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double martinRuizIam(double aoi, double aR) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_martin_ruiz_iam", aoi, aR, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_martin_ruiz_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     * @param aR a r; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float martinRuizIam(float aoi, float aR) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_martin_ruiz_iam_f32", aoi, aR, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_physical_iam", aoi, n, extinction, thickness, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_physical_iam_f32", aoi, n, extinction, thickness, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sandia_module_temperature", poaGlobal, tempAir, windSpeed, a, b, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sandia_module_temperature_f32", poaGlobal, tempAir, windSpeed, a, b, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sandia_cell_temperature", poaGlobal, tempAir, windSpeed, a, b, deltaT, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sandia_cell_temperature_f32", poaGlobal, tempAir, windSpeed, a, b, deltaT, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_faiman_temperature", poaGlobal, tempAir, windSpeed, u0, u1, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_faiman_temperature_f32", poaGlobal, tempAir, windSpeed, u0, u1, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_pvsyst_temperature", poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_pvsyst_temperature_f32", poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_ross_temperature", poaGlobal, tempAir, noct, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_ross_temperature_f32", poaGlobal, tempAir, noct, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_noct_simple_temperature", poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_noct_simple_temperature_f32", poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_generic_linear_temperature", poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_generic_linear_temperature_f32", poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_boland_diffuse_fraction", clearnessIndex, a, b, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_boland_diffuse_fraction_f32", clearnessIndex, a, b, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_orgill_hollands_diffuse_fraction", clearnessIndex, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_orgill_hollands_diffuse_fraction_f32.
     * @param clearnessIndex clearness index; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float orgillHollandsDiffuseFraction(float clearnessIndex) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_orgill_hollands_diffuse_fraction_f32", clearnessIndex, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_closure_dni", ghi, dhi, zenith, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_closure_dni_f32", ghi, dhi, zenith, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_closure_ghi", dni, dhi, zenith, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_closure_ghi_f32", dni, dhi, zenith, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_closure_dhi", ghi, dni, zenith, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_closure_dhi_f32", ghi, dni, zenith, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_clearsky_index", ghi, clearskyGhi, maxIndex, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_clearsky_index_f32", ghi, clearskyGhi, maxIndex, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_tracker_ideal_rotation", solarZenith, solarAzimuth, axisTilt, axisAzimuth, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_tracker_ideal_rotation_f32", solarZenith, solarAzimuth, axisTilt, axisAzimuth, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_profile_angle", solarZenith, solarAzimuth, surfaceAzimuth, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_profile_angle_f32", solarZenith, solarAzimuth, surfaceAzimuth, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_masking_angle", surfaceTilt, gcr, slantHeight, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_masking_angle_f32", surfaceTilt, gcr, slantHeight, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_row_shaded_fraction", profileAngle, surfaceTilt, gcr, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_row_shaded_fraction_f32", profileAngle, surfaceTilt, gcr, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_masked_sky_view_factor.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param maskingAngle masking angle; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double maskedSkyViewFactor(double surfaceTilt, double maskingAngle) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_masked_sky_view_factor", surfaceTilt, maskingAngle, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_masked_sky_view_factor_f32.
     * @param surfaceTilt surface tilt; see the user page for units and ranges
     * @param maskingAngle masking angle; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float maskedSkyViewFactor(float surfaceTilt, float maskingAngle) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_masked_sky_view_factor_f32", surfaceTilt, maskingAngle, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_tracker_rotation", solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, backtrack, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_tracker_rotation_f32", solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, backtrack, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_schlick_iam", aoi, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_schlick_iam_f32.
     * @param aoi aoi; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float schlickIam(float aoi) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_schlick_iam_f32", aoi, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_hour_angle", hoursUt, longitude, equationOfTime, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_hour_angle_f32", hoursUt, longitude, equationOfTime, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls rm_solar_sunset_hour_angle.
     * @param latitude latitude; see the user page for units and ranges
     * @param declination declination; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static double sunsetHourAngle(double latitude, double declination) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sunset_hour_angle", latitude, declination, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls rm_solar_sunset_hour_angle_f32.
     * @param latitude latitude; see the user page for units and ranges
     * @param declination declination; see the user page for units and ranges
     *
     * @return the calculated value, copied into Java memory
     * @throws SolarException if the native library rejects an input or cannot produce a value
     */
    public static float sunsetHourAngle(float latitude, float declination) {
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_sunset_hour_angle_f32", latitude, declination, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_daily_extraterrestrial_horizontal", latitude, declination, dniExtra, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_daily_extraterrestrial_horizontal_f32", latitude, declination, dniExtra, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_reindl_sky_diffuse", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_reindl_sky_diffuse_f32", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_klucher_sky_diffuse", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_klucher_sky_diffuse_f32", surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_king_sky_diffuse", surfaceTilt, solarZenith, ghi, dhi, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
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
        try (Arena arena = Arena.ofConfined()) {

            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Native.check(Native.call("rm_solar_king_sky_diffuse_f32", surfaceTilt, solarZenith, ghi, dhi, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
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
    /** Return the native library version.
     * @return version string */
    public static String version() { return Native.text("rm_solar_version"); }
}
