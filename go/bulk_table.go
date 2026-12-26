package solar

// bulkTable lists the functions of the Rust bulk table that this port has, in the order of that
// table. The functions that the Go port does not have (airmass_kasten1966, disc_kn, disc, delta_t,
// current_at_voltage, voltage_at_current, open_circuit_voltage, short_circuit_current) are not in it.
var bulkTable = [...]bulkFunction{
	{"sandia_module_temperature", 5, func(x *[bulkMaxInputs]float64) (float64, error) {
		return SandiaModuleTemperature(x[0], x[1], x[2], x[3], x[4])
	}},
	{"sandia_cell_temperature", 6, func(x *[bulkMaxInputs]float64) (float64, error) {
		return SandiaCellTemperature(x[0], x[1], x[2], x[3], x[4], x[5])
	}},
	{"faiman_temperature", 5, func(x *[bulkMaxInputs]float64) (float64, error) {
		return FaimanTemperature(x[0], x[1], x[2], x[3], x[4])
	}},
	{"pvsyst_temperature", 7, func(x *[bulkMaxInputs]float64) (float64, error) {
		return PvsystTemperature(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
	}},
	{"ross_temperature", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return RossTemperature(x[0], x[1], x[2]) }},
	{"noct_simple_temperature", 5, func(x *[bulkMaxInputs]float64) (float64, error) {
		return NoctSimpleTemperature(x[0], x[1], x[2], x[3], x[4])
	}},
	{"generic_linear_temperature", 7, func(x *[bulkMaxInputs]float64) (float64, error) {
		return GenericLinearTemperature(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
	}},
	{"haurwitz_ghi", 1, func(x *[bulkMaxInputs]float64) (float64, error) { return HaurwitzGhi(x[0]) }},
	{"clearness_index", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return ClearnessIndex(x[0], x[1], x[2]) }},
	{"erbs_diffuse_fraction", 1, func(x *[bulkMaxInputs]float64) (float64, error) { return ErbsDiffuseFraction(x[0]) }},
	{"boland_diffuse_fraction", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return BolandDiffuseFraction(x[0], x[1], x[2]) }},
	{"orgill_hollands_diffuse_fraction", 1, func(x *[bulkMaxInputs]float64) (float64, error) { return OrgillHollandsDiffuseFraction(x[0]) }},
	{"closure_dni", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return ClosureDni(x[0], x[1], x[2]) }},
	{"closure_ghi", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return ClosureGhi(x[0], x[1], x[2]) }},
	{"closure_dhi", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return ClosureDhi(x[0], x[1], x[2]) }},
	{"clearsky_index", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return ClearskyIndex(x[0], x[1], x[2]) }},
	{"cos_angle_of_incidence", 4, func(x *[bulkMaxInputs]float64) (float64, error) { return CosAngleOfIncidence(x[0], x[1], x[2], x[3]) }},
	{"relative_air_mass", 1, func(x *[bulkMaxInputs]float64) (float64, error) { return RelativeAirMass(x[0]) }},
	{"absolute_air_mass", 2, func(x *[bulkMaxInputs]float64) (float64, error) { return AbsoluteAirMass(x[0], x[1]) }},
	{"extraterrestrial_irradiance", 2, func(x *[bulkMaxInputs]float64) (float64, error) { return ExtraterrestrialIrradiance(x[0], x[1]) }},
	{"tracker_ideal_rotation", 4, func(x *[bulkMaxInputs]float64) (float64, error) { return TrackerIdealRotation(x[0], x[1], x[2], x[3]) }},
	{"profile_angle", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return ProfileAngle(x[0], x[1], x[2]) }},
	{"masking_angle", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return MaskingAngle(x[0], x[1], x[2]) }},
	{"row_shaded_fraction", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return RowShadedFraction(x[0], x[1], x[2]) }},
	{"masked_sky_view_factor", 2, func(x *[bulkMaxInputs]float64) (float64, error) { return MaskedSkyViewFactor(x[0], x[1]) }},
	{"ashrae_iam", 2, func(x *[bulkMaxInputs]float64) (float64, error) { return AshraeIam(x[0], x[1]) }},
	{"martin_ruiz_iam", 2, func(x *[bulkMaxInputs]float64) (float64, error) { return MartinRuizIam(x[0], x[1]) }},
	{"physical_iam", 4, func(x *[bulkMaxInputs]float64) (float64, error) { return PhysicalIam(x[0], x[1], x[2], x[3]) }},
	{"schlick_iam", 1, func(x *[bulkMaxInputs]float64) (float64, error) { return SchlickIam(x[0]) }},
	{"hour_angle", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return HourAngle(x[0], x[1], x[2]) }},
	{"sunset_hour_angle", 2, func(x *[bulkMaxInputs]float64) (float64, error) { return SunsetHourAngle(x[0], x[1]) }},
	{"daily_extraterrestrial_horizontal", 3, func(x *[bulkMaxInputs]float64) (float64, error) {
		return DailyExtraterrestrialHorizontal(x[0], x[1], x[2])
	}},
	{"isotropic_sky_diffuse", 2, func(x *[bulkMaxInputs]float64) (float64, error) { return IsotropicSkyDiffuse(x[0], x[1]) }},
	{"ground_diffuse", 3, func(x *[bulkMaxInputs]float64) (float64, error) { return GroundDiffuse(x[0], x[1], x[2]) }},
	{"beam_component", 5, func(x *[bulkMaxInputs]float64) (float64, error) { return BeamComponent(x[0], x[1], x[2], x[3], x[4]) }},
	{"hay_davies_sky_diffuse", 7, func(x *[bulkMaxInputs]float64) (float64, error) {
		return HayDaviesSkyDiffuse(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
	}},
	{"reindl_sky_diffuse", 8, func(x *[bulkMaxInputs]float64) (float64, error) {
		return ReindlSkyDiffuse(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
	}},
	{"klucher_sky_diffuse", 6, func(x *[bulkMaxInputs]float64) (float64, error) {
		return KlucherSkyDiffuse(x[0], x[1], x[2], x[3], x[4], x[5])
	}},
	{"king_sky_diffuse", 4, func(x *[bulkMaxInputs]float64) (float64, error) { return KingSkyDiffuse(x[0], x[1], x[2], x[3]) }},
	{"perez_sky_diffuse", 8, func(x *[bulkMaxInputs]float64) (float64, error) {
		return PerezSkyDiffuse(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
	}},
}
