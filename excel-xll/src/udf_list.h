/* Shape declarations shared by the XLL and its replay harness. */
#ifndef XLL_SHAPES
#define XLL_SHAPES
#define PARAMS_PD double year, double month, double day, double offset, const XLOPER12 *site, const XLOPER12 *panel, const XLOPER12 *sky, double steps
#define TYPE_PD "QBBBBQQQB$"
#define HELP_PD "Clear-sky energy of a panel in one local day. Site: deg, deg, m, hPa, C, deg; panel: deg, deg, m^2, fraction; sky: turbidity, albedo, W/m^2, seconds. Nine cells: five Wh/m^2 energies, peak W/m^2, peak hour (0 absent), sun hours, kWh."
#define PARAMS_J3 double a, double b, double c
#define OUT_J3 double
#define TYPE_J3 "QBBB$"
#define PARAMS_1 double a
#define OUT_1 double
#define TYPE_1 "QB$"
#define PARAMS_G2 double a, double b
#define OUT_G2 rm_solar_geocentric
#define TYPE_G2 "QBB$"
#define PARAMS_T2 const XLOPER12 *a, const XLOPER12 *b
#define OUT_T2 rm_solar_topocentric
#define TYPE_T2 "QQQ$"
#define PARAMS_N3 double a, double b, const XLOPER12 *c
#define OUT_N3 rm_solar_topocentric
#define TYPE_N3 "QBBQ$"
#define PARAMS_4 double a, double b, double c, double d
#define OUT_4 double
#define TYPE_4 "QBBBB$"
#define PARAMS_2 double a, double b
#define OUT_2 double
#define TYPE_2 "QBB$"
#define PARAMS_C5 double a, double b, double c, double d, double e
#define OUT_C5 rm_solar_components
#define TYPE_C5 "QBBBBB$"
#define PARAMS_P8 double a, double b, double c, double d, double e, double f, double g, double h
#define OUT_P8 rm_solar_perez_parts
#define TYPE_P8 "QBBBBBBBB$"
#define PARAMS_3 double a, double b, double c
#define OUT_3 double
#define TYPE_3 "QBBB$"
#define PARAMS_C3 double a, double b, double c
#define OUT_C3 rm_solar_components
#define TYPE_C3 "QBBB$"
#define PARAMS_5 double a, double b, double c, double d, double e
#define OUT_5 double
#define PARAMS_7 double a, double b, double c, double d, double e, double f, double g
#define OUT_7 double
#define PARAMS_6 double a, double b, double c, double d, double e, double f
#define OUT_6 double
#define PARAMS_B7 double a, double b, double c, double d, double e, double f, double g
#define OUT_B7 double
#define TYPE_B7 "QBBBBBBB$"
#define PARAMS_S3 double a, double b, double c
#define OUT_S3 rm_solar_surface_orientation
#define TYPE_S3 "QBBB$"
#define PARAMS_L2 double a, const XLOPER12 *b
#define OUT_L2 double
#define TYPE_L2 "QBQ$"
#define PARAMS_L3 double a, const XLOPER12 *b, const XLOPER12 *c
#define OUT_L3 double
#define TYPE_L3 "QBQQ$"
#define PARAMS_D3 double a, double b, const XLOPER12 *c
#define OUT_D3 rm_solar_sun_times
#define TYPE_D3 "QBBQ$"
#define PARAMS_A3 double a, double b, double c
#define OUT_A3 rm_solar_analytic_position
#define TYPE_A3 "QBBB$"
#define PARAMS_8 double a, double b, double c, double d, double e, double f, double g, double h
#define OUT_8 double
#define TYPE_8 "QBBBBBBBB$"
#define PARAMS_DS double a, double b, double c, double d, double e, double f, double g, double h, double i, double j
#define OUT_DS rm_solar_desoto
#define TYPE_DS "QBBBBBBBBBB$"
#define PARAMS_M5 double a, double b, double c, double d, double e
#define OUT_M5 rm_solar_max_power
#define TYPE_M5 "QBBBBB$"
#endif
UDF(julian_day, JULIAN_DAY, J3, "julian day; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(unix_to_julian_day, UNIX_TO_JULIAN_DAY, 1, "unix to julian day; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless. Unix seconds; result days.")
UDF(spa_geocentric, SPA_GEOCENTRIC, G2, "spa geocentric; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless. Julian day days, delta_t seconds; site: latitude/longitude deg, elevation m, pressure mbar, temperature C, refraction deg.")
UDF(spa_topocentric, SPA_TOPOCENTRIC, T2, "spa topocentric; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless. Geocentric 11 fields (radius AU, equation of time minutes); site 6 fields (m, mbar, C, deg).")
UDF(solar_position, SOLAR_POSITION, N3, "solar position; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless. Julian day days, delta_t seconds; site: latitude/longitude deg, elevation m, pressure mbar, temperature C, refraction deg.")
UDF(cos_angle_of_incidence, COS_ANGLE_OF_INCIDENCE, 4, "cos angle of incidence; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(relative_air_mass, RELATIVE_AIR_MASS, 1, "relative air mass; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(absolute_air_mass, ABSOLUTE_AIR_MASS, 2, "absolute air mass; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless. Pressure Pa.")
UDF(extraterrestrial_irradiance, EXTRATERRESTRIAL_IRRADIANCE, 2, "extraterrestrial irradiance; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(haurwitz_ghi, HAURWITZ_GHI, 1, "haurwitz ghi; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(ineichen_perez, INEICHEN_PEREZ, C5, "ineichen perez; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(clearness_index, CLEARNESS_INDEX, 3, "clearness index; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(erbs_diffuse_fraction, ERBS_DIFFUSE_FRACTION, 1, "erbs diffuse fraction; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(erbs, ERBS, C3, "erbs; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(isotropic_sky_diffuse, ISOTROPIC_SKY_DIFFUSE, 2, "isotropic sky diffuse; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(ground_diffuse, GROUND_DIFFUSE, 3, "ground diffuse; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(beam_component, BEAM_COMPONENT, 5, "beam component; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(hay_davies_sky_diffuse, HAY_DAVIES_SKY_DIFFUSE, 7, "hay davies sky diffuse; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(ashrae_iam, ASHRAE_IAM, 2, "ashrae iam; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(martin_ruiz_iam, MARTIN_RUIZ_IAM, 2, "martin ruiz iam; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(physical_iam, PHYSICAL_IAM, 4, "physical iam; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(sandia_module_temperature, SANDIA_MODULE_TEMPERATURE, 5, "sandia module temperature; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(sandia_cell_temperature, SANDIA_CELL_TEMPERATURE, 6, "sandia cell temperature; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(faiman_temperature, FAIMAN_TEMPERATURE, 5, "faiman temperature; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(pvsyst_temperature, PVSYST_TEMPERATURE, 7, "pvsyst temperature; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(ross_temperature, ROSS_TEMPERATURE, 3, "ross temperature; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(noct_simple_temperature, NOCT_SIMPLE_TEMPERATURE, 5, "noct simple temperature; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(generic_linear_temperature, GENERIC_LINEAR_TEMPERATURE, 7, "generic linear temperature; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(boland_diffuse_fraction, BOLAND_DIFFUSE_FRACTION, 3, "boland diffuse fraction; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(boland, BOLAND, C5, "boland; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(orgill_hollands_diffuse_fraction, ORGILL_HOLLANDS_DIFFUSE_FRACTION, 1, "orgill hollands diffuse fraction; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(orgill_hollands, ORGILL_HOLLANDS, C3, "orgill hollands; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(closure_dni, CLOSURE_DNI, 3, "closure dni; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(closure_ghi, CLOSURE_GHI, 3, "closure ghi; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(closure_dhi, CLOSURE_DHI, 3, "closure dhi; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(clearsky_index, CLEARSKY_INDEX, 3, "clearsky index; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(airmass_kasten1966, AIRMASS_KASTEN1966, 1, "airmass kasten1966; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(disc_kn, DISC_KN, 2, "disc kn; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(disc, DISC, 4, "disc; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(tracker_ideal_rotation, TRACKER_IDEAL_ROTATION, 4, "tracker ideal rotation; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(tracker_rotation, TRACKER_ROTATION, B7, "tracker rotation; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(tracker_surface, TRACKER_SURFACE, S3, "tracker surface; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(profile_angle, PROFILE_ANGLE, 3, "profile angle; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(masking_angle, MASKING_ANGLE, 3, "masking angle; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(row_shaded_fraction, ROW_SHADED_FRACTION, 3, "row shaded fraction; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(masked_sky_view_factor, MASKED_SKY_VIEW_FACTOR, 2, "masked sky view factor; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(schlick_iam, SCHLICK_IAM, 1, "schlick iam; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(sapm_iam, SAPM_IAM, L2, "sapm iam; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(table_iam, TABLE_IAM, L3, "table iam; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(sun_rise_transit_set, SUN_RISE_TRANSIT_SET, D3, "sun rise transit set; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless. Julian day days, delta_t seconds; site: latitude/longitude deg, elevation m, pressure mbar, temperature C, refraction deg.")
UDF(hour_angle, HOUR_ANGLE, 3, "hour angle; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(analytic_sun_position, ANALYTIC_SUN_POSITION, A3, "analytic sun position; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(sunset_hour_angle, SUNSET_HOUR_ANGLE, 2, "sunset hour angle; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(daily_extraterrestrial_horizontal, DAILY_EXTRATERRESTRIAL_HORIZONTAL, 3, "daily extraterrestrial horizontal; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless. Result Wh/m^2.")
UDF(reindl_sky_diffuse, REINDL_SKY_DIFFUSE, 8, "reindl sky diffuse; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(perez_sky_diffuse, PEREZ_SKY_DIFFUSE, 8, "perez sky diffuse; angles deg, irradiance W/m^2, airmass_absolute dimensionless.")
UDF(perez_components, PEREZ_COMPONENTS, P8, "perez components; angles deg, irradiance W/m^2, airmass_absolute dimensionless. Result: isotropic, circumsolar, horizon (W/m^2) in three cells of one row.")
UDF(klucher_sky_diffuse, KLUCHER_SKY_DIFFUSE, 6, "klucher sky diffuse; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(king_sky_diffuse, KING_SKY_DIFFUSE, 4, "king sky diffuse; angles deg, irradiance W/m^2, temperature C, wind m/s; fractions dimensionless.")
UDF(delta_t, DELTA_T, 1, "TT minus UT in seconds; decimal year finite in [-2000, 6000]. Future values are predictions.")
UDF(desoto_parameters, DESOTO_PARAMETERS, DS, "De Soto parameters: s W/m^2, t_cell C, alpha_sc A/K, a_ref V, il_ref A, i0_ref A, rsh_ref ohm, rs ohm, eg_ref eV, deg_dt 1/K. Row: il A, i0 A, a V, rs ohm, rsh ohm.")
UDF(current_at_voltage, CURRENT_AT_VOLTAGE, 6, "Single-diode current in A at v V (v >= 0); then il A, i0 A, a V, rs ohm, rsh ohm.")
UDF(voltage_at_current, VOLTAGE_AT_CURRENT, 6, "Single-diode voltage in V at i A (0 <= i <= il); then il A, i0 A, a V, rs ohm, rsh ohm.")
UDF(open_circuit_voltage, OPEN_CIRCUIT_VOLTAGE, 5, "Single-diode open-circuit voltage in V; il A, i0 A, a V, rs ohm, rsh ohm.")
UDF(short_circuit_current, SHORT_CIRCUIT_CURRENT, 5, "Single-diode short-circuit current in A; il A, i0 A, a V, rs ohm, rsh ohm.")
UDF(max_power_point, MAX_POWER_POINT, M5, "Single-diode max power point; il A, i0 A, a V, rs ohm, rsh ohm. Row: v_mp V, i_mp A, p_mp W, i_sc A, v_oc V, fill_factor.")
