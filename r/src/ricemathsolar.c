#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_solar.h"
#include "ricemath_solar_uncertain.h"
#include "ricemath_solar_bulk.h"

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

SEXP C_airmass_kasten1966(SEXP zenith) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_airmass_kasten1966(num(zenith, "zenith"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_disc_kn(SEXP kt, SEXP airmass) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_disc_kn(num(kt, "kt"), num(airmass, "airmass"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_disc(SEXP ghi, SEXP zenith, SEXP i0_normal, SEXP airmass_absolute) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_disc(num(ghi, "ghi"), num(zenith, "zenith"), num(i0_normal, "i0_normal"), num(airmass_absolute, "airmass_absolute"), &o, &d), &d);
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

SEXP C_perez_sky_diffuse(SEXP surface_tilt, SEXP surface_azimuth, SEXP solar_zenith, SEXP solar_azimuth, SEXP dni, SEXP dhi, SEXP dni_extra, SEXP airmass_absolute) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_perez_sky_diffuse(num(surface_tilt, "surface_tilt"), num(surface_azimuth, "surface_azimuth"), num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(dni, "dni"), num(dhi, "dhi"), num(dni_extra, "dni_extra"), num(airmass_absolute, "airmass_absolute"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_perez_components(SEXP surface_tilt, SEXP surface_azimuth, SEXP solar_zenith, SEXP solar_azimuth, SEXP dni, SEXP dhi, SEXP dni_extra, SEXP airmass_absolute) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_perez_parts o;
  memset(&o, 0, sizeof o);
  check(rm_solar_perez_components(num(surface_tilt, "surface_tilt"), num(surface_azimuth, "surface_azimuth"), num(solar_zenith, "solar_zenith"), num(solar_azimuth, "solar_azimuth"), num(dni, "dni"), num(dhi, "dhi"), num(dni_extra, "dni_extra"), num(airmass_absolute, "airmass_absolute"), &o, &d), &d);
  static const char *const names[] = {"isotropic", "circumsolar", "horizon"};
  return named((const double *)&o, names, 3);
}

SEXP C_desoto_parameters(SEXP s, SEXP t_cell, SEXP alpha_sc, SEXP a_ref, SEXP il_ref, SEXP i0_ref, SEXP rsh_ref, SEXP rs, SEXP eg_ref, SEXP deg_dt) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_desoto o;
  memset(&o, 0, sizeof o);
  check(rm_solar_desoto_parameters(num(s, "s"), num(t_cell, "t_cell"), num(alpha_sc, "alpha_sc"), num(a_ref, "a_ref"), num(il_ref, "il_ref"), num(i0_ref, "i0_ref"), num(rsh_ref, "rsh_ref"), num(rs, "rs"), num(eg_ref, "eg_ref"), num(deg_dt, "deg_dt"), &o, &d), &d);
  static const char *const names[] = {"il", "i0", "a", "rs", "rsh"};
  return named((const double *)&o, names, 5);
}

SEXP C_current_at_voltage(SEXP v, SEXP il, SEXP i0, SEXP a, SEXP rs, SEXP rsh) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_current_at_voltage(num(v, "v"), num(il, "il"), num(i0, "i0"), num(a, "a"), num(rs, "rs"), num(rsh, "rsh"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_voltage_at_current(SEXP i, SEXP il, SEXP i0, SEXP a, SEXP rs, SEXP rsh) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_voltage_at_current(num(i, "i"), num(il, "il"), num(i0, "i0"), num(a, "a"), num(rs, "rs"), num(rsh, "rsh"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_open_circuit_voltage(SEXP il, SEXP i0, SEXP a, SEXP rs, SEXP rsh) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_open_circuit_voltage(num(il, "il"), num(i0, "i0"), num(a, "a"), num(rs, "rs"), num(rsh, "rsh"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_short_circuit_current(SEXP il, SEXP i0, SEXP a, SEXP rs, SEXP rsh) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  double o = 0;
  check(rm_solar_short_circuit_current(num(il, "il"), num(i0, "i0"), num(a, "a"), num(rs, "rs"), num(rsh, "rsh"), &o, &d), &d);
  return Rf_ScalarReal(o);
}

SEXP C_max_power_point(SEXP il, SEXP i0, SEXP a, SEXP rs, SEXP rsh) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_max_power o;
  memset(&o, 0, sizeof o);
  check(rm_solar_max_power_point(num(il, "il"), num(i0, "i0"), num(a, "a"), num(rs, "rs"), num(rsh, "rsh"), &o, &d), &d);
  static const char *const names[] = {"v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor"};
  return named((const double *)&o, names, 6);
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

/* Check before converting to C integers, including NaN, infinity and fractions. */
static double panel_integer(SEXP x, const char *name, double low, double high) {
  double value = num(x, name);
  if (!R_FINITE(value) || value < low || value > high || value != (double)(int32_t)value)
    Rf_error("%s must be an integer in range", name);
  return value;
}

SEXP C_panel_energy_day(SEXP year, SEXP month, SEXP day, SEXP utc_offset_hours, SEXP site, SEXP panel, SEXP sky, SEXP steps) {
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  rm_solar_panel_energy_day_record o;
  memset(&o, 0, sizeof o);
  check(rm_solar_panel_energy_day((int32_t)panel_integer(year, "year", -2000, 6000), (uint32_t)panel_integer(month, "month", 1, 12), (uint32_t)panel_integer(day, "day", 1, 31), num(utc_offset_hours, "utc_offset_hours"),
        (const rm_solar_site *)vec(site, 6, "site"), (const rm_solar_panel *)vec(panel, 4, "panel"), (const rm_solar_clear_sky *)vec(sky, 4, "sky"),
        (uint32_t)panel_integer(steps, "steps", 24, 86400), &o, &d), &d);
  /* has_peak_hour is an int32 after the nine doubles; peak_hour is NA when it is 0. */
  double v[10] = {o.beam, o.sky_diffuse, o.ground_reflected, o.plane_energy, o.horizontal_energy, o.peak_irradiance,
                  o.has_peak_hour ? o.peak_hour : NA_REAL, o.sun_hours, o.output_kwh, (double)o.has_peak_hour};
  static const char *const names[] = {"beam", "sky_diffuse", "ground_reflected", "plane_energy", "horizontal_energy", "peak_irradiance", "peak_hour", "sun_hours", "output_kwh", "has_peak_hour"};
  return named(v, names, 10);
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


/* Uncertain scalars: one entry for every _propagate export of the optional header. */
typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_solar_error_detail *);
typedef int32_t (*propagate_bt_fn)(const double *, const double *, const double *, int32_t, double *, double *, int32_t *, double *, rm_solar_error_detail *);
static const struct { const char *name; propagate_fn fn; } propagate_table[] = {
  {"absolute_air_mass", rm_solar_absolute_air_mass_propagate},
  {"airmass_kasten1966", rm_solar_airmass_kasten1966_propagate},
  {"analytic_sun_position", rm_solar_analytic_sun_position_propagate},
  {"ashrae_iam", rm_solar_ashrae_iam_propagate},
  {"beam_component", rm_solar_beam_component_propagate},
  {"boland", rm_solar_boland_propagate},
  {"boland_diffuse_fraction", rm_solar_boland_diffuse_fraction_propagate},
  {"clearness_index", rm_solar_clearness_index_propagate},
  {"clearsky_index", rm_solar_clearsky_index_propagate},
  {"closure_dhi", rm_solar_closure_dhi_propagate},
  {"closure_dni", rm_solar_closure_dni_propagate},
  {"closure_ghi", rm_solar_closure_ghi_propagate},
  {"cos_angle_of_incidence", rm_solar_cos_angle_of_incidence_propagate},
  {"daily_extraterrestrial_horizontal", rm_solar_daily_extraterrestrial_horizontal_propagate},
  {"delta_t", rm_solar_delta_t_propagate},
  {"erbs", rm_solar_erbs_propagate},
  {"erbs_diffuse_fraction", rm_solar_erbs_diffuse_fraction_propagate},
  {"extraterrestrial_irradiance", rm_solar_extraterrestrial_irradiance_propagate},
  {"faiman_temperature", rm_solar_faiman_temperature_propagate},
  {"generic_linear_temperature", rm_solar_generic_linear_temperature_propagate},
  {"ground_diffuse", rm_solar_ground_diffuse_propagate},
  {"haurwitz_ghi", rm_solar_haurwitz_ghi_propagate},
  {"hay_davies_sky_diffuse", rm_solar_hay_davies_sky_diffuse_propagate},
  {"hour_angle", rm_solar_hour_angle_propagate},
  {"ineichen_perez", rm_solar_ineichen_perez_propagate},
  {"isotropic_sky_diffuse", rm_solar_isotropic_sky_diffuse_propagate},
  {"king_sky_diffuse", rm_solar_king_sky_diffuse_propagate},
  {"klucher_sky_diffuse", rm_solar_klucher_sky_diffuse_propagate},
  {"martin_ruiz_iam", rm_solar_martin_ruiz_iam_propagate},
  {"masked_sky_view_factor", rm_solar_masked_sky_view_factor_propagate},
  {"masking_angle", rm_solar_masking_angle_propagate},
  {"noct_simple_temperature", rm_solar_noct_simple_temperature_propagate},
  {"orgill_hollands", rm_solar_orgill_hollands_propagate},
  {"orgill_hollands_diffuse_fraction", rm_solar_orgill_hollands_diffuse_fraction_propagate},
  {"perez_components", rm_solar_perez_components_propagate},
  {"perez_sky_diffuse", rm_solar_perez_sky_diffuse_propagate},
  {"physical_iam", rm_solar_physical_iam_propagate},
  {"profile_angle", rm_solar_profile_angle_propagate},
  {"pvsyst_temperature", rm_solar_pvsyst_temperature_propagate},
  {"reindl_sky_diffuse", rm_solar_reindl_sky_diffuse_propagate},
  {"relative_air_mass", rm_solar_relative_air_mass_propagate},
  {"ross_temperature", rm_solar_ross_temperature_propagate},
  {"row_shaded_fraction", rm_solar_row_shaded_fraction_propagate},
  {"sandia_cell_temperature", rm_solar_sandia_cell_temperature_propagate},
  {"sandia_module_temperature", rm_solar_sandia_module_temperature_propagate},
  {"schlick_iam", rm_solar_schlick_iam_propagate},
  {"solar_position", rm_solar_solar_position_propagate},
  {"spa_geocentric", rm_solar_spa_geocentric_propagate},
  {"sun_rise_transit_set", rm_solar_sun_rise_transit_set_propagate},
  {"sunset_hour_angle", rm_solar_sunset_hour_angle_propagate},
  {"tracker_ideal_rotation", rm_solar_tracker_ideal_rotation_propagate},
  {"tracker_surface", rm_solar_tracker_surface_propagate},
  {"unix_to_julian_day", rm_solar_unix_to_julian_day_propagate},
  {NULL, NULL}
};

static SEXP dbl(SEXP x, R_xlen_t n, const char *what) {
  if (TYPEOF(x) != REALSXP || XLENGTH(x) != n) Rf_error("%s must be a numeric vector of length %d", what, (int)n);
  return x;
}

/* C_propagate(name, value, std_dev, corr or NULL, backtrack or NULL, n_out).
   Returns list(status, kind, field, reason, value, std_dev, note, text, grad); no R error is raised
   for a C error, so that the R code can raise it with the right class and input name. */
SEXP C_propagate(SEXP name, SEXP value, SEXP std_dev, SEXP corr, SEXP backtrack, SEXP n_out) {
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) Rf_error("name must be one string");
  const char *fname = CHAR(STRING_ELT(name, 0));
  R_xlen_t n = XLENGTH(value);
  int no = Rf_asInteger(n_out);
  if (no < 1 || no > 16) Rf_error("n_out out of range");
  dbl(value, n, "value"); dbl(std_dev, n, "std_dev");
  const double *cr = NULL;
  if (corr != R_NilValue) cr = REAL(dbl(corr, n * n, "corr"));
  SEXP ov = PROTECT(Rf_allocVector(REALSXP, no)), os = PROTECT(Rf_allocVector(REALSXP, no));
  SEXP on = PROTECT(Rf_allocVector(INTSXP, no)), og = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)no * n));
  SEXP tx = PROTECT(Rf_allocVector(STRSXP, no));
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  memset(INTEGER(on), 0, sizeof(int) * no);
  int32_t status = -1;
  if (strcmp(fname, "tracker_rotation") == 0) {
    status = rm_solar_tracker_rotation_propagate(REAL(value), REAL(std_dev), cr, Rf_asLogical(backtrack) == 1, REAL(ov), REAL(os), INTEGER(on), REAL(og), &d);
  } else {
    int found = 0;
    for (int i = 0; propagate_table[i].name; i++)
      if (strcmp(propagate_table[i].name, fname) == 0) { found = 1; status = propagate_table[i].fn(REAL(value), REAL(std_dev), cr, REAL(ov), REAL(os), INTEGER(on), REAL(og), &d); }
    if (!found) { UNPROTECT(5); Rf_error("%s has no uncertain form", fname); }
  }
  for (int k = 0; k < no; k++) {
    const char *t = status == 0 ? rm_solar_note_text(INTEGER(on)[k]) : NULL;
    SET_STRING_ELT(tx, k, Rf_mkChar(t ? t : ""));
  }
  SEXP r = PROTECT(Rf_allocVector(VECSXP, 9));
  SET_VECTOR_ELT(r, 0, Rf_ScalarInteger((int)status));
  SET_VECTOR_ELT(r, 1, Rf_mkString(status == 0 ? "" : rm_solar_error_kind_name(status)));
  SET_VECTOR_ELT(r, 2, Rf_mkString(d.field));
  SET_VECTOR_ELT(r, 3, Rf_mkString(d.reason));
  SET_VECTOR_ELT(r, 4, ov); SET_VECTOR_ELT(r, 5, os); SET_VECTOR_ELT(r, 6, on);
  SET_VECTOR_ELT(r, 7, tx); SET_VECTOR_ELT(r, 8, og);
  UNPROTECT(6);
  return r;
}

#define BULK_MAX_INPUTS 8
static int bulk_calls_made = 0;
SEXP C_bulk_calls_made(void) { return Rf_ScalarInteger(bulk_calls_made); }

/* One C call for a whole column. inputs is a list of numeric vectors; a vector of length 1 is
 * used for every row. The result is list(value, status); a row with a status that is not 0 has NA. */
SEXP C_bulk_call(SEXP name, SEXP inputs) {
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) Rf_error("name must be one string");
  if (TYPEOF(inputs) != VECSXP || XLENGTH(inputs) > BULK_MAX_INPUTS) Rf_error("inputs must be a list of at most %d vectors", BULK_MAX_INPUTS);
  R_xlen_t n_in = XLENGTH(inputs), rows = 0;
  const double *in[BULK_MAX_INPUTS] = {0};
  uint64_t lengths[BULK_MAX_INPUTS];
  for (int i = 0; i < BULK_MAX_INPUTS; i++) lengths[i] = 1;
  for (R_xlen_t i = 0; i < n_in; i++) {
    SEXP col = VECTOR_ELT(inputs, i);
    if (TYPEOF(col) != REALSXP) Rf_error("each input must be a numeric (double) vector");
    in[i] = XLENGTH(col) > 0 ? REAL(col) : NULL;
    lengths[i] = (uint64_t)XLENGTH(col);
    if (XLENGTH(col) > rows) rows = XLENGTH(col);
  }
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  uint32_t id = 0;
  check(rm_solar_bulk_function_id(CHAR(STRING_ELT(name, 0)), &id, &d), &d);
  SEXP value = PROTECT(Rf_allocVector(REALSXP, rows));
  SEXP status = PROTECT(Rf_allocVector(INTSXP, rows));
  double *out = rows > 0 ? REAL(value) : NULL;
  double *const outs[1] = {out};
  bulk_calls_made++;
  check(rm_solar_bulk_call(id, (uint64_t)rows, in, lengths, outs, rows > 0 ? INTEGER(status) : NULL, &d), &d);
  for (R_xlen_t i = 0; i < rows; i++)
    if (INTEGER(status)[i] != 0) REAL(value)[i] = NA_REAL;
  SEXP r = PROTECT(Rf_allocVector(VECSXP, 2)); SEXP nm = PROTECT(Rf_allocVector(STRSXP, 2));
  SET_VECTOR_ELT(r, 0, value); SET_VECTOR_ELT(r, 1, status);
  SET_STRING_ELT(nm, 0, Rf_mkChar("value")); SET_STRING_ELT(nm, 1, Rf_mkChar("status"));
  Rf_setAttrib(r, R_NamesSymbol, nm);
  UNPROTECT(4);
  return r;
}

/* ---- Statistics of a bulk call. The library calculates them (rm_solar_bulk_call_stats); this code
 * only moves the numbers between the C structure and R. Counts are R doubles (exact to 2^53). ---- */
#define STATS_PARTS_SUMMARY 1U
#define STATS_PARTS_LIMITS 2U
#define STATS_PARTS_HISTOGRAM 4U

static SEXP named_list(const char *const *names, int n) {
  SEXP r = PROTECT(Rf_allocVector(VECSXP, n));
  SEXP nm = PROTECT(Rf_allocVector(STRSXP, n));
  for (int i = 0; i < n; i++) SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
  Rf_setAttrib(r, R_NamesSymbol, nm);
  UNPROTECT(2);
  return r;
}

static SEXP summary_to_r(const rm_solar_summary *s) {
  static const char *const names[] = {"count", "failed", "mean", "std_dev", "min_row", "min", "max_row", "max", "state"};
  SEXP r = PROTECT(named_list(names, 9));
  SET_VECTOR_ELT(r, 0, Rf_ScalarReal((double)s->count));
  SET_VECTOR_ELT(r, 1, Rf_ScalarReal((double)s->failed));
  SET_VECTOR_ELT(r, 2, Rf_ScalarReal(s->mean));
  SET_VECTOR_ELT(r, 3, Rf_ScalarReal(s->std_dev));
  SET_VECTOR_ELT(r, 4, Rf_ScalarReal(s->has_min ? (double)s->min_row : NA_REAL));
  SET_VECTOR_ELT(r, 5, Rf_ScalarReal(s->has_min ? s->min : NA_REAL));
  SET_VECTOR_ELT(r, 6, Rf_ScalarReal(s->has_max ? (double)s->max_row : NA_REAL));
  SET_VECTOR_ELT(r, 7, Rf_ScalarReal(s->has_max ? s->max : NA_REAL));
  SEXP raw = PROTECT(Rf_allocVector(RAWSXP, (R_xlen_t)sizeof *s));
  memcpy(RAW(raw), s, sizeof *s);
  SET_VECTOR_ELT(r, 8, raw);
  UNPROTECT(2);
  return r;
}

static SEXP get_field(SEXP list, const char *name) {
  SEXP nm = Rf_getAttrib(list, R_NamesSymbol);
  for (R_xlen_t i = 0; i < XLENGTH(list); i++)
    if (strcmp(CHAR(STRING_ELT(nm, i)), name) == 0) return VECTOR_ELT(list, i);
  Rf_error("the statistics object has no field %s", name);
  return R_NilValue;
}

/* The statistics of the C structure as an R list. */
static SEXP stats_to_r(const rm_solar_bulk_stats *st) {
  static const char *const names[] = {"parts", "first_row", "summary", "limits", "histogram"};
  SEXP r = PROTECT(named_list(names, 5));
  SET_VECTOR_ELT(r, 0, Rf_ScalarInteger((int)st->parts));
  SET_VECTOR_ELT(r, 1, Rf_ScalarReal((double)st->first_row));
  if (st->parts & STATS_PARTS_SUMMARY) SET_VECTOR_ELT(r, 2, summary_to_r(&st->summary));
  if (st->parts & STATS_PARTS_LIMITS) {
    static const char *const ln[] = {"limit", "below", "at_or_above"};
    R_xlen_t n = (R_xlen_t)st->limit_count;
    SEXP l = PROTECT(named_list(ln, 3));
    for (int k = 0; k < 3; k++) SET_VECTOR_ELT(l, k, Rf_allocVector(REALSXP, n));
    for (R_xlen_t i = 0; i < n; i++) {
      REAL(VECTOR_ELT(l, 0))[i] = st->limits[i].limit;
      REAL(VECTOR_ELT(l, 1))[i] = (double)st->limits[i].below;
      REAL(VECTOR_ELT(l, 2))[i] = (double)st->limits[i].at_or_above;
    }
    SET_VECTOR_ELT(r, 3, l);
    UNPROTECT(1);
  }
  if (st->parts & STATS_PARTS_HISTOGRAM) {
    static const char *const hn[] = {"low", "high", "bins", "counts", "below", "above"};
    const rm_solar_histogram *h = &st->histogram;
    SEXP l = PROTECT(named_list(hn, 6));
    SET_VECTOR_ELT(l, 0, Rf_ScalarReal(h->low));
    SET_VECTOR_ELT(l, 1, Rf_ScalarReal(h->high));
    SET_VECTOR_ELT(l, 2, Rf_ScalarReal((double)h->bins));
    SEXP c = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)h->bins));
    for (R_xlen_t i = 0; i < (R_xlen_t)h->bins; i++) REAL(c)[i] = (double)h->counts[i];
    SET_VECTOR_ELT(l, 3, c);
    SET_VECTOR_ELT(l, 4, Rf_ScalarReal((double)h->below));
    SET_VECTOR_ELT(l, 5, Rf_ScalarReal((double)h->above));
    SET_VECTOR_ELT(r, 4, l);
    UNPROTECT(2);
  }
  UNPROTECT(1);
  return r;
}

/* Fill the C structure from an R list of statistics; the arrays are in R memory. */
static void stats_from_r(SEXP x, rm_solar_bulk_stats *st) {
  if (TYPEOF(x) != VECSXP) Rf_error("statistics must be a list made by bulk_call");
  memset(st, 0, sizeof *st);
  st->size = sizeof *st;
  st->parts = (uint32_t)Rf_asInteger(get_field(x, "parts"));
  st->first_row = (uint64_t)Rf_asReal(get_field(x, "first_row"));
  if (st->parts & STATS_PARTS_SUMMARY) {
    SEXP raw = get_field(get_field(x, "summary"), "state");
    if (TYPEOF(raw) != RAWSXP || (size_t)XLENGTH(raw) != sizeof st->summary) Rf_error("bad summary state");
    memcpy(&st->summary, RAW(raw), sizeof st->summary);
  }
  if (st->parts & STATS_PARTS_LIMITS) {
    SEXP l = get_field(x, "limits");
    R_xlen_t n = XLENGTH(get_field(l, "limit"));
    st->limit_count = (uint64_t)n;
    st->limits = (rm_solar_limit *)R_alloc((size_t)(n > 0 ? n : 1), sizeof *st->limits);
    for (R_xlen_t i = 0; i < n; i++) {
      st->limits[i].limit = REAL(get_field(l, "limit"))[i];
      st->limits[i].below = (uint64_t)REAL(get_field(l, "below"))[i];
      st->limits[i].at_or_above = (uint64_t)REAL(get_field(l, "at_or_above"))[i];
    }
  }
  if (st->parts & STATS_PARTS_HISTOGRAM) {
    SEXP h = get_field(x, "histogram");
    rm_solar_histogram *o = &st->histogram;
    o->low = Rf_asReal(get_field(h, "low"));
    o->high = Rf_asReal(get_field(h, "high"));
    o->bins = (uint64_t)Rf_asReal(get_field(h, "bins"));
    o->below = (uint64_t)Rf_asReal(get_field(h, "below"));
    o->above = (uint64_t)Rf_asReal(get_field(h, "above"));
    o->counts = (uint64_t *)R_alloc((size_t)(o->bins > 0 ? o->bins : 1), sizeof *o->counts);
    for (uint64_t i = 0; i < o->bins; i++) o->counts[i] = (uint64_t)REAL(get_field(h, "counts"))[i];
  }
}

/* As C_bulk_call, with statistics. limits: numeric vector (or NULL); hist: c(low, high, bins) or NULL;
 * summary: logical; first_row: number; values: logical (FALSE: no result vector). */
SEXP C_bulk_call_stats(SEXP name, SEXP inputs, SEXP summary, SEXP limits, SEXP hist, SEXP first_row, SEXP values) {
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) Rf_error("name must be one string");
  if (TYPEOF(inputs) != VECSXP || XLENGTH(inputs) > BULK_MAX_INPUTS) Rf_error("inputs must be a list of at most %d vectors", BULK_MAX_INPUTS);
  R_xlen_t n_in = XLENGTH(inputs), rows = 0;
  const double *in[BULK_MAX_INPUTS] = {0};
  uint64_t lengths[BULK_MAX_INPUTS];
  for (int i = 0; i < BULK_MAX_INPUTS; i++) lengths[i] = 1;
  for (R_xlen_t i = 0; i < n_in; i++) {
    SEXP col = VECTOR_ELT(inputs, i);
    if (TYPEOF(col) != REALSXP) Rf_error("each input must be a numeric (double) vector");
    in[i] = XLENGTH(col) > 0 ? REAL(col) : NULL;
    lengths[i] = (uint64_t)XLENGTH(col);
    if (XLENGTH(col) > rows) rows = XLENGTH(col);
  }
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  uint32_t id = 0;
  check(rm_solar_bulk_function_id(CHAR(STRING_ELT(name, 0)), &id, &d), &d);
  rm_solar_bulk_stats st;
  memset(&st, 0, sizeof st);
  st.size = sizeof st;
  st.first_row = (uint64_t)Rf_asReal(first_row);
  if (Rf_asLogical(summary) == 1) st.parts |= STATS_PARTS_SUMMARY;
  if (TYPEOF(limits) == REALSXP && XLENGTH(limits) > 0) {
    st.parts |= STATS_PARTS_LIMITS;
    st.limit_count = (uint64_t)XLENGTH(limits);
    st.limits = (rm_solar_limit *)R_alloc((size_t)XLENGTH(limits), sizeof *st.limits);
    for (R_xlen_t i = 0; i < XLENGTH(limits); i++) {
      memset(&st.limits[i], 0, sizeof st.limits[i]);
      st.limits[i].limit = REAL(limits)[i];
    }
  }
  if (TYPEOF(hist) == REALSXP && XLENGTH(hist) == 3) {
    st.parts |= STATS_PARTS_HISTOGRAM;
    st.histogram.low = REAL(hist)[0];
    st.histogram.high = REAL(hist)[1];
    st.histogram.bins = (uint64_t)REAL(hist)[2];
    st.histogram.counts = (uint64_t *)R_alloc((size_t)(st.histogram.bins > 0 ? st.histogram.bins : 1), sizeof(uint64_t));
    memset(st.histogram.counts, 0, (size_t)(st.histogram.bins > 0 ? st.histogram.bins : 1) * sizeof(uint64_t));
  }
  int want = Rf_asLogical(values) == 1;
  SEXP value = PROTECT(want ? Rf_allocVector(REALSXP, rows) : R_NilValue);
  SEXP status = PROTECT(Rf_allocVector(INTSXP, rows));
  double *out = (want && rows > 0) ? REAL(value) : NULL;
  double *const outs[1] = {out};
  bulk_calls_made++;
  check(rm_solar_bulk_call_stats(id, (uint64_t)rows, in, lengths, outs, rows > 0 ? INTEGER(status) : NULL, &st, &d), &d);
  if (want)
    for (R_xlen_t i = 0; i < rows; i++)
      if (INTEGER(status)[i] != 0) REAL(value)[i] = NA_REAL;
  static const char *const names[] = {"value", "status", "stats"};
  SEXP r = PROTECT(named_list(names, 3));
  SET_VECTOR_ELT(r, 0, value);
  SET_VECTOR_ELT(r, 1, status);
  SET_VECTOR_ELT(r, 2, stats_to_r(&st));
  UNPROTECT(3);
  return r;
}

/* Add the statistics src to dst in the library (it checks that the two have the same shape). */
SEXP C_bulk_stats_merge(SEXP dst, SEXP src) {
  rm_solar_bulk_stats a, b;
  stats_from_r(dst, &a);
  stats_from_r(src, &b);
  rm_solar_error_detail d;
  memset(&d, 0, sizeof d);
  check(rm_solar_bulk_stats_merge(&a, &b, &d), &d);
  return stats_to_r(&a);
}

static const R_CallMethodDef calls[] = {
  {"C_bulk_call_stats", (DL_FUNC)&C_bulk_call_stats, 7},
  {"C_bulk_stats_merge", (DL_FUNC)&C_bulk_stats_merge, 2},
  {"C_bulk_call", (DL_FUNC)&C_bulk_call, 2},
  {"C_bulk_calls_made", (DL_FUNC)&C_bulk_calls_made, 0},
  {"C_propagate", (DL_FUNC)&C_propagate, 6},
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
  {"C_perez_sky_diffuse", (DL_FUNC)&C_perez_sky_diffuse, 8},
  {"C_perez_components", (DL_FUNC)&C_perez_components, 8},
  {"C_desoto_parameters", (DL_FUNC)&C_desoto_parameters, 10},
  {"C_current_at_voltage", (DL_FUNC)&C_current_at_voltage, 6},
  {"C_voltage_at_current", (DL_FUNC)&C_voltage_at_current, 6},
  {"C_open_circuit_voltage", (DL_FUNC)&C_open_circuit_voltage, 5},
  {"C_short_circuit_current", (DL_FUNC)&C_short_circuit_current, 5},
  {"C_max_power_point", (DL_FUNC)&C_max_power_point, 5},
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
  {"C_airmass_kasten1966", (DL_FUNC)&C_airmass_kasten1966, 1},
  {"C_disc_kn", (DL_FUNC)&C_disc_kn, 2},
  {"C_disc", (DL_FUNC)&C_disc, 4},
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
  {"C_panel_energy_day", (DL_FUNC)&C_panel_energy_day, 8},
  {"C_analytic_sun_position", (DL_FUNC)&C_analytic_sun_position, 3},
  {"C_sapm_iam", (DL_FUNC)&C_sapm_iam, 2},
  {"C_table_iam", (DL_FUNC)&C_table_iam, 3},
  {NULL, NULL, 0}
};

void R_init_ricemathsolar(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
