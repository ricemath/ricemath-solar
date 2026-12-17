#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_solar.h"

static double num(SEXP x, const char *what) {
  if ((TYPEOF(x) != REALSXP && TYPEOF(x) != INTSXP) || XLENGTH(x) != 1) Rf_error("%s must be one number", what);
  return Rf_asReal(x);
}
static const double *vec(SEXP x, R_xlen_t n, const char *what) {
  if (TYPEOF(x) != REALSXP || (n > 0 && XLENGTH(x) != n) || XLENGTH(x) < 1) Rf_error("%s must be a numeric vector of the right length", what);
  return REAL(x);
}
static void check(int32_t status, const rm_solar_error_detail *d) {
  if (status == 0) return;
  Rf_error("ricemathsolar %s: %s%s%s (status %d)", rm_solar_error_kind_name(status),
           d->field[0] ? d->field : "input", d->reason[0] ? ": " : "", d->reason, (int)status);
}
static SEXP named(const double *v, const char *const *names, int n) {
  SEXP r = PROTECT(Rf_allocVector(REALSXP, n)); SEXP nm = PROTECT(Rf_allocVector(STRSXP, n));
  for (int i = 0; i < n; i++) { REAL(r)[i] = v[i]; SET_STRING_ELT(nm, i, Rf_mkChar(names[i])); }
  Rf_setAttrib(r, R_NamesSymbol, nm); UNPROTECT(2); return r;
}
SEXP C_version(void) { return Rf_mkString(rm_solar_version()); }

SEXP C_julian_day(SEXP year, SEXP month, SEXP day) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_julian_day((int32_t)num(year, "year"), (uint32_t)num(month, "month"), num(day, "day"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_unix_to_julian_day(SEXP seconds) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_unix_to_julian_day(num(seconds, "seconds"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_spa_geocentric(SEXP jd, SEXP delta_t) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_geocentric o;
  memset(&o, 0, sizeof o);
  check(rm_solar_spa_geocentric(num(jd, "jd"), num(delta_t, "delta_t"), &o, &d), &d);
  static const char *const names[] = {"heliocentric_longitude", "heliocentric_latitude", "radius_vector", "nutation_longitude", "nutation_obliquity", "true_obliquity", "apparent_longitude", "apparent_sidereal_time", "right_ascension", "declination", "equation_of_time"};
  return named((const double *)&o, names, 11);
}

SEXP C_spa_topocentric(SEXP geocentric, SEXP site) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_topocentric o;
  memset(&o, 0, sizeof o);
  check(rm_solar_spa_topocentric((const rm_solar_geocentric *)vec(geocentric, 11, "geocentric"), (const rm_solar_site *)vec(site, 6, "site"), &o, &d), &d);
  static const char *const names[] = {"hour_angle", "right_ascension", "declination", "elevation_uncorrected", "elevation", "zenith", "azimuth"};
  return named((const double *)&o, names, 7);
}

SEXP C_solar_position(SEXP jd, SEXP delta_t, SEXP site) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_topocentric o;
  memset(&o, 0, sizeof o);
  check(rm_solar_solar_position(num(jd, "jd"), num(delta_t, "delta_t"), (const rm_solar_site *)vec(site, 6, "site"), &o, &d), &d);
  static const char *const names[] = {"hour_angle", "right_ascension", "declination", "elevation_uncorrected", "elevation", "zenith", "azimuth"};
  return named((const double *)&o, names, 7);
}

SEXP C_cos_angle_of_incidence(SEXP surface_tilt, SEXP surface_azimuth, SEXP solar_zenith, SEXP solar_azimuth) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_cos_angle_of_incidence(num(surface_tilt, "surface_tilt"), num(surface_azimuth, "surface_azimuth"), num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_relative_air_mass(SEXP zenith) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_relative_air_mass(num(zenith, "zenith"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_absolute_air_mass(SEXP relative_air_mass, SEXP pressure) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_absolute_air_mass(num(relative_air_mass, "relative_air_mass"), num(pressure, "pressure"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_extraterrestrial_irradiance(SEXP day_of_year, SEXP solar_constant) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_extraterrestrial_irradiance(num(day_of_year, "day_of_year"), num(solar_constant, "solar_constant"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_haurwitz_ghi(SEXP zenith) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_haurwitz_ghi(num(zenith, "zenith"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_ineichen_perez(SEXP zenith, SEXP air_mass, SEXP linke_turbidity, SEXP altitude, SEXP dni_extra) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_components o;
  memset(&o, 0, sizeof o);
  check(rm_solar_ineichen_perez(num(zenith, "zenith"), num(air_mass, "air_mass"), num(linke_turbidity, "linke_turbidity"), num(altitude, "altitude"), num(dni_extra, "dni_extra"), &o, &d), &d);
  static const char *const names[] = {"ghi", "dni", "dhi"};
  return named((const double *)&o, names, 3);
}

SEXP C_clearness_index(SEXP ghi, SEXP zenith, SEXP dni_extra) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_clearness_index(num(ghi, "ghi"), num(zenith, "zenith"), num(dni_extra, "dni_extra"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_erbs_diffuse_fraction(SEXP clearness_index) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_erbs_diffuse_fraction(num(clearness_index, "clearness_index"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_erbs(SEXP ghi, SEXP zenith, SEXP dni_extra) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_components o;
  memset(&o, 0, sizeof o);
  check(rm_solar_erbs(num(ghi, "ghi"), num(zenith, "zenith"), num(dni_extra, "dni_extra"), &o, &d), &d);
  static const char *const names[] = {"ghi", "dni", "dhi"};
  return named((const double *)&o, names, 3);
}

SEXP C_isotropic_sky_diffuse(SEXP surface_tilt, SEXP dhi) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_isotropic_sky_diffuse(num(surface_tilt, "surface_tilt"), num(dhi, "dhi"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_ground_diffuse(SEXP surface_tilt, SEXP ghi, SEXP albedo) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_ground_diffuse(num(surface_tilt, "surface_tilt"), num(ghi, "ghi"), num(albedo, "albedo"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_beam_component(SEXP surface_tilt, SEXP surface_azimuth, SEXP solar_zenith, SEXP solar_azimuth, SEXP dni) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_beam_component(num(surface_tilt, "surface_tilt"), num(surface_azimuth, "surface_azimuth"), num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(dni, "dni"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_hay_davies_sky_diffuse(SEXP surface_tilt, SEXP surface_azimuth, SEXP solar_zenith, SEXP solar_azimuth, SEXP dni, SEXP dhi, SEXP dni_extra) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_hay_davies_sky_diffuse(num(surface_tilt, "surface_tilt"), num(surface_azimuth, "surface_azimuth"), num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(dni, "dni"), num(dhi, "dhi"), num(dni_extra, "dni_extra"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_ashrae_iam(SEXP aoi, SEXP b0) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_ashrae_iam(num(aoi, "aoi"), num(b0, "b0"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_martin_ruiz_iam(SEXP aoi, SEXP a_r) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_martin_ruiz_iam(num(aoi, "aoi"), num(a_r, "a_r"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_physical_iam(SEXP aoi, SEXP n, SEXP extinction, SEXP thickness) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_physical_iam(num(aoi, "aoi"), num(n, "n"), num(extinction, "extinction"), num(thickness, "thickness"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_sandia_module_temperature(SEXP poa_global, SEXP temp_air, SEXP wind_speed, SEXP a, SEXP b) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_sandia_module_temperature(num(poa_global, "poa_global"), num(temp_air, "temp_air"), num(wind_speed, "wind_speed"), num(a, "a"), num(b, "b"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_sandia_cell_temperature(SEXP poa_global, SEXP temp_air, SEXP wind_speed, SEXP a, SEXP b, SEXP delta_t) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_sandia_cell_temperature(num(poa_global, "poa_global"), num(temp_air, "temp_air"), num(wind_speed, "wind_speed"), num(a, "a"), num(b, "b"), num(delta_t, "delta_t"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_faiman_temperature(SEXP poa_global, SEXP temp_air, SEXP wind_speed, SEXP u0, SEXP u1) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_faiman_temperature(num(poa_global, "poa_global"), num(temp_air, "temp_air"), num(wind_speed, "wind_speed"), num(u0, "u0"), num(u1, "u1"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_pvsyst_temperature(SEXP poa_global, SEXP temp_air, SEXP wind_speed, SEXP u_c, SEXP u_v, SEXP module_efficiency, SEXP alpha_absorption) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_pvsyst_temperature(num(poa_global, "poa_global"), num(temp_air, "temp_air"), num(wind_speed, "wind_speed"), num(u_c, "u_c"), num(u_v, "u_v"), num(module_efficiency, "module_efficiency"), num(alpha_absorption, "alpha_absorption"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_ross_temperature(SEXP poa_global, SEXP temp_air, SEXP noct) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_ross_temperature(num(poa_global, "poa_global"), num(temp_air, "temp_air"), num(noct, "noct"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_noct_simple_temperature(SEXP poa_global, SEXP temp_air, SEXP noct, SEXP module_efficiency, SEXP transmittance_absorptance) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_noct_simple_temperature(num(poa_global, "poa_global"), num(temp_air, "temp_air"), num(noct, "noct"), num(module_efficiency, "module_efficiency"), num(transmittance_absorptance, "transmittance_absorptance"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_generic_linear_temperature(SEXP poa_global, SEXP temp_air, SEXP wind_speed, SEXP u_const, SEXP du_wind, SEXP module_efficiency, SEXP absorptance) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_generic_linear_temperature(num(poa_global, "poa_global"), num(temp_air, "temp_air"), num(wind_speed, "wind_speed"), num(u_const, "u_const"), num(du_wind, "du_wind"), num(module_efficiency, "module_efficiency"), num(absorptance, "absorptance"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_boland_diffuse_fraction(SEXP clearness_index, SEXP a, SEXP b) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_boland_diffuse_fraction(num(clearness_index, "clearness_index"), num(a, "a"), num(b, "b"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_boland(SEXP ghi, SEXP zenith, SEXP dni_extra, SEXP a, SEXP b) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_components o;
  memset(&o, 0, sizeof o);
  check(rm_solar_boland(num(ghi, "ghi"), num(zenith, "zenith"), num(dni_extra, "dni_extra"), num(a, "a"), num(b, "b"), &o, &d), &d);
  static const char *const names[] = {"ghi", "dni", "dhi"};
  return named((const double *)&o, names, 3);
}

SEXP C_orgill_hollands_diffuse_fraction(SEXP clearness_index) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_orgill_hollands_diffuse_fraction(num(clearness_index, "clearness_index"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_orgill_hollands(SEXP ghi, SEXP zenith, SEXP dni_extra) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_components o;
  memset(&o, 0, sizeof o);
  check(rm_solar_orgill_hollands(num(ghi, "ghi"), num(zenith, "zenith"), num(dni_extra, "dni_extra"), &o, &d), &d);
  static const char *const names[] = {"ghi", "dni", "dhi"};
  return named((const double *)&o, names, 3);
}

SEXP C_closure_dni(SEXP ghi, SEXP dhi, SEXP zenith) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_closure_dni(num(ghi, "ghi"), num(dhi, "dhi"), num(zenith, "zenith"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_closure_ghi(SEXP dni, SEXP dhi, SEXP zenith) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_closure_ghi(num(dni, "dni"), num(dhi, "dhi"), num(zenith, "zenith"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_closure_dhi(SEXP ghi, SEXP dni, SEXP zenith) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_closure_dhi(num(ghi, "ghi"), num(dni, "dni"), num(zenith, "zenith"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_clearsky_index(SEXP ghi, SEXP clearsky_ghi, SEXP max_index) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_clearsky_index(num(ghi, "ghi"), num(clearsky_ghi, "clearsky_ghi"), num(max_index, "max_index"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_tracker_ideal_rotation(SEXP solar_zenith, SEXP solar_azimuth, SEXP axis_tilt, SEXP axis_azimuth) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_tracker_ideal_rotation(num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(axis_tilt, "axis_tilt"), num(axis_azimuth, "axis_azimuth"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_profile_angle(SEXP solar_zenith, SEXP solar_azimuth, SEXP surface_azimuth) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_profile_angle(num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(surface_azimuth, "surface_azimuth"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_masking_angle(SEXP surface_tilt, SEXP gcr, SEXP slant_height) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_masking_angle(num(surface_tilt, "surface_tilt"), num(gcr, "gcr"), num(slant_height, "slant_height"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_row_shaded_fraction(SEXP profile_angle, SEXP surface_tilt, SEXP gcr) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_row_shaded_fraction(num(profile_angle, "profile_angle"), num(surface_tilt, "surface_tilt"), num(gcr, "gcr"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_masked_sky_view_factor(SEXP surface_tilt, SEXP masking_angle) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_masked_sky_view_factor(num(surface_tilt, "surface_tilt"), num(masking_angle, "masking_angle"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_tracker_rotation(SEXP solar_zenith, SEXP solar_azimuth, SEXP axis_tilt, SEXP axis_azimuth, SEXP max_angle, SEXP gcr, SEXP backtrack) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_tracker_rotation(num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(axis_tilt, "axis_tilt"), num(axis_azimuth, "axis_azimuth"), num(max_angle, "max_angle"), num(gcr, "gcr"), (int32_t)num(backtrack, "backtrack"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_tracker_surface(SEXP rotation, SEXP axis_tilt, SEXP axis_azimuth) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_surface_orientation o;
  memset(&o, 0, sizeof o);
  check(rm_solar_tracker_surface(num(rotation, "rotation"), num(axis_tilt, "axis_tilt"), num(axis_azimuth, "axis_azimuth"), &o, &d), &d);
  static const char *const names[] = {"surface_tilt", "surface_azimuth"};
  return named((const double *)&o, names, 2);
}

SEXP C_schlick_iam(SEXP aoi) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_schlick_iam(num(aoi, "aoi"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_hour_angle(SEXP hours_ut, SEXP longitude, SEXP equation_of_time) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_hour_angle(num(hours_ut, "hours_ut"), num(longitude, "longitude"), num(equation_of_time, "equation_of_time"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_sunset_hour_angle(SEXP latitude, SEXP declination) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_sunset_hour_angle(num(latitude, "latitude"), num(declination, "declination"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_daily_extraterrestrial_horizontal(SEXP latitude, SEXP declination, SEXP dni_extra) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_daily_extraterrestrial_horizontal(num(latitude, "latitude"), num(declination, "declination"), num(dni_extra, "dni_extra"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_reindl_sky_diffuse(SEXP surface_tilt, SEXP surface_azimuth, SEXP solar_zenith, SEXP solar_azimuth, SEXP dni, SEXP ghi, SEXP dhi, SEXP dni_extra) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_reindl_sky_diffuse(num(surface_tilt, "surface_tilt"), num(surface_azimuth, "surface_azimuth"), num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(dni, "dni"), num(ghi, "ghi"), num(dhi, "dhi"), num(dni_extra, "dni_extra"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_klucher_sky_diffuse(SEXP surface_tilt, SEXP surface_azimuth, SEXP solar_zenith, SEXP solar_azimuth, SEXP ghi, SEXP dhi) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_klucher_sky_diffuse(num(surface_tilt, "surface_tilt"), num(surface_azimuth, "surface_azimuth"), num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(ghi, "ghi"), num(dhi, "dhi"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_king_sky_diffuse(SEXP surface_tilt, SEXP solar_zenith, SEXP ghi, SEXP dhi) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_king_sky_diffuse(num(surface_tilt, "surface_tilt"), num(solar_zenith, "solar_zenith"), num(ghi, "ghi"), num(dhi, "dhi"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_sun_rise_transit_set(SEXP jd_0h_ut, SEXP delta_t, SEXP site) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_sun_times o;
  memset(&o, 0, sizeof o);
  check(rm_solar_sun_rise_transit_set(num(jd_0h_ut, "jd_0h_ut"), num(delta_t, "delta_t"), (const rm_solar_site *)vec(site, 6, "site"), &o, &d), &d);
  static const char *const names[] = {"transit", "sunrise", "sunset"};
  return named((const double *)&o, names, 3);
}

SEXP C_analytic_sun_position(SEXP latitude, SEXP declination, SEXP hour_angle) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_analytic_position o;
  memset(&o, 0, sizeof o);
  check(rm_solar_analytic_sun_position(num(latitude, "latitude"), num(declination, "declination"), num(hour_angle, "hour_angle"), &o, &d), &d);
  static const char *const names[] = {"zenith", "azimuth"};
  return named((const double *)&o, names, 2);
}

SEXP C_sapm_iam(SEXP aoi, SEXP b) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_sapm_iam(num(aoi, "aoi"), vec(b, 6, "b"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_table_iam(SEXP aoi, SEXP angles, SEXP values) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_table_iam(num(aoi, "aoi"), vec(angles, 0, "angles"), (uint32_t)XLENGTH(angles), vec(values, 0, "values"), (uint32_t)XLENGTH(values), &o, &d), &d);
  return Rf_ScalarReal(o);
}

static const R_CallMethodDef calls[] = {
  {"C_version", (DL_FUNC)&C_version, 0},
  {"C_julian_day", (DL_FUNC)&C_julian_day, 3},
  {"C_unix_to_julian_day", (DL_FUNC)&C_unix_to_julian_day, 1},
  {"C_spa_geocentric", (DL_FUNC)&C_spa_geocentric, 2},
  {"C_spa_topocentric", (DL_FUNC)&C_spa_topocentric, 2},
  {"C_solar_position", (DL_FUNC)&C_solar_position, 3},
  {"C_cos_angle_of_incidence", (DL_FUNC)&C_cos_angle_of_incidence, 4},
  {"C_relative_air_mass", (DL_FUNC)&C_relative_air_mass, 1},
  {"C_absolute_air_mass", (DL_FUNC)&C_absolute_air_mass, 2},
  {"C_extraterrestrial_irradiance", (DL_FUNC)&C_extraterrestrial_irradiance, 2},
  {"C_haurwitz_ghi", (DL_FUNC)&C_haurwitz_ghi, 1},
  {"C_ineichen_perez", (DL_FUNC)&C_ineichen_perez, 5},
  {"C_clearness_index", (DL_FUNC)&C_clearness_index, 3},
  {"C_erbs_diffuse_fraction", (DL_FUNC)&C_erbs_diffuse_fraction, 1},
  {"C_erbs", (DL_FUNC)&C_erbs, 3},
  {"C_isotropic_sky_diffuse", (DL_FUNC)&C_isotropic_sky_diffuse, 2},
  {"C_ground_diffuse", (DL_FUNC)&C_ground_diffuse, 3},
  {"C_beam_component", (DL_FUNC)&C_beam_component, 5},
  {"C_hay_davies_sky_diffuse", (DL_FUNC)&C_hay_davies_sky_diffuse, 7},
  {"C_ashrae_iam", (DL_FUNC)&C_ashrae_iam, 2},
  {"C_martin_ruiz_iam", (DL_FUNC)&C_martin_ruiz_iam, 2},
  {"C_physical_iam", (DL_FUNC)&C_physical_iam, 4},
  {"C_sandia_module_temperature", (DL_FUNC)&C_sandia_module_temperature, 5},
  {"C_sandia_cell_temperature", (DL_FUNC)&C_sandia_cell_temperature, 6},
  {"C_faiman_temperature", (DL_FUNC)&C_faiman_temperature, 5},
  {"C_pvsyst_temperature", (DL_FUNC)&C_pvsyst_temperature, 7},
  {"C_ross_temperature", (DL_FUNC)&C_ross_temperature, 3},
  {"C_noct_simple_temperature", (DL_FUNC)&C_noct_simple_temperature, 5},
  {"C_generic_linear_temperature", (DL_FUNC)&C_generic_linear_temperature, 7},
  {"C_boland_diffuse_fraction", (DL_FUNC)&C_boland_diffuse_fraction, 3},
  {"C_boland", (DL_FUNC)&C_boland, 5},
  {"C_orgill_hollands_diffuse_fraction", (DL_FUNC)&C_orgill_hollands_diffuse_fraction, 1},
  {"C_orgill_hollands", (DL_FUNC)&C_orgill_hollands, 3},
  {"C_closure_dni", (DL_FUNC)&C_closure_dni, 3},
  {"C_closure_ghi", (DL_FUNC)&C_closure_ghi, 3},
  {"C_closure_dhi", (DL_FUNC)&C_closure_dhi, 3},
  {"C_clearsky_index", (DL_FUNC)&C_clearsky_index, 3},
  {"C_tracker_ideal_rotation", (DL_FUNC)&C_tracker_ideal_rotation, 4},
  {"C_profile_angle", (DL_FUNC)&C_profile_angle, 3},
  {"C_masking_angle", (DL_FUNC)&C_masking_angle, 3},
  {"C_row_shaded_fraction", (DL_FUNC)&C_row_shaded_fraction, 3},
  {"C_masked_sky_view_factor", (DL_FUNC)&C_masked_sky_view_factor, 2},
  {"C_tracker_rotation", (DL_FUNC)&C_tracker_rotation, 7},
  {"C_tracker_surface", (DL_FUNC)&C_tracker_surface, 3},
  {"C_schlick_iam", (DL_FUNC)&C_schlick_iam, 1},
  {"C_hour_angle", (DL_FUNC)&C_hour_angle, 3},
  {"C_sunset_hour_angle", (DL_FUNC)&C_sunset_hour_angle, 2},
  {"C_daily_extraterrestrial_horizontal", (DL_FUNC)&C_daily_extraterrestrial_horizontal, 3},
  {"C_reindl_sky_diffuse", (DL_FUNC)&C_reindl_sky_diffuse, 8},
  {"C_klucher_sky_diffuse", (DL_FUNC)&C_klucher_sky_diffuse, 6},
  {"C_king_sky_diffuse", (DL_FUNC)&C_king_sky_diffuse, 4},
  {"C_sun_rise_transit_set", (DL_FUNC)&C_sun_rise_transit_set, 3},
  {"C_analytic_sun_position", (DL_FUNC)&C_analytic_sun_position, 3},
  {"C_sapm_iam", (DL_FUNC)&C_sapm_iam, 2},
  {"C_table_iam", (DL_FUNC)&C_table_iam, 3},
  {NULL, NULL, 0}
};

void R_init_ricemathsolar(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
