#include "ricemath_solar.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static unsigned checks;
static int failed;
static void check(int good, const char *name) {
    ++checks;
    if (!good) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define OFFSET(type, field, n, width) CHECK(offsetof(type, field) == (size_t)(n) * (width))
#define LAYOUT(type, width, count) CHECK(sizeof(type) == (size_t)(width) * (count))
#define CALL(name, ...) (CHECK(rm_solar_##name(__VA_ARGS__, &out, NULL) == 0), CHECK(isfinite(out)))
#define BOTH(T, suffix, C, eps) do { \
    T out = (T)0; C c = {(T)0, (T)0, (T)0}; \
    LAYOUT(C, sizeof(T), 3); OFFSET(C, ghi, 0, sizeof(T)); \
    OFFSET(C, dni, 1, sizeof(T)); OFFSET(C, dhi, 2, sizeof(T)); \
    CALL(cos_angle_of_incidence##suffix, (T)0, (T)180, (T)0, (T)0); \
    CALL(relative_air_mass##suffix, (T)0); CALL(absolute_air_mass##suffix, (T)1, (T)101325); \
    CALL(extraterrestrial_irradiance##suffix, (T)1, (T)1361); CALL(haurwitz_ghi##suffix, (T)0); \
    CHECK(rm_solar_ineichen_perez##suffix((T)0, (T)0.9997119918558381, (T)1, (T)0, (T)1367, &c, NULL) == 0); \
    CHECK(isfinite(c.ghi) && isfinite(c.dni) && isfinite(c.dhi)); \
    CALL(clearness_index##suffix, (T)0, (T)0, (T)1367); CALL(erbs_diffuse_fraction##suffix, (T)0); CALL(airmass_kasten1966##suffix, (T)0); CALL(disc_kn##suffix, (T)0, (T)1); CALL(disc##suffix, (T)0, (T)0, (T)1367, (T)1); \
    CHECK(rm_solar_erbs##suffix((T)10, (T)0, (T)1367, &c, NULL) == 0); \
    CHECK(isfinite(c.ghi) && isfinite(c.dni) && isfinite(c.dhi)); \
    CALL(isotropic_sky_diffuse##suffix, (T)0, (T)0); CALL(ground_diffuse##suffix, (T)0, (T)0, (T)0.2); \
    CALL(beam_component##suffix, (T)0, (T)180, (T)0, (T)90, (T)0); \
    CALL(hay_davies_sky_diffuse##suffix, (T)0, (T)180, (T)10, (T)120, (T)0, (T)100, (T)1367); \
    CALL(ashrae_iam##suffix, (T)0, (T)0.05); CALL(martin_ruiz_iam##suffix, (T)0, (T)0.16); \
    CALL(physical_iam##suffix, (T)0, (T)1.526, (T)4, (T)0.002); \
    CALL(sandia_module_temperature##suffix, (T)0, (T)-20, (T)0, (T)-3.47, (T)-0.0594); \
    CALL(sandia_cell_temperature##suffix, (T)0, (T)-20, (T)0, (T)-3.56, (T)-0.075, (T)3); \
    CALL(faiman_temperature##suffix, (T)0, (T)-20, (T)0, (T)25, (T)6.84); \
    CALL(pvsyst_temperature##suffix, (T)0, (T)-20, (T)0, (T)29, (T)0, (T)0.1, (T)0.9); \
    CHECK(rm_solar_cos_angle_of_incidence##suffix((T)0, (T)180, (T)60, (T)90, &out, NULL) == 0); \
    CHECK(fabs((double)out - 0.5) <= (eps)); \
    CHECK(rm_solar_haurwitz_ghi##suffix((T)90, &out, NULL) == 0); CHECK(out == (T)0); \
    CHECK(rm_solar_absolute_air_mass##suffix((T)2, (T)101325, &out, NULL) == 0); CHECK(out == (T)2); \
    CHECK(rm_solar_ineichen_perez##suffix((T)90, (T)1, (T)3, (T)0, (T)1361, &c, NULL) == 0); \
    CHECK(c.ghi == (T)0 && c.dni == (T)0 && c.dhi == (T)0); \
    CALL(ross_temperature##suffix, (T)0.0, (T)-40.0, (T)45.0); \
    CALL(noct_simple_temperature##suffix, (T)0.0, (T)-40.0, (T)45.0, (T)0.1, (T)0.9); \
    CALL(generic_linear_temperature##suffix, (T)0.0, (T)-40.0, (T)0.0, (T)20.0, (T)0.5, (T)0.1, (T)0.6); \
    CALL(boland_diffuse_fraction##suffix, (T)0.0, (T)6.63, (T)0.8114630467571644); \
    CHECK(rm_solar_boland##suffix((T)0.0, (T)0.0, (T)1361.0, (T)6.63, (T)0.8114630467571644, &c, NULL) == 0); \
    CALL(orgill_hollands_diffuse_fraction##suffix, (T)0.0); \
    CHECK(rm_solar_orgill_hollands##suffix((T)0.0, (T)0.0, (T)1361.0, &c, NULL) == 0); \
    CALL(closure_dni##suffix, (T)500.0, (T)100.0, (T)0.0); \
    CALL(closure_ghi##suffix, (T)500.0, (T)100.0, (T)0.0); \
    CALL(closure_dhi##suffix, (T)500.0, (T)100.0, (T)0.0); \
    CALL(clearsky_index##suffix, (T)500.0, (T)1000.0, (T)2.0); \
    CALL(tracker_ideal_rotation##suffix, (T)12.0, (T)45.0, (T)0.0, (T)180.0); \
    CALL(tracker_rotation##suffix, (T)12.0, (T)45.0, (T)0.0, (T)180.0, (T)45.0, (T)0.3, (int32_t)0.0); \
    CALL(profile_angle##suffix, (T)0.0, (T)180.0, (T)180.0); \
    CALL(masking_angle##suffix, (T)0.0, (T)1.0, (T)0.0); \
    CALL(row_shaded_fraction##suffix, (T)5.0, (T)45.0, (T)0.5); \
    CALL(masked_sky_view_factor##suffix, (T)0.0, (T)0.0); \
    CALL(schlick_iam##suffix, (T)30); \
    CALL(hour_angle##suffix, (T)12, (T)0, (T)0); \
    CALL(sunset_hour_angle##suffix, (T)30, (T)10); \
    CALL(daily_extraterrestrial_horizontal##suffix, (T)30, (T)10, (T)1361); \
    CALL(reindl_sky_diffuse##suffix, (T)30, (T)180, (T)40, (T)180, (T)800, (T)700, (T)100, (T)1361); \
    CALL(klucher_sky_diffuse##suffix, (T)30, (T)180, (T)40, (T)180, (T)700, (T)100); \
    CALL(king_sky_diffuse##suffix, (T)30, (T)40, (T)700, (T)100); \
    { const T b[6] = {(T)1, (T)0, (T)0, (T)0, (T)0, (T)0}; \
      const T angles[2] = {(T)0, (T)90}; const T values[2] = {(T)1, (T)0}; \
      CALL(sapm_iam##suffix, (T)30, b); \
      CALL(table_iam##suffix, (T)30, angles, 2U, values, 2U); } \
    out = (T)42; CHECK(rm_solar_relative_air_mass##suffix((T)NAN, &out, NULL) == 257); CHECK(out == (T)42); \
    CHECK(rm_solar_relative_air_mass##suffix((T)90.5, &out, NULL) == 2); \
    CHECK(rm_solar_hay_davies_sky_diffuse##suffix((T)30, (T)180, (T)40, (T)180, (T)800, (T)120, (T)1361, NULL, NULL) == 2051); \
} while (0)
static void layouts(void) {
    LAYOUT(rm_solar_site, 8, 6);
    OFFSET(rm_solar_site, latitude, 0, 8); OFFSET(rm_solar_site, longitude, 1, 8);
    OFFSET(rm_solar_site, elevation, 2, 8); OFFSET(rm_solar_site, pressure, 3, 8);
    OFFSET(rm_solar_site, temperature, 4, 8); OFFSET(rm_solar_site, atmospheric_refraction, 5, 8);
    LAYOUT(rm_solar_geocentric, 8, 11);
    OFFSET(rm_solar_geocentric, heliocentric_longitude, 0, 8); OFFSET(rm_solar_geocentric, heliocentric_latitude, 1, 8);
    OFFSET(rm_solar_geocentric, radius_vector, 2, 8); OFFSET(rm_solar_geocentric, nutation_longitude, 3, 8);
    OFFSET(rm_solar_geocentric, nutation_obliquity, 4, 8); OFFSET(rm_solar_geocentric, true_obliquity, 5, 8);
    OFFSET(rm_solar_geocentric, apparent_longitude, 6, 8); OFFSET(rm_solar_geocentric, apparent_sidereal_time, 7, 8);
    OFFSET(rm_solar_geocentric, right_ascension, 8, 8); OFFSET(rm_solar_geocentric, declination, 9, 8);
    OFFSET(rm_solar_geocentric, equation_of_time, 10, 8);
    LAYOUT(rm_solar_topocentric, 8, 7);
    OFFSET(rm_solar_topocentric, hour_angle, 0, 8); OFFSET(rm_solar_topocentric, right_ascension, 1, 8);
    OFFSET(rm_solar_topocentric, declination, 2, 8); OFFSET(rm_solar_topocentric, elevation_uncorrected, 3, 8);
    OFFSET(rm_solar_topocentric, elevation, 4, 8); OFFSET(rm_solar_topocentric, zenith, 5, 8);
    OFFSET(rm_solar_topocentric, azimuth, 6, 8);
}
static void position(void) {
    rm_solar_site site = {39.742476, -105.1786, 1830.14, 820, 11, 0.5667};
    rm_solar_geocentric g = {0};
    rm_solar_topocentric p = {0};
    rm_solar_topocentric t = {0};
    double jd = 0;
    rm_solar_sun_times events = {0};
    rm_solar_analytic_position analytic = {0};
    rm_solar_analytic_position_f32 analytic_f32 = {0};
    CHECK(rm_solar_sun_rise_transit_set(2452930.5, 67, &site, &events, NULL) == 0);
    CHECK(isfinite(events.transit) && isfinite(events.sunrise) && isfinite(events.sunset));
    CHECK(rm_solar_analytic_sun_position(30, 10, 0, &analytic, NULL) == 0);
    CHECK(isfinite(analytic.zenith) && isfinite(analytic.azimuth));
    CHECK(rm_solar_analytic_sun_position_f32(30, 10, 0, &analytic_f32, NULL) == 0);
    CHECK(isfinite(analytic_f32.zenith) && isfinite(analytic_f32.azimuth));
    CHECK(rm_solar_julian_day(2000, 1, 1.5, &jd, NULL) == 0); CHECK(jd == 2451545.0);
    CHECK(rm_solar_unix_to_julian_day(0, &jd, NULL) == 0); CHECK(jd == 2440587.5);
    CHECK(rm_solar_julian_day(2003, 10, 17 + 70230 / 86400.0, &jd, NULL) == 0);
    CHECK(rm_solar_solar_position(jd, 67, &site, &p, NULL) == 0);
    CHECK(fabs(p.zenith - 50.11162) <= 1e-5); CHECK(fabs(p.azimuth - 194.34024) <= 1e-5);
    CHECK(rm_solar_spa_geocentric(jd, 67, &g, NULL) == 0);
    CHECK(rm_solar_spa_topocentric(&g, &site, &t, NULL) == 0); CHECK(memcmp((const unsigned char *)&p, (const unsigned char *)&t, sizeof(p)) == 0);
    site.latitude = NAN; CHECK(rm_solar_solar_position(jd, 67, &site, &p, NULL) == 769);
}
static void details(void) {
    rm_solar_error_detail d;
    rm_solar_site site = {39.742476, -105.1786, 1830.14, 820, 11, 0.5667};
    rm_solar_topocentric t = {0};
    double out = 0;
    memset(&d, 0, sizeof(d));
    CHECK(sizeof(d) == 208); CHECK(offsetof(rm_solar_error_detail, code) == 0); CHECK(offsetof(rm_solar_error_detail, set) == 4);
    CHECK(offsetof(rm_solar_error_detail, expected) == 8); CHECK(offsetof(rm_solar_error_detail, found) == 16);
    CHECK(offsetof(rm_solar_error_detail, index) == 24); CHECK(offsetof(rm_solar_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_solar_error_detail, found_value) == 40); CHECK(offsetof(rm_solar_error_detail, field) == 48);
    CHECK(offsetof(rm_solar_error_detail, reason) == 80);
    CHECK(rm_solar_relative_air_mass(NAN, &out, &d) == 257);
    CHECK(strcmp(d.field, "zenith") == 0); CHECK(d.reason[0] != '\0'); CHECK(d.set == 0);
    site.latitude = NAN;
    CHECK(rm_solar_solar_position(2452930.3128472222, 67, &site, &t, &d) == 769); CHECK(strcmp(d.field, "latitude") == 0);
    CHECK(rm_solar_relative_air_mass(1, &out, &d) == 0);
    CHECK(d.code == 0 && d.set == 0 && d.field[0] == '\0' && d.reason[0] == '\0' && d.expected == 0 && d.found == 0 && d.index == 0);
}
int main(void) {
    static const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    layouts(); position(); details();
    { rm_solar_surface_orientation v = {0}; rm_solar_surface_orientation_f32 w = {0};
      CHECK(rm_solar_tracker_surface(30, 0, 180, &v, NULL) == 0);
      CHECK(isfinite(v.surface_tilt) && isfinite(v.surface_azimuth));
      CHECK(rm_solar_tracker_surface_f32(30, 0, 180, &w, NULL) == 0);
      CHECK(isfinite(w.surface_tilt) && isfinite(w.surface_azimuth)); }

    BOTH(double, , rm_solar_components, 1e-15);
    BOTH(float, _f32, rm_solar_components_f32, 1e-6);
    CHECK(rm_solar_error_kind(257) == 1);
    CHECK(strcmp(rm_solar_error_kind_name(257), "invalid_input") == 0);
    for (int32_t i = 0; i <= 5; ++i) { CHECK(strcmp(rm_solar_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_solar_error_kind_name(99), "unknown") == 0); CHECK(rm_solar_version()[0] != '\0');
    printf("%u checks\n", checks);
    return failed;
}
