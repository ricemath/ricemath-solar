# Language function coverage

Each language offers solar calculations using its own names and number types. The table explains names that differ from the C interface. The remaining gaps are in `tools/language_gaps/LANGUAGE.txt`; the gate rejects new gaps and entries for functions that have since been added. The check reads source names, so the replay tests of each language still check the calculations. In this table, C names omit the common header prefix (including `solar_bulk` for bulk calls).

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

| language | function | reason |
|---|---|---|
| ada | `absolute_air_mass_f32` | the name is Absolute_Air_Mass in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `absolute_air_mass_f32_u` | the name is Absolute_Air_Mass, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `absolute_air_mass_propagate` | the name is Absolute_Air_Mass, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `absolute_air_mass_u` | the name is Absolute_Air_Mass, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `airmass_kasten1966_f32` | the name is Airmass_Kasten1966 in Generic_Models instantiated with Float (ada/src/ricemath_solar-disc.ads). |
| ada | `analytic_sun_position_f32` | the name is Analytic_Sun_Position in Generic_Models instantiated with Float (ada/src/ricemath_solar-position.ads). |
| ada | `analytic_sun_position_f32_u` | the name is Analytic_Sun_Position, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `analytic_sun_position_propagate` | the name is Analytic_Sun_Position, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `analytic_sun_position_u` | the name is Analytic_Sun_Position, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `ashrae_iam_f32` | the name is Ashrae_Iam in Generic_Models instantiated with Float (ada/src/ricemath_solar-iam.ads). |
| ada | `ashrae_iam_f32_u` | the name is Ashrae_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `ashrae_iam_propagate` | the name is Ashrae_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `ashrae_iam_u` | the name is Ashrae_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `beam_component_f32` | the name is Beam_Component in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `beam_component_f32_u` | the name is Beam_Component, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `beam_component_propagate` | the name is Beam_Component, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `beam_component_u` | the name is Beam_Component, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `boland_diffuse_fraction_f32` | the name is Boland_Diffuse_Fraction in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `boland_diffuse_fraction_f32_u` | the name is Boland_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `boland_diffuse_fraction_propagate` | the name is Boland_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `boland_diffuse_fraction_u` | the name is Boland_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `boland_f32` | the name is Boland in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `boland_f32_u` | the name is Boland, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `boland_propagate` | the name is Boland, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `boland_u` | the name is Boland, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `call` | The native Ada API uses statically instantiated Generic_Models and typed Result records, not the C runtime function table. The numeric C dispatch ABI requires linking the C library, which this Ada project does not link; call the typed model in an Ada array loop. |
| ada | `call_stats` | The C entry point consumes its runtime function identifier and a pointer-backed mutable rm_solar_bulk_stats record. Native Ada uses typed generic models without C registry linkage or the C statistics state ABI; compute statistics over the typed results. |
| ada | `clearness_index_f32` | the name is Clearness_Index in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `clearness_index_f32_u` | the name is Clearness_Index, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `clearness_index_propagate` | the name is Clearness_Index, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `clearness_index_u` | the name is Clearness_Index, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `clearsky_index_f32` | the name is Clearsky_Index in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `clearsky_index_f32_u` | the name is Clearsky_Index, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `clearsky_index_propagate` | the name is Clearsky_Index, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `clearsky_index_u` | the name is Clearsky_Index, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_dhi_f32` | the name is Closure_Dhi in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_dhi_f32_u` | the name is Closure_Dhi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_dhi_propagate` | the name is Closure_Dhi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_dhi_u` | the name is Closure_Dhi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_dni_f32` | the name is Closure_Dni in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_dni_f32_u` | the name is Closure_Dni, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_dni_propagate` | the name is Closure_Dni, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_dni_u` | the name is Closure_Dni, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_ghi_f32` | the name is Closure_Ghi in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_ghi_f32_u` | the name is Closure_Ghi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_ghi_propagate` | the name is Closure_Ghi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `closure_ghi_u` | the name is Closure_Ghi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `cos_angle_of_incidence_f32` | the name is Cos_Angle_Of_Incidence in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `cos_angle_of_incidence_f32_u` | the name is Cos_Angle_Of_Incidence, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `cos_angle_of_incidence_propagate` | the name is Cos_Angle_Of_Incidence, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `cos_angle_of_incidence_u` | the name is Cos_Angle_Of_Incidence, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `current_at_voltage_f32` | the name is Current_At_Voltage in Generic_Models instantiated with Float (ada/src/ricemath_solar-single_diode.ads). |
| ada | `daily_extraterrestrial_horizontal_f32` | the name is Daily_Extraterrestrial_Horizontal in Generic_Models instantiated with Float (ada/src/ricemath_solar-position.ads). |
| ada | `daily_extraterrestrial_horizontal_f32_u` | the name is Daily_Extraterrestrial_Horizontal, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `daily_extraterrestrial_horizontal_propagate` | the name is Daily_Extraterrestrial_Horizontal, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `daily_extraterrestrial_horizontal_u` | the name is Daily_Extraterrestrial_Horizontal, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `delta_t_f32_u` | the name is Delta_T, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-delta_t.ads). |
| ada | `delta_t_propagate` | the name is Delta_T, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-delta_t.ads). |
| ada | `delta_t_u` | the name is Delta_T, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-delta_t.ads). |
| ada | `desoto_parameters_f32` | the name is Desoto_Parameters in Generic_Models instantiated with Float (ada/src/ricemath_solar-single_diode.ads). |
| ada | `disc_f32` | the name is Disc in Generic_Models instantiated with Float (ada/src/ricemath_solar-disc.ads). |
| ada | `disc_kn_f32` | the name is Disc_Kn in Generic_Models instantiated with Float (ada/src/ricemath_solar-disc.ads). |
| ada | `erbs_diffuse_fraction_f32` | the name is Erbs_Diffuse_Fraction in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `erbs_diffuse_fraction_f32_u` | the name is Erbs_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `erbs_diffuse_fraction_propagate` | the name is Erbs_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `erbs_diffuse_fraction_u` | the name is Erbs_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `erbs_f32` | the name is Erbs in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `erbs_f32_u` | the name is Erbs, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `erbs_propagate` | the name is Erbs, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `erbs_u` | the name is Erbs, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `extraterrestrial_irradiance_f32` | the name is Extraterrestrial_Irradiance in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `extraterrestrial_irradiance_f32_u` | the name is Extraterrestrial_Irradiance, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `extraterrestrial_irradiance_propagate` | the name is Extraterrestrial_Irradiance, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `extraterrestrial_irradiance_u` | the name is Extraterrestrial_Irradiance, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `faiman_temperature_f32` | the name is Faiman_Temperature in Generic_Models instantiated with Float (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `faiman_temperature_f32_u` | the name is Faiman_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `faiman_temperature_propagate` | the name is Faiman_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `faiman_temperature_u` | the name is Faiman_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `function_id` | The numeric identifiers belong to the C runtime dispatch table. Native Ada Generic_Models instances have typed subprograms and no shared C registry or C library linkage; select the subprogram by its Ada name. |
| ada | `generic_linear_temperature_f32` | the name is Generic_Linear_Temperature in Generic_Models instantiated with Float (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `generic_linear_temperature_f32_u` | the name is Generic_Linear_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `generic_linear_temperature_propagate` | the name is Generic_Linear_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `generic_linear_temperature_u` | the name is Generic_Linear_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `ground_diffuse_f32` | the name is Ground_Diffuse in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `ground_diffuse_f32_u` | the name is Ground_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `ground_diffuse_propagate` | the name is Ground_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `ground_diffuse_u` | the name is Ground_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `haurwitz_ghi_f32` | the name is Haurwitz_Ghi in Generic_Models instantiated with Float (ada/src/ricemath_solar-clearsky.ads). |
| ada | `haurwitz_ghi_f32_u` | the name is Haurwitz_Ghi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-clearsky.ads). |
| ada | `haurwitz_ghi_propagate` | the name is Haurwitz_Ghi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-clearsky.ads). |
| ada | `haurwitz_ghi_u` | the name is Haurwitz_Ghi, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-clearsky.ads). |
| ada | `hay_davies_sky_diffuse_f32` | the name is Hay_Davies_Sky_Diffuse in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `hay_davies_sky_diffuse_f32_u` | the name is Hay_Davies_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `hay_davies_sky_diffuse_propagate` | the name is Hay_Davies_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `hay_davies_sky_diffuse_u` | the name is Hay_Davies_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `hour_angle_f32` | the name is Hour_Angle in Generic_Models instantiated with Float (ada/src/ricemath_solar-position.ads). |
| ada | `hour_angle_f32_u` | the name is Hour_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `hour_angle_propagate` | the name is Hour_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `hour_angle_u` | the name is Hour_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `ineichen_perez_f32` | the name is Ineichen_Perez in Generic_Models instantiated with Float (ada/src/ricemath_solar-clearsky.ads). |
| ada | `ineichen_perez_f32_u` | the name is Ineichen_Perez, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-clearsky.ads). |
| ada | `ineichen_perez_propagate` | the name is Ineichen_Perez, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-clearsky.ads). |
| ada | `ineichen_perez_u` | the name is Ineichen_Perez, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-clearsky.ads). |
| ada | `isotropic_sky_diffuse_f32` | the name is Isotropic_Sky_Diffuse in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `isotropic_sky_diffuse_f32_u` | the name is Isotropic_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `isotropic_sky_diffuse_propagate` | the name is Isotropic_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `isotropic_sky_diffuse_u` | the name is Isotropic_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `king_sky_diffuse_f32` | the name is King_Sky_Diffuse in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `king_sky_diffuse_f32_u` | the name is King_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `king_sky_diffuse_propagate` | the name is King_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `king_sky_diffuse_u` | the name is King_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `klucher_sky_diffuse_f32` | the name is Klucher_Sky_Diffuse in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `klucher_sky_diffuse_f32_u` | the name is Klucher_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `klucher_sky_diffuse_propagate` | the name is Klucher_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `klucher_sky_diffuse_u` | the name is Klucher_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `martin_ruiz_iam_f32` | the name is Martin_Ruiz_Iam in Generic_Models instantiated with Float (ada/src/ricemath_solar-iam.ads). |
| ada | `martin_ruiz_iam_f32_u` | the name is Martin_Ruiz_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `martin_ruiz_iam_propagate` | the name is Martin_Ruiz_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `martin_ruiz_iam_u` | the name is Martin_Ruiz_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `masked_sky_view_factor_f32` | the name is Masked_Sky_View_Factor in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `masked_sky_view_factor_f32_u` | the name is Masked_Sky_View_Factor, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `masked_sky_view_factor_propagate` | the name is Masked_Sky_View_Factor, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `masked_sky_view_factor_u` | the name is Masked_Sky_View_Factor, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `masking_angle_f32` | the name is Masking_Angle in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `masking_angle_f32_u` | the name is Masking_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `masking_angle_propagate` | the name is Masking_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `masking_angle_u` | the name is Masking_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `max_power_point_f32` | the name is Max_Power_Point in Generic_Models instantiated with Float (ada/src/ricemath_solar-single_diode.ads). |
| ada | `noct_simple_temperature_f32` | the name is Noct_Simple_Temperature in Generic_Models instantiated with Float (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `noct_simple_temperature_f32_u` | the name is Noct_Simple_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `noct_simple_temperature_propagate` | the name is Noct_Simple_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `noct_simple_temperature_u` | the name is Noct_Simple_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `open_circuit_voltage_f32` | the name is Open_Circuit_Voltage in Generic_Models instantiated with Float (ada/src/ricemath_solar-single_diode.ads). |
| ada | `orgill_hollands_diffuse_fraction_f32` | the name is Orgill_Hollands_Diffuse_Fraction in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `orgill_hollands_diffuse_fraction_f32_u` | the name is Orgill_Hollands_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `orgill_hollands_diffuse_fraction_propagate` | the name is Orgill_Hollands_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `orgill_hollands_diffuse_fraction_u` | the name is Orgill_Hollands_Diffuse_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `orgill_hollands_f32` | the name is Orgill_Hollands in Generic_Models instantiated with Float (ada/src/ricemath_solar-decomposition.ads). |
| ada | `orgill_hollands_f32_u` | the name is Orgill_Hollands, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `orgill_hollands_propagate` | the name is Orgill_Hollands, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `orgill_hollands_u` | the name is Orgill_Hollands, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-decomposition.ads). |
| ada | `perez_components_f32` | the name is Perez_Components in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `perez_components_propagate` | the name is Perez_Components, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `perez_components_u` | the name is Perez_Components, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `perez_sky_diffuse_f32` | the name is Perez_Sky_Diffuse in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `perez_sky_diffuse_f32_u` | the name is Perez_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `perez_sky_diffuse_propagate` | the name is Perez_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `perez_sky_diffuse_u` | the name is Perez_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `physical_iam_f32` | the name is Physical_Iam in Generic_Models instantiated with Float (ada/src/ricemath_solar-iam.ads). |
| ada | `physical_iam_f32_u` | the name is Physical_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `physical_iam_propagate` | the name is Physical_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `physical_iam_u` | the name is Physical_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `profile_angle_f32` | the name is Profile_Angle in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `profile_angle_f32_u` | the name is Profile_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `profile_angle_propagate` | the name is Profile_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `profile_angle_u` | the name is Profile_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `pvsyst_temperature_f32` | the name is Pvsyst_Temperature in Generic_Models instantiated with Float (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `pvsyst_temperature_f32_u` | the name is Pvsyst_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `pvsyst_temperature_propagate` | the name is Pvsyst_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `pvsyst_temperature_u` | the name is Pvsyst_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `reindl_sky_diffuse_f32` | the name is Reindl_Sky_Diffuse in Generic_Models instantiated with Float (ada/src/ricemath_solar-transposition.ads). |
| ada | `reindl_sky_diffuse_f32_u` | the name is Reindl_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `reindl_sky_diffuse_propagate` | the name is Reindl_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `reindl_sky_diffuse_u` | the name is Reindl_Sky_Diffuse, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-transposition.ads). |
| ada | `relative_air_mass_f32` | the name is Relative_Air_Mass in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `relative_air_mass_f32_u` | the name is Relative_Air_Mass, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `relative_air_mass_propagate` | the name is Relative_Air_Mass, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `relative_air_mass_u` | the name is Relative_Air_Mass, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `ross_temperature_f32` | the name is Ross_Temperature in Generic_Models instantiated with Float (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `ross_temperature_f32_u` | the name is Ross_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `ross_temperature_propagate` | the name is Ross_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `ross_temperature_u` | the name is Ross_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `row_shaded_fraction_f32` | the name is Row_Shaded_Fraction in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `row_shaded_fraction_f32_u` | the name is Row_Shaded_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `row_shaded_fraction_propagate` | the name is Row_Shaded_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `row_shaded_fraction_u` | the name is Row_Shaded_Fraction, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `sandia_cell_temperature_f32` | the name is Sandia_Cell_Temperature in Generic_Models instantiated with Float (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `sandia_cell_temperature_f32_u` | the name is Sandia_Cell_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `sandia_cell_temperature_propagate` | the name is Sandia_Cell_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `sandia_cell_temperature_u` | the name is Sandia_Cell_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `sandia_module_temperature_f32` | the name is Sandia_Module_Temperature in Generic_Models instantiated with Float (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `sandia_module_temperature_f32_u` | the name is Sandia_Module_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `sandia_module_temperature_propagate` | the name is Sandia_Module_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `sandia_module_temperature_u` | the name is Sandia_Module_Temperature, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-cell_temperature.ads). |
| ada | `sapm_iam_f32` | the name is Sapm_Iam in Generic_Models instantiated with Float (ada/src/ricemath_solar-iam.ads). |
| ada | `schlick_iam_f32` | the name is Schlick_Iam in Generic_Models instantiated with Float (ada/src/ricemath_solar-iam.ads). |
| ada | `schlick_iam_f32_u` | the name is Schlick_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `schlick_iam_propagate` | the name is Schlick_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `schlick_iam_u` | the name is Schlick_Iam, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-iam.ads). |
| ada | `short_circuit_current_f32` | the name is Short_Circuit_Current in Generic_Models instantiated with Float (ada/src/ricemath_solar-single_diode.ads). |
| ada | `solar_position_propagate` | the name is Solar_Position, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `solar_position_u` | the name is Solar_Position, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `spa_geocentric_propagate` | the name is Spa_Geocentric, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-spa_geocentric.ads). |
| ada | `spa_geocentric_u` | the name is Spa_Geocentric, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-spa_geocentric.ads). |
| ada | `spa_topocentric_propagate` | the name is Spa_Topocentric, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-spa_topocentric.ads). |
| ada | `spa_topocentric_u` | the name is Spa_Topocentric, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-spa_topocentric.ads). |
| ada | `stats_merge` | The C merge consumes opaque running-summary state in rm_solar_bulk_stats, produced by C bulk calls. Native Ada models do not link that C state ABI; an Ada result record cannot be passed as a C running summary. |
| ada | `sun_rise_transit_set_propagate` | the name is Sun_Rise_Transit_Set, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `sun_rise_transit_set_u` | the name is Sun_Rise_Transit_Set, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `sunset_hour_angle_f32` | the name is Sunset_Hour_Angle in Generic_Models instantiated with Float (ada/src/ricemath_solar-position.ads). |
| ada | `sunset_hour_angle_f32_u` | the name is Sunset_Hour_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `sunset_hour_angle_propagate` | the name is Sunset_Hour_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `sunset_hour_angle_u` | the name is Sunset_Hour_Angle, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-position.ads). |
| ada | `table_iam_f32` | the name is Table_Iam in Generic_Models instantiated with Float (ada/src/ricemath_solar-iam.ads). |
| ada | `tracker_ideal_rotation_f32` | the name is Tracker_Ideal_Rotation in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_ideal_rotation_f32_u` | the name is Tracker_Ideal_Rotation, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_ideal_rotation_propagate` | the name is Tracker_Ideal_Rotation, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_ideal_rotation_u` | the name is Tracker_Ideal_Rotation, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_rotation_f32` | the name is Tracker_Rotation in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_rotation_f32_u` | the name is Tracker_Rotation, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_rotation_propagate` | the name is Tracker_Rotation, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_rotation_u` | the name is Tracker_Rotation, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_surface_f32` | the name is Tracker_Surface in Generic_Models instantiated with Float (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_surface_f32_u` | the name is Tracker_Surface, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_surface_propagate` | the name is Tracker_Surface, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `tracker_surface_u` | the name is Tracker_Surface, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-geometry.ads). |
| ada | `unix_to_julian_day_propagate` | the name is Unix_To_Julian_Day, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-time.ads). |
| ada | `unix_to_julian_day_u` | the name is Unix_To_Julian_Day, the Measured overload; its result includes the gradient (ada/src/ricemath_solar-time.ads). |
| ada | `voltage_at_current_f32` | the name is Voltage_At_Current in Generic_Models instantiated with Float (ada/src/ricemath_solar-single_diode.ads). |
| csharp | `absolute_air_mass_u` | the name is AbsoluteAirMass, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `airmass_kasten1966_u` | the name is AirmassKasten1966, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `ashrae_iam_u` | the name is AshraeIam, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `beam_component_u` | the name is BeamComponent, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `boland_diffuse_fraction_u` | the name is BolandDiffuseFraction, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `clearness_index_u` | the name is ClearnessIndex, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `clearsky_index_u` | the name is ClearskyIndex, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `closure_dhi_u` | the name is ClosureDhi, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `closure_dni_u` | the name is ClosureDni, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `closure_ghi_u` | the name is ClosureGhi, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `cos_angle_of_incidence_u` | the name is CosAngleOfIncidence, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `daily_extraterrestrial_horizontal_u` | the name is DailyExtraterrestrialHorizontal, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `delta_t_u` | the name is DeltaT, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `erbs_diffuse_fraction_u` | the name is ErbsDiffuseFraction, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `extraterrestrial_irradiance_u` | the name is ExtraterrestrialIrradiance, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `faiman_temperature_u` | the name is FaimanTemperature, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `generic_linear_temperature_u` | the name is GenericLinearTemperature, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `ground_diffuse_u` | the name is GroundDiffuse, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `haurwitz_ghi_u` | the name is HaurwitzGhi, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `hay_davies_sky_diffuse_u` | the name is HayDaviesSkyDiffuse, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `hour_angle_u` | the name is HourAngle, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `isotropic_sky_diffuse_u` | the name is IsotropicSkyDiffuse, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `king_sky_diffuse_u` | the name is KingSkyDiffuse, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `klucher_sky_diffuse_u` | the name is KlucherSkyDiffuse, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `martin_ruiz_iam_u` | the name is MartinRuizIam, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `masked_sky_view_factor_u` | the name is MaskedSkyViewFactor, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `masking_angle_u` | the name is MaskingAngle, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `noct_simple_temperature_u` | the name is NoctSimpleTemperature, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `orgill_hollands_diffuse_fraction_u` | the name is OrgillHollandsDiffuseFraction, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `physical_iam_u` | the name is PhysicalIam, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `profile_angle_u` | the name is ProfileAngle, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `pvsyst_temperature_u` | the name is PvsystTemperature, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `reindl_sky_diffuse_u` | the name is ReindlSkyDiffuse, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `relative_air_mass_u` | the name is RelativeAirMass, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `ross_temperature_u` | the name is RossTemperature, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `row_shaded_fraction_u` | the name is RowShadedFraction, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `sandia_cell_temperature_u` | the name is SandiaCellTemperature, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `sandia_module_temperature_u` | the name is SandiaModuleTemperature, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `schlick_iam_u` | the name is SchlickIam, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `sunset_hour_angle_u` | the name is SunsetHourAngle, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `tracker_ideal_rotation_u` | the name is TrackerIdealRotation, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| csharp | `unix_to_julian_day_u` | the name is UnixToJulianDay, the Measured overload; the result includes a gradient (csharp/src/Solar.Uncertain.cs). |
| excel | `call_stats` | The C call takes pointer arrays and a mutable rm_solar_bulk_stats record, including pointers to histogram bins and groups. Office.js custom functions exchange cell values and rectangular arrays, which cannot carry C pointers or a mutable native statistics record. |
| excel | `function_id` | C bulk function identifiers identify the native C runtime dispatch table. Office.js calls the WebAssembly named methods, whose dispatch identifiers are a separate ABI; a C identifier cannot select a worksheet function. |
| excel | `stats_merge` | The C merge requires mutable pointer-backed statistics records and their opaque running-summary state. Worksheet values do not carry native pointers or mutable accumulator ownership; cell summaries alone cannot reconstruct that state. |
| excel-xll | `call_stats` | The C call requires pointer arrays and a mutable rm_solar_bulk_stats record containing histogram and group pointers. XLOPER12 worksheet arguments contain values or cell ranges, with no ownership contract for a persistent native accumulator. |
| excel-xll | `function_id` | The C identifier selects a native bulk dispatch entry. This XLL registers named, typed worksheet functions rather than a generic bulk dispatcher; a numeric C identifier is not a callable Excel function reference. |
| excel-xll | `stats_merge` | The C merge mutates a pointer-backed statistics record containing opaque running-summary state. XLOPER12 worksheet values have no native accumulator ownership or pointer representation; displayed summary cells are insufficient merge state. |
| go | `absolute_air_mass_f32_u` | the name is AbsoluteAirMassU[float32]; the function uses the Float type parameter (go/uncertain_smooth.go). |
| go | `airmass_kasten1966_f32` | the name is AirmassKasten1966[float32]; the function uses the Float type parameter (go/disc.go). |
| go | `analytic_sun_position_f32` | the name is AnalyticSunPosition[float32]; the function uses the Float type parameter (go/position.go). |
| go | `analytic_sun_position_f32_u` | the name is AnalyticSunPositionU[float32]; the function uses the Float type parameter (go/uncertain_angles.go). |
| go | `ashrae_iam_f32_u` | the name is AshraeIamU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `beam_component_f32_u` | the name is BeamComponentU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `boland_diffuse_fraction_f32` | the name is BolandDiffuseFraction[float32]; the function uses the Float type parameter (go/decomposition.go). |
| go | `boland_diffuse_fraction_f32_u` | the name is BolandDiffuseFractionU[float32]; the function uses the Float type parameter (go/uncertain_geometry.go). |
| go | `boland_f32` | the name is Boland[float32]; the function uses the Float type parameter (go/decomposition.go). |
| go | `boland_f32_u` | the name is BolandU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `clearness_index_f32_u` | the name is ClearnessIndexU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `clearsky_index_f32` | the name is ClearskyIndex[float32]; the function uses the Float type parameter (go/decomposition.go). |
| go | `clearsky_index_f32_u` | the name is ClearskyIndexU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `closure_dhi_f32` | the name is ClosureDhi[float32]; the function uses the Float type parameter (go/decomposition.go). |
| go | `closure_dhi_f32_u` | the name is ClosureDhiU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `closure_dni_f32` | the name is ClosureDni[float32]; the function uses the Float type parameter (go/decomposition.go). |
| go | `closure_dni_f32_u` | the name is ClosureDniU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `closure_ghi_f32` | the name is ClosureGhi[float32]; the function uses the Float type parameter (go/decomposition.go). |
| go | `closure_ghi_f32_u` | the name is ClosureGhiU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `cos_angle_of_incidence_f32_u` | the name is CosAngleOfIncidenceU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `current_at_voltage_f32` | the name is CurrentAtVoltage[float32]; the function uses the Float type parameter (go/single_diode.go). |
| go | `daily_extraterrestrial_horizontal_f32` | the name is DailyExtraterrestrialHorizontal[float32]; the function uses the Float type parameter (go/position.go). |
| go | `daily_extraterrestrial_horizontal_f32_u` | the name is DailyExtraterrestrialHorizontalU[float32]; the function uses the Float type parameter (go/uncertain_seams3.go). |
| go | `desoto_parameters_f32` | the name is DesotoParameters[float32]; the function uses the Float type parameter (go/single_diode.go). |
| go | `disc_f32` | the name is Disc[float32]; the function uses the Float type parameter (go/disc.go). |
| go | `disc_kn_f32` | the name is DiscKn[float32]; the function uses the Float type parameter (go/disc.go). |
| go | `erbs_diffuse_fraction_f32_u` | the name is ErbsDiffuseFractionU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `erbs_f32_u` | the name is ErbsU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `extraterrestrial_irradiance_f32_u` | the name is ExtraterrestrialIrradianceU[float32]; the function uses the Float type parameter (go/uncertain_smooth.go). |
| go | `faiman_temperature_f32_u` | the name is FaimanTemperatureU[float32]; the function uses the Float type parameter (go/uncertain_cell_temperature.go). |
| go | `generic_linear_temperature_f32` | the name is GenericLinearTemperature[float32]; the function uses the Float type parameter (go/cell_temperature.go). |
| go | `generic_linear_temperature_f32_u` | the name is GenericLinearTemperatureU[float32]; the function uses the Float type parameter (go/uncertain_cell_temperature.go). |
| go | `ground_diffuse_f32_u` | the name is GroundDiffuseU[float32]; the function uses the Float type parameter (go/uncertain_smooth.go). |
| go | `haurwitz_ghi_f32_u` | the name is HaurwitzGhiU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `hay_davies_sky_diffuse_f32_u` | the name is HayDaviesSkyDiffuseU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `hour_angle_f32` | the name is HourAngle[float32]; the function uses the Float type parameter (go/position.go). |
| go | `hour_angle_f32_u` | the name is HourAngleU[float32]; the function uses the Float type parameter (go/uncertain_seams3.go). |
| go | `ineichen_perez_f32_u` | the name is IneichenPerezU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `isotropic_sky_diffuse_f32_u` | the name is IsotropicSkyDiffuseU[float32]; the function uses the Float type parameter (go/uncertain_smooth.go). |
| go | `king_sky_diffuse_f32` | the name is KingSkyDiffuse[float32]; the function uses the Float type parameter (go/transposition.go). |
| go | `king_sky_diffuse_f32_u` | the name is KingSkyDiffuseU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `klucher_sky_diffuse_f32` | the name is KlucherSkyDiffuse[float32]; the function uses the Float type parameter (go/transposition.go). |
| go | `klucher_sky_diffuse_f32_u` | the name is KlucherSkyDiffuseU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `martin_ruiz_iam_f32_u` | the name is MartinRuizIamU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `masked_sky_view_factor_f32` | the name is MaskedSkyViewFactor[float32]; the function uses the Float type parameter (go/geometry.go). |
| go | `masked_sky_view_factor_f32_u` | the name is MaskedSkyViewFactorU[float32]; the function uses the Float type parameter (go/uncertain_smooth.go). |
| go | `masking_angle_f32` | the name is MaskingAngle[float32]; the function uses the Float type parameter (go/geometry.go). |
| go | `masking_angle_f32_u` | the name is MaskingAngleU[float32]; the function uses the Float type parameter (go/uncertain_geometry.go). |
| go | `max_power_point_f32` | the name is MaxPowerPoint[float32]; the function uses the Float type parameter (go/single_diode.go). |
| go | `noct_simple_temperature_f32` | the name is NoctSimpleTemperature[float32]; the function uses the Float type parameter (go/cell_temperature.go). |
| go | `noct_simple_temperature_f32_u` | the name is NoctSimpleTemperatureU[float32]; the function uses the Float type parameter (go/uncertain_cell_temperature.go). |
| go | `open_circuit_voltage_f32` | the name is OpenCircuitVoltage[float32]; the function uses the Float type parameter (go/single_diode.go). |
| go | `orgill_hollands_diffuse_fraction_f32` | the name is OrgillHollandsDiffuseFraction[float32]; the function uses the Float type parameter (go/decomposition.go). |
| go | `orgill_hollands_diffuse_fraction_f32_u` | the name is OrgillHollandsDiffuseFractionU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `orgill_hollands_f32` | the name is OrgillHollands[float32]; the function uses the Float type parameter (go/decomposition.go). |
| go | `orgill_hollands_f32_u` | the name is OrgillHollandsU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `panel_energy_day` | It gives a record of several results; the single functions that it joins are in this language (go/cgo/solarcgo_test.go lists the function with this reason). |
| go | `perez_components_f32` | the name is PerezComponents[float32]; the function uses the Float type parameter (go/perez.go). |
| go | `perez_sky_diffuse_f32` | the name is PerezSkyDiffuse[float32]; the function uses the Float type parameter (go/perez.go). |
| go | `physical_iam_f32_u` | the name is PhysicalIamU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `profile_angle_f32` | the name is ProfileAngle[float32]; the function uses the Float type parameter (go/geometry.go). |
| go | `profile_angle_f32_u` | the name is ProfileAngleU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `pvsyst_temperature_f32_u` | the name is PvsystTemperatureU[float32]; the function uses the Float type parameter (go/uncertain_cell_temperature.go). |
| go | `reindl_sky_diffuse_f32` | the name is ReindlSkyDiffuse[float32]; the function uses the Float type parameter (go/transposition.go). |
| go | `reindl_sky_diffuse_f32_u` | the name is ReindlSkyDiffuseU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `relative_air_mass_f32_u` | the name is RelativeAirMassU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `ross_temperature_f32` | the name is RossTemperature[float32]; the function uses the Float type parameter (go/cell_temperature.go). |
| go | `ross_temperature_f32_u` | the name is RossTemperatureU[float32]; the function uses the Float type parameter (go/uncertain_cell_temperature.go). |
| go | `row_shaded_fraction_f32` | the name is RowShadedFraction[float32]; the function uses the Float type parameter (go/geometry.go). |
| go | `row_shaded_fraction_f32_u` | the name is RowShadedFractionU[float32]; the function uses the Float type parameter (go/uncertain_seams2.go). |
| go | `sandia_cell_temperature_f32_u` | the name is SandiaCellTemperatureU[float32]; the function uses the Float type parameter (go/uncertain_cell_temperature.go). |
| go | `sandia_module_temperature_f32_u` | the name is SandiaModuleTemperatureU[float32]; the function uses the Float type parameter (go/uncertain_cell_temperature.go). |
| go | `sapm_iam_f32` | the name is SapmIam[float32]; the function uses the Float type parameter (go/iam.go). |
| go | `schlick_iam_f32` | the name is SchlickIam[float32]; the function uses the Float type parameter (go/iam.go). |
| go | `schlick_iam_f32_u` | the name is SchlickIamU[float32]; the function uses the Float type parameter (go/uncertain_seams.go). |
| go | `short_circuit_current_f32` | the name is ShortCircuitCurrent[float32]; the function uses the Float type parameter (go/single_diode.go). |
| go | `sunset_hour_angle_f32` | the name is sunsetHourAngle[float32]; the function uses the Float type parameter (go/position.go). |
| go | `sunset_hour_angle_f32_u` | the name is SunsetHourAngleU[float32]; the function uses the Float type parameter (go/uncertain_seams3.go). |
| go | `table_iam_f32` | the name is TableIam[float32]; the function uses the Float type parameter (go/iam.go). |
| go | `tracker_ideal_rotation_f32` | the name is TrackerIdealRotation[float32]; the function uses the Float type parameter (go/geometry.go). |
| go | `tracker_ideal_rotation_f32_u` | the name is TrackerIdealRotationU[float32]; the function uses the Float type parameter (go/uncertain_geometry.go). |
| go | `tracker_rotation_f32` | the name is TrackerRotation[float32]; the function uses the Float type parameter (go/geometry.go). |
| go | `tracker_rotation_f32_u` | the name is TrackerRotationU[float32]; the function uses the Float type parameter (go/uncertain_seams3.go). |
| go | `tracker_surface_f32` | the name is TrackerSurface[float32]; the function uses the Float type parameter (go/geometry.go). |
| go | `tracker_surface_f32_u` | the name is TrackerSurfaceU[float32]; the function uses the Float type parameter (go/uncertain_angles.go). |
| go | `voltage_at_current_f32` | the name is VoltageAtCurrent[float32]; the function uses the Float type parameter (go/single_diode.go). |
| java | `absolute_air_mass_u` | the name is absoluteAirMass, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `airmass_kasten1966_u` | the name is airmassKasten1966, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `ashrae_iam_u` | the name is ashraeIam, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `beam_component_u` | the name is beamComponent, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `boland_diffuse_fraction_u` | the name is bolandDiffuseFraction, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `clearness_index_u` | the name is clearnessIndex, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `clearsky_index_u` | the name is clearskyIndex, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `closure_dhi_u` | the name is closureDhi, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `closure_dni_u` | the name is closureDni, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `closure_ghi_u` | the name is closureGhi, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `cos_angle_of_incidence_u` | the name is cosAngleOfIncidence, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `daily_extraterrestrial_horizontal_u` | the name is dailyExtraterrestrialHorizontal, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `delta_t_u` | the name is deltaT, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `erbs_diffuse_fraction_u` | the name is erbsDiffuseFraction, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `extraterrestrial_irradiance_u` | the name is extraterrestrialIrradiance, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `faiman_temperature_u` | the name is faimanTemperature, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `generic_linear_temperature_u` | the name is genericLinearTemperature, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `ground_diffuse_u` | the name is groundDiffuse, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `haurwitz_ghi_u` | the name is haurwitzGhi, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `hay_davies_sky_diffuse_u` | the name is hayDaviesSkyDiffuse, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `hour_angle_u` | the name is hourAngle, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `isotropic_sky_diffuse_u` | the name is isotropicSkyDiffuse, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `king_sky_diffuse_u` | the name is kingSkyDiffuse, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `klucher_sky_diffuse_u` | the name is klucherSkyDiffuse, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `martin_ruiz_iam_u` | the name is martinRuizIam, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `masked_sky_view_factor_u` | the name is maskedSkyViewFactor, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `masking_angle_u` | the name is maskingAngle, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `noct_simple_temperature_u` | the name is noctSimpleTemperature, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `orgill_hollands_diffuse_fraction_u` | the name is orgillHollandsDiffuseFraction, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `physical_iam_u` | the name is physicalIam, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `profile_angle_u` | the name is profileAngle, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `pvsyst_temperature_u` | the name is pvsystTemperature, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `reindl_sky_diffuse_u` | the name is reindlSkyDiffuse, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `relative_air_mass_u` | the name is relativeAirMass, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `ross_temperature_u` | the name is rossTemperature, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `row_shaded_fraction_u` | the name is rowShadedFraction, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `sandia_cell_temperature_u` | the name is sandiaCellTemperature, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `sandia_module_temperature_u` | the name is sandiaModuleTemperature, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `schlick_iam_u` | the name is schlickIam, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `sunset_hour_angle_u` | the name is sunsetHourAngle, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `tracker_ideal_rotation_u` | the name is trackerIdealRotation, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| java | `unix_to_julian_day_u` | the name is unixToJulianDay, the Measured overload; the result includes a gradient (java/src/main/java/com/ricemath/solar/Solar.java). |
| matlab | `absolute_air_mass_f32` | the name is ricemath.solar.absolute_air_mass with single inputs (matlab/src/mex_core.c). |
| matlab | `absolute_air_mass_propagate` | the name is ricemath.solar.absolute_air_mass with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `absolute_air_mass_u` | the name is ricemath.solar.absolute_air_mass with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `airmass_kasten1966_f32` | the name is ricemath.solar.airmass_kasten1966 with single inputs (matlab/src/mex_core.c). |
| matlab | `airmass_kasten1966_propagate` | the name is ricemath.solar.airmass_kasten1966 with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `airmass_kasten1966_u` | the name is ricemath.solar.airmass_kasten1966 with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `analytic_sun_position_f32` | the name is ricemath.solar.analytic_sun_position with single inputs (matlab/src/mex_core.c). |
| matlab | `analytic_sun_position_propagate` | the name is ricemath.solar.analytic_sun_position with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `analytic_sun_position_u` | the name is ricemath.solar.analytic_sun_position with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `ashrae_iam_f32` | the name is ricemath.solar.ashrae_iam with single inputs (matlab/src/mex_core.c). |
| matlab | `ashrae_iam_propagate` | the name is ricemath.solar.ashrae_iam with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `ashrae_iam_u` | the name is ricemath.solar.ashrae_iam with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `beam_component_f32` | the name is ricemath.solar.beam_component with single inputs (matlab/src/mex_core.c). |
| matlab | `beam_component_propagate` | the name is ricemath.solar.beam_component with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `beam_component_u` | the name is ricemath.solar.beam_component with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `boland_diffuse_fraction_f32` | the name is ricemath.solar.boland_diffuse_fraction with single inputs (matlab/src/mex_core.c). |
| matlab | `boland_diffuse_fraction_propagate` | the name is ricemath.solar.boland_diffuse_fraction with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `boland_diffuse_fraction_u` | the name is ricemath.solar.boland_diffuse_fraction with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `boland_f32` | the name is ricemath.solar.boland with single inputs (matlab/src/mex_core.c). |
| matlab | `boland_propagate` | the name is ricemath.solar.boland with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `boland_u` | the name is ricemath.solar.boland with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `clearness_index_f32` | the name is ricemath.solar.clearness_index with single inputs (matlab/src/mex_core.c). |
| matlab | `clearness_index_propagate` | the name is ricemath.solar.clearness_index with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `clearness_index_u` | the name is ricemath.solar.clearness_index with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `clearsky_index_f32` | the name is ricemath.solar.clearsky_index with single inputs (matlab/src/mex_core.c). |
| matlab | `clearsky_index_propagate` | the name is ricemath.solar.clearsky_index with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `clearsky_index_u` | the name is ricemath.solar.clearsky_index with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `closure_dhi_f32` | the name is ricemath.solar.closure_dhi with single inputs (matlab/src/mex_core.c). |
| matlab | `closure_dhi_propagate` | the name is ricemath.solar.closure_dhi with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `closure_dhi_u` | the name is ricemath.solar.closure_dhi with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `closure_dni_f32` | the name is ricemath.solar.closure_dni with single inputs (matlab/src/mex_core.c). |
| matlab | `closure_dni_propagate` | the name is ricemath.solar.closure_dni with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `closure_dni_u` | the name is ricemath.solar.closure_dni with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `closure_ghi_f32` | the name is ricemath.solar.closure_ghi with single inputs (matlab/src/mex_core.c). |
| matlab | `closure_ghi_propagate` | the name is ricemath.solar.closure_ghi with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `closure_ghi_u` | the name is ricemath.solar.closure_ghi with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `cos_angle_of_incidence_f32` | the name is ricemath.solar.cos_angle_of_incidence with single inputs (matlab/src/mex_core.c). |
| matlab | `cos_angle_of_incidence_propagate` | the name is ricemath.solar.cos_angle_of_incidence with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `cos_angle_of_incidence_u` | the name is ricemath.solar.cos_angle_of_incidence with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `current_at_voltage_f32` | the name is ricemath.solar.current_at_voltage with single inputs (matlab/src/mex_core.c). |
| matlab | `daily_extraterrestrial_horizontal_f32` | the name is ricemath.solar.daily_extraterrestrial_horizontal with single inputs (matlab/src/mex_core.c). |
| matlab | `daily_extraterrestrial_horizontal_propagate` | the name is ricemath.solar.daily_extraterrestrial_horizontal with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `daily_extraterrestrial_horizontal_u` | the name is ricemath.solar.daily_extraterrestrial_horizontal with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `delta_t_f32` | the name is ricemath.solar.delta_t with single inputs (matlab/src/mex_core.c). |
| matlab | `delta_t_propagate` | the name is ricemath.solar.delta_t with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `delta_t_u` | the name is ricemath.solar.delta_t with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `desoto_parameters_f32` | the name is ricemath.solar.desoto_parameters with single inputs (matlab/src/mex_core.c). |
| matlab | `disc_f32` | the name is ricemath.solar.disc with single inputs (matlab/src/mex_core.c). |
| matlab | `disc_kn_f32` | the name is ricemath.solar.disc_kn with single inputs (matlab/src/mex_core.c). |
| matlab | `erbs_diffuse_fraction_f32` | the name is ricemath.solar.erbs_diffuse_fraction with single inputs (matlab/src/mex_core.c). |
| matlab | `erbs_diffuse_fraction_propagate` | the name is ricemath.solar.erbs_diffuse_fraction with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `erbs_diffuse_fraction_u` | the name is ricemath.solar.erbs_diffuse_fraction with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `erbs_f32` | the name is ricemath.solar.erbs with single inputs (matlab/src/mex_core.c). |
| matlab | `erbs_propagate` | the name is ricemath.solar.erbs with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `erbs_u` | the name is ricemath.solar.erbs with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `extraterrestrial_irradiance_f32` | the name is ricemath.solar.extraterrestrial_irradiance with single inputs (matlab/src/mex_core.c). |
| matlab | `extraterrestrial_irradiance_propagate` | the name is ricemath.solar.extraterrestrial_irradiance with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `extraterrestrial_irradiance_u` | the name is ricemath.solar.extraterrestrial_irradiance with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `faiman_temperature_f32` | the name is ricemath.solar.faiman_temperature with single inputs (matlab/src/mex_core.c). |
| matlab | `faiman_temperature_propagate` | the name is ricemath.solar.faiman_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `faiman_temperature_u` | the name is ricemath.solar.faiman_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `generic_linear_temperature_f32` | the name is ricemath.solar.generic_linear_temperature with single inputs (matlab/src/mex_core.c). |
| matlab | `generic_linear_temperature_propagate` | the name is ricemath.solar.generic_linear_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `generic_linear_temperature_u` | the name is ricemath.solar.generic_linear_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `ground_diffuse_f32` | the name is ricemath.solar.ground_diffuse with single inputs (matlab/src/mex_core.c). |
| matlab | `ground_diffuse_propagate` | the name is ricemath.solar.ground_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `ground_diffuse_u` | the name is ricemath.solar.ground_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `haurwitz_ghi_f32` | the name is ricemath.solar.haurwitz_ghi with single inputs (matlab/src/mex_core.c). |
| matlab | `haurwitz_ghi_propagate` | the name is ricemath.solar.haurwitz_ghi with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `haurwitz_ghi_u` | the name is ricemath.solar.haurwitz_ghi with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `hay_davies_sky_diffuse_f32` | the name is ricemath.solar.hay_davies_sky_diffuse with single inputs (matlab/src/mex_core.c). |
| matlab | `hay_davies_sky_diffuse_propagate` | the name is ricemath.solar.hay_davies_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `hay_davies_sky_diffuse_u` | the name is ricemath.solar.hay_davies_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `hour_angle_f32` | the name is ricemath.solar.hour_angle with single inputs (matlab/src/mex_core.c). |
| matlab | `hour_angle_propagate` | the name is ricemath.solar.hour_angle with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `hour_angle_u` | the name is ricemath.solar.hour_angle with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `ineichen_perez_f32` | the name is ricemath.solar.ineichen_perez with single inputs (matlab/src/mex_core.c). |
| matlab | `ineichen_perez_propagate` | the name is ricemath.solar.ineichen_perez with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `ineichen_perez_u` | the name is ricemath.solar.ineichen_perez with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `isotropic_sky_diffuse_f32` | the name is ricemath.solar.isotropic_sky_diffuse with single inputs (matlab/src/mex_core.c). |
| matlab | `isotropic_sky_diffuse_propagate` | the name is ricemath.solar.isotropic_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `isotropic_sky_diffuse_u` | the name is ricemath.solar.isotropic_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `king_sky_diffuse_f32` | the name is ricemath.solar.king_sky_diffuse with single inputs (matlab/src/mex_core.c). |
| matlab | `king_sky_diffuse_propagate` | the name is ricemath.solar.king_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `king_sky_diffuse_u` | the name is ricemath.solar.king_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `klucher_sky_diffuse_f32` | the name is ricemath.solar.klucher_sky_diffuse with single inputs (matlab/src/mex_core.c). |
| matlab | `klucher_sky_diffuse_propagate` | the name is ricemath.solar.klucher_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `klucher_sky_diffuse_u` | the name is ricemath.solar.klucher_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `martin_ruiz_iam_f32` | the name is ricemath.solar.martin_ruiz_iam with single inputs (matlab/src/mex_core.c). |
| matlab | `martin_ruiz_iam_propagate` | the name is ricemath.solar.martin_ruiz_iam with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `martin_ruiz_iam_u` | the name is ricemath.solar.martin_ruiz_iam with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `masked_sky_view_factor_f32` | the name is ricemath.solar.masked_sky_view_factor with single inputs (matlab/src/mex_core.c). |
| matlab | `masked_sky_view_factor_propagate` | the name is ricemath.solar.masked_sky_view_factor with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `masked_sky_view_factor_u` | the name is ricemath.solar.masked_sky_view_factor with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `masking_angle_f32` | the name is ricemath.solar.masking_angle with single inputs (matlab/src/mex_core.c). |
| matlab | `masking_angle_propagate` | the name is ricemath.solar.masking_angle with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `masking_angle_u` | the name is ricemath.solar.masking_angle with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `max_power_point_f32` | the name is ricemath.solar.max_power_point with single inputs (matlab/src/mex_core.c). |
| matlab | `noct_simple_temperature_f32` | the name is ricemath.solar.noct_simple_temperature with single inputs (matlab/src/mex_core.c). |
| matlab | `noct_simple_temperature_propagate` | the name is ricemath.solar.noct_simple_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `noct_simple_temperature_u` | the name is ricemath.solar.noct_simple_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `open_circuit_voltage_f32` | the name is ricemath.solar.open_circuit_voltage with single inputs (matlab/src/mex_core.c). |
| matlab | `orgill_hollands_diffuse_fraction_f32` | the name is ricemath.solar.orgill_hollands_diffuse_fraction with single inputs (matlab/src/mex_core.c). |
| matlab | `orgill_hollands_diffuse_fraction_propagate` | the name is ricemath.solar.orgill_hollands_diffuse_fraction with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `orgill_hollands_diffuse_fraction_u` | the name is ricemath.solar.orgill_hollands_diffuse_fraction with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `orgill_hollands_f32` | the name is ricemath.solar.orgill_hollands with single inputs (matlab/src/mex_core.c). |
| matlab | `orgill_hollands_propagate` | the name is ricemath.solar.orgill_hollands with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `orgill_hollands_u` | the name is ricemath.solar.orgill_hollands with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `perez_components_f32` | the name is ricemath.solar.perez_components with single inputs (matlab/src/mex_core.c). |
| matlab | `perez_components_propagate` | the name is ricemath.solar.perez_components with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `perez_components_u` | the name is ricemath.solar.perez_components with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `perez_sky_diffuse_f32` | the name is ricemath.solar.perez_sky_diffuse with single inputs (matlab/src/mex_core.c). |
| matlab | `perez_sky_diffuse_propagate` | the name is ricemath.solar.perez_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `perez_sky_diffuse_u` | the name is ricemath.solar.perez_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `physical_iam_f32` | the name is ricemath.solar.physical_iam with single inputs (matlab/src/mex_core.c). |
| matlab | `physical_iam_propagate` | the name is ricemath.solar.physical_iam with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `physical_iam_u` | the name is ricemath.solar.physical_iam with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `profile_angle_f32` | the name is ricemath.solar.profile_angle with single inputs (matlab/src/mex_core.c). |
| matlab | `profile_angle_propagate` | the name is ricemath.solar.profile_angle with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `profile_angle_u` | the name is ricemath.solar.profile_angle with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `pvsyst_temperature_f32` | the name is ricemath.solar.pvsyst_temperature with single inputs (matlab/src/mex_core.c). |
| matlab | `pvsyst_temperature_propagate` | the name is ricemath.solar.pvsyst_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `pvsyst_temperature_u` | the name is ricemath.solar.pvsyst_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `reindl_sky_diffuse_f32` | the name is ricemath.solar.reindl_sky_diffuse with single inputs (matlab/src/mex_core.c). |
| matlab | `reindl_sky_diffuse_propagate` | the name is ricemath.solar.reindl_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `reindl_sky_diffuse_u` | the name is ricemath.solar.reindl_sky_diffuse with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `relative_air_mass_f32` | the name is ricemath.solar.relative_air_mass with single inputs (matlab/src/mex_core.c). |
| matlab | `relative_air_mass_propagate` | the name is ricemath.solar.relative_air_mass with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `relative_air_mass_u` | the name is ricemath.solar.relative_air_mass with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `ross_temperature_f32` | the name is ricemath.solar.ross_temperature with single inputs (matlab/src/mex_core.c). |
| matlab | `ross_temperature_propagate` | the name is ricemath.solar.ross_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `ross_temperature_u` | the name is ricemath.solar.ross_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `row_shaded_fraction_f32` | the name is ricemath.solar.row_shaded_fraction with single inputs (matlab/src/mex_core.c). |
| matlab | `row_shaded_fraction_propagate` | the name is ricemath.solar.row_shaded_fraction with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `row_shaded_fraction_u` | the name is ricemath.solar.row_shaded_fraction with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sandia_cell_temperature_f32` | the name is ricemath.solar.sandia_cell_temperature with single inputs (matlab/src/mex_core.c). |
| matlab | `sandia_cell_temperature_propagate` | the name is ricemath.solar.sandia_cell_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sandia_cell_temperature_u` | the name is ricemath.solar.sandia_cell_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sandia_module_temperature_f32` | the name is ricemath.solar.sandia_module_temperature with single inputs (matlab/src/mex_core.c). |
| matlab | `sandia_module_temperature_propagate` | the name is ricemath.solar.sandia_module_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sandia_module_temperature_u` | the name is ricemath.solar.sandia_module_temperature with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sapm_iam_f32` | the name is ricemath.solar.sapm_iam with single inputs (matlab/src/mex_core.c). |
| matlab | `schlick_iam_f32` | the name is ricemath.solar.schlick_iam with single inputs (matlab/src/mex_core.c). |
| matlab | `schlick_iam_propagate` | the name is ricemath.solar.schlick_iam with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `schlick_iam_u` | the name is ricemath.solar.schlick_iam with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `short_circuit_current_f32` | the name is ricemath.solar.short_circuit_current with single inputs (matlab/src/mex_core.c). |
| matlab | `solar_position_propagate` | the name is ricemath.solar.solar_position with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `solar_position_u` | the name is ricemath.solar.solar_position with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `spa_geocentric_propagate` | the name is ricemath.solar.spa_geocentric with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `spa_geocentric_u` | the name is ricemath.solar.spa_geocentric with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `spa_topocentric_propagate` | the name is ricemath.solar.spa_topocentric with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `spa_topocentric_u` | the name is ricemath.solar.spa_topocentric with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sun_rise_transit_set_propagate` | the name is ricemath.solar.sun_rise_transit_set with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sun_rise_transit_set_u` | the name is ricemath.solar.sun_rise_transit_set with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sunset_hour_angle_f32` | the name is ricemath.solar.sunset_hour_angle with single inputs (matlab/src/mex_core.c). |
| matlab | `sunset_hour_angle_propagate` | the name is ricemath.solar.sunset_hour_angle with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `sunset_hour_angle_u` | the name is ricemath.solar.sunset_hour_angle with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `table_iam_f32` | the name is ricemath.solar.table_iam with single inputs (matlab/src/mex_core.c). |
| matlab | `tracker_ideal_rotation_f32` | the name is ricemath.solar.tracker_ideal_rotation with single inputs (matlab/src/mex_core.c). |
| matlab | `tracker_ideal_rotation_propagate` | the name is ricemath.solar.tracker_ideal_rotation with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `tracker_ideal_rotation_u` | the name is ricemath.solar.tracker_ideal_rotation with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `tracker_rotation_f32` | the name is ricemath.solar.tracker_rotation with single inputs (matlab/src/mex_core.c). |
| matlab | `tracker_rotation_propagate` | the name is ricemath.solar.tracker_rotation with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `tracker_rotation_u` | the name is ricemath.solar.tracker_rotation with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `tracker_surface_f32` | the name is ricemath.solar.tracker_surface with single inputs (matlab/src/mex_core.c). |
| matlab | `tracker_surface_propagate` | the name is ricemath.solar.tracker_surface with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `tracker_surface_u` | the name is ricemath.solar.tracker_surface with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `unix_to_julian_day_propagate` | the name is ricemath.solar.unix_to_julian_day with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `unix_to_julian_day_u` | the name is ricemath.solar.unix_to_julian_day with measured inputs; the result includes a gradient (matlab/src/ricemath_solar_measured.m). |
| matlab | `voltage_at_current_f32` | the name is ricemath.solar.voltage_at_current with single inputs (matlab/src/mex_core.c). |
| perl | `absolute_air_mass_propagate` | the name is absolute_air_mass with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `absolute_air_mass_u` | the name is absolute_air_mass with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `airmass_kasten1966_propagate` | the name is airmass_kasten1966 with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `airmass_kasten1966_u` | the name is airmass_kasten1966 with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `analytic_sun_position_propagate` | the name is analytic_sun_position with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `analytic_sun_position_u` | the name is analytic_sun_position with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `ashrae_iam_propagate` | the name is ashrae_iam with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `ashrae_iam_u` | the name is ashrae_iam with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `beam_component_propagate` | the name is beam_component with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `beam_component_u` | the name is beam_component with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `boland_diffuse_fraction_propagate` | the name is boland_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `boland_diffuse_fraction_u` | the name is boland_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `boland_propagate` | the name is boland with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `boland_u` | the name is boland with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `clearness_index_propagate` | the name is clearness_index with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `clearness_index_u` | the name is clearness_index with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `clearsky_index_propagate` | the name is clearsky_index with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `clearsky_index_u` | the name is clearsky_index with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `closure_dhi_propagate` | the name is closure_dhi with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `closure_dhi_u` | the name is closure_dhi with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `closure_dni_propagate` | the name is closure_dni with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `closure_dni_u` | the name is closure_dni with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `closure_ghi_propagate` | the name is closure_ghi with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `closure_ghi_u` | the name is closure_ghi with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `cos_angle_of_incidence_propagate` | the name is cos_angle_of_incidence with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `cos_angle_of_incidence_u` | the name is cos_angle_of_incidence with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `daily_extraterrestrial_horizontal_propagate` | the name is daily_extraterrestrial_horizontal with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `daily_extraterrestrial_horizontal_u` | the name is daily_extraterrestrial_horizontal with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `delta_t_propagate` | the name is delta_t with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `delta_t_u` | the name is delta_t with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `erbs_diffuse_fraction_propagate` | the name is erbs_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `erbs_diffuse_fraction_u` | the name is erbs_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `erbs_propagate` | the name is erbs with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `erbs_u` | the name is erbs with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `extraterrestrial_irradiance_propagate` | the name is extraterrestrial_irradiance with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `extraterrestrial_irradiance_u` | the name is extraterrestrial_irradiance with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `faiman_temperature_propagate` | the name is faiman_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `faiman_temperature_u` | the name is faiman_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `generic_linear_temperature_propagate` | the name is generic_linear_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `generic_linear_temperature_u` | the name is generic_linear_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `ground_diffuse_propagate` | the name is ground_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `ground_diffuse_u` | the name is ground_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `haurwitz_ghi_propagate` | the name is haurwitz_ghi with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `haurwitz_ghi_u` | the name is haurwitz_ghi with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `hay_davies_sky_diffuse_propagate` | the name is hay_davies_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `hay_davies_sky_diffuse_u` | the name is hay_davies_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `hour_angle_propagate` | the name is hour_angle with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `hour_angle_u` | the name is hour_angle with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `ineichen_perez_propagate` | the name is ineichen_perez with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `ineichen_perez_u` | the name is ineichen_perez with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `isotropic_sky_diffuse_propagate` | the name is isotropic_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `isotropic_sky_diffuse_u` | the name is isotropic_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `king_sky_diffuse_propagate` | the name is king_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `king_sky_diffuse_u` | the name is king_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `klucher_sky_diffuse_propagate` | the name is klucher_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `klucher_sky_diffuse_u` | the name is klucher_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `martin_ruiz_iam_propagate` | the name is martin_ruiz_iam with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `martin_ruiz_iam_u` | the name is martin_ruiz_iam with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `masked_sky_view_factor_propagate` | the name is masked_sky_view_factor with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `masked_sky_view_factor_u` | the name is masked_sky_view_factor with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `masking_angle_propagate` | the name is masking_angle with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `masking_angle_u` | the name is masking_angle with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `noct_simple_temperature_propagate` | the name is noct_simple_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `noct_simple_temperature_u` | the name is noct_simple_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `orgill_hollands_diffuse_fraction_propagate` | the name is orgill_hollands_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `orgill_hollands_diffuse_fraction_u` | the name is orgill_hollands_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `orgill_hollands_propagate` | the name is orgill_hollands with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `orgill_hollands_u` | the name is orgill_hollands with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `perez_components_propagate` | the name is perez_components with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `perez_components_u` | the name is perez_components with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `perez_sky_diffuse_propagate` | the name is perez_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `perez_sky_diffuse_u` | the name is perez_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `physical_iam_propagate` | the name is physical_iam with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `physical_iam_u` | the name is physical_iam with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `profile_angle_propagate` | the name is profile_angle with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `profile_angle_u` | the name is profile_angle with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `pvsyst_temperature_propagate` | the name is pvsyst_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `pvsyst_temperature_u` | the name is pvsyst_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `reindl_sky_diffuse_propagate` | the name is reindl_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `reindl_sky_diffuse_u` | the name is reindl_sky_diffuse with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `relative_air_mass_propagate` | the name is relative_air_mass with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `relative_air_mass_u` | the name is relative_air_mass with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `ross_temperature_propagate` | the name is ross_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `ross_temperature_u` | the name is ross_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `row_shaded_fraction_propagate` | the name is row_shaded_fraction with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `row_shaded_fraction_u` | the name is row_shaded_fraction with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `sandia_cell_temperature_propagate` | the name is sandia_cell_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `sandia_cell_temperature_u` | the name is sandia_cell_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `sandia_module_temperature_propagate` | the name is sandia_module_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `sandia_module_temperature_u` | the name is sandia_module_temperature with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `schlick_iam_propagate` | the name is schlick_iam with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `schlick_iam_u` | the name is schlick_iam with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `solar_position_propagate` | the name is solar_position with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `solar_position_u` | the name is solar_position with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `spa_geocentric_propagate` | the name is spa_geocentric with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `spa_geocentric_u` | the name is spa_geocentric with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `sun_rise_transit_set_propagate` | the name is sun_rise_transit_set with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `sun_rise_transit_set_u` | the name is sun_rise_transit_set with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `sunset_hour_angle_propagate` | the name is sunset_hour_angle with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `sunset_hour_angle_u` | the name is sunset_hour_angle with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `tracker_ideal_rotation_propagate` | the name is tracker_ideal_rotation with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `tracker_ideal_rotation_u` | the name is tracker_ideal_rotation with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `tracker_rotation_propagate` | the name is tracker_rotation with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `tracker_rotation_u` | the name is tracker_rotation with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `tracker_surface_propagate` | the name is tracker_surface with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `tracker_surface_u` | the name is tracker_surface with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `unix_to_julian_day_propagate` | the name is unix_to_julian_day with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| perl | `unix_to_julian_day_u` | the name is unix_to_julian_day with measured inputs; uncertainty uses the C propagation call (perl/lib/Math/RiceMath/Solar/Measured.pm). |
| r | `absolute_air_mass_u` | the name is absolute_air_mass with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `airmass_kasten1966_u` | the name is airmass_kasten1966 with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `analytic_sun_position_u` | the name is analytic_sun_position with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `ashrae_iam_u` | the name is ashrae_iam with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `beam_component_u` | the name is beam_component with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `boland_diffuse_fraction_u` | the name is boland_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `boland_u` | the name is boland with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `clearness_index_u` | the name is clearness_index with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `clearsky_index_u` | the name is clearsky_index with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `closure_dhi_u` | the name is closure_dhi with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `closure_dni_u` | the name is closure_dni with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `closure_ghi_u` | the name is closure_ghi with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `cos_angle_of_incidence_u` | the name is cos_angle_of_incidence with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `daily_extraterrestrial_horizontal_u` | the name is daily_extraterrestrial_horizontal with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `delta_t_u` | the name is delta_t with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `erbs_diffuse_fraction_u` | the name is erbs_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `erbs_u` | the name is erbs with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `extraterrestrial_irradiance_u` | the name is extraterrestrial_irradiance with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `faiman_temperature_u` | the name is faiman_temperature with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `generic_linear_temperature_u` | the name is generic_linear_temperature with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `ground_diffuse_u` | the name is ground_diffuse with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `haurwitz_ghi_u` | the name is haurwitz_ghi with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `hay_davies_sky_diffuse_u` | the name is hay_davies_sky_diffuse with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `hour_angle_u` | the name is hour_angle with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `ineichen_perez_u` | the name is ineichen_perez with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `isotropic_sky_diffuse_u` | the name is isotropic_sky_diffuse with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `king_sky_diffuse_u` | the name is king_sky_diffuse with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `klucher_sky_diffuse_u` | the name is klucher_sky_diffuse with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `martin_ruiz_iam_u` | the name is martin_ruiz_iam with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `masked_sky_view_factor_u` | the name is masked_sky_view_factor with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `masking_angle_u` | the name is masking_angle with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `noct_simple_temperature_u` | the name is noct_simple_temperature with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `orgill_hollands_diffuse_fraction_u` | the name is orgill_hollands_diffuse_fraction with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `orgill_hollands_u` | the name is orgill_hollands with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `perez_components_u` | the name is perez_components with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `perez_sky_diffuse_u` | the name is perez_sky_diffuse with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `physical_iam_u` | the name is physical_iam with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `profile_angle_u` | the name is profile_angle with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `pvsyst_temperature_u` | the name is pvsyst_temperature with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `reindl_sky_diffuse_u` | the name is reindl_sky_diffuse with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `relative_air_mass_u` | the name is relative_air_mass with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `ross_temperature_u` | the name is ross_temperature with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `row_shaded_fraction_u` | the name is row_shaded_fraction with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `sandia_cell_temperature_u` | the name is sandia_cell_temperature with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `sandia_module_temperature_u` | the name is sandia_module_temperature with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `schlick_iam_u` | the name is schlick_iam with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `solar_position_u` | the name is solar_position with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `spa_geocentric_u` | the name is spa_geocentric with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `sun_rise_transit_set_u` | the name is sun_rise_transit_set with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `sunset_hour_angle_u` | the name is sunset_hour_angle with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `tracker_ideal_rotation_u` | the name is tracker_ideal_rotation with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `tracker_rotation_u` | the name is tracker_rotation with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `tracker_surface_u` | the name is tracker_surface with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| r | `unix_to_julian_day_u` | the name is unix_to_julian_day with measured inputs; uncertainty uses the C propagation call (r/R/uncertain.R). |
| wasm | `absolute_air_mass_f32` | the name is solar.f32.absoluteAirMass (wasm/js/solar.js precision dispatch). |
| wasm | `airmass_kasten1966_f32` | the name is solar.f32.airmassKasten1966 (wasm/js/solar.js precision dispatch). |
| wasm | `analytic_sun_position_f32` | the name is solar.f32.analyticSunPosition (wasm/js/solar.js precision dispatch). |
| wasm | `ashrae_iam_f32` | the name is solar.f32.ashraeIam (wasm/js/solar.js precision dispatch). |
| wasm | `ashrae_iam_u` | the name is solar.f64.ashraeIam with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `beam_component_f32` | the name is solar.f32.beamComponent (wasm/js/solar.js precision dispatch). |
| wasm | `beam_component_u` | the name is solar.f64.beamComponent with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `boland_diffuse_fraction_f32` | the name is solar.f32.bolandDiffuseFraction (wasm/js/solar.js precision dispatch). |
| wasm | `boland_f32` | the name is solar.f32.boland (wasm/js/solar.js precision dispatch). |
| wasm | `boland_u` | the name is solar.f64.boland with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `clearness_index_f32` | the name is solar.f32.clearnessIndex (wasm/js/solar.js precision dispatch). |
| wasm | `clearness_index_u` | the name is solar.f64.clearnessIndex with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `clearsky_index_f32` | the name is solar.f32.clearskyIndex (wasm/js/solar.js precision dispatch). |
| wasm | `clearsky_index_u` | the name is solar.f64.clearskyIndex with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `closure_dhi_f32` | the name is solar.f32.closureDhi (wasm/js/solar.js precision dispatch). |
| wasm | `closure_dhi_u` | the name is solar.f64.closureDhi with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `closure_dni_f32` | the name is solar.f32.closureDni (wasm/js/solar.js precision dispatch). |
| wasm | `closure_dni_u` | the name is solar.f64.closureDni with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `closure_ghi_f32` | the name is solar.f32.closureGhi (wasm/js/solar.js precision dispatch). |
| wasm | `closure_ghi_u` | the name is solar.f64.closureGhi with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `cos_angle_of_incidence_f32` | the name is solar.f32.cosAngleOfIncidence (wasm/js/solar.js precision dispatch). |
| wasm | `current_at_voltage_f32` | the name is solar.f32.currentAtVoltage (wasm/js/solar.js precision dispatch). |
| wasm | `daily_extraterrestrial_horizontal_f32` | the name is solar.f32.dailyExtraterrestrialHorizontal (wasm/js/solar.js precision dispatch). |
| wasm | `delta_t_f32` | the name is solar.f32.deltaT (wasm/js/solar.js precision dispatch). |
| wasm | `delta_t_u` | the name is solar.f64.deltaT with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `desoto_parameters_f32` | the name is solar.f32.desotoParameters (wasm/js/solar.js precision dispatch). |
| wasm | `disc_f32` | the name is solar.f32.disc (wasm/js/solar.js precision dispatch). |
| wasm | `disc_kn_f32` | the name is solar.f32.discKn (wasm/js/solar.js precision dispatch). |
| wasm | `erbs_diffuse_fraction_f32` | the name is solar.f32.erbsDiffuseFraction (wasm/js/solar.js precision dispatch). |
| wasm | `erbs_u` | the name is solar.f64.erbs with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `extraterrestrial_irradiance_f32` | the name is solar.f32.extraterrestrialIrradiance (wasm/js/solar.js precision dispatch). |
| wasm | `faiman_temperature_f32` | the name is solar.f32.faimanTemperature (wasm/js/solar.js precision dispatch). |
| wasm | `generic_linear_temperature_f32` | the name is solar.f32.genericLinearTemperature (wasm/js/solar.js precision dispatch). |
| wasm | `ground_diffuse_f32` | the name is solar.f32.groundDiffuse (wasm/js/solar.js precision dispatch). |
| wasm | `ground_diffuse_u` | the name is solar.f64.groundDiffuse with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `haurwitz_ghi_f32` | the name is solar.f32.haurwitzGhi (wasm/js/solar.js precision dispatch). |
| wasm | `haurwitz_ghi_u` | the name is solar.f64.haurwitzGhi with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `hay_davies_sky_diffuse_f32` | the name is solar.f32.hayDaviesSkyDiffuse (wasm/js/solar.js precision dispatch). |
| wasm | `hour_angle_f32` | the name is solar.f32.hourAngle (wasm/js/solar.js precision dispatch). |
| wasm | `hour_angle_u` | the name is solar.f64.hourAngle with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `ineichen_perez_f32` | the name is solar.f32.ineichenPerez (wasm/js/solar.js precision dispatch). |
| wasm | `ineichen_perez_u` | the name is solar.f64.ineichenPerez with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `isotropic_sky_diffuse_f32` | the name is solar.f32.isotropicSkyDiffuse (wasm/js/solar.js precision dispatch). |
| wasm | `king_sky_diffuse_f32` | the name is solar.f32.kingSkyDiffuse (wasm/js/solar.js precision dispatch). |
| wasm | `klucher_sky_diffuse_f32` | the name is solar.f32.klucherSkyDiffuse (wasm/js/solar.js precision dispatch). |
| wasm | `martin_ruiz_iam_f32` | the name is solar.f32.martinRuizIam (wasm/js/solar.js precision dispatch). |
| wasm | `martin_ruiz_iam_u` | the name is solar.f64.martinRuizIam with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `masked_sky_view_factor_f32` | the name is solar.f32.maskedSkyViewFactor (wasm/js/solar.js precision dispatch). |
| wasm | `masking_angle_f32` | the name is solar.f32.maskingAngle (wasm/js/solar.js precision dispatch). |
| wasm | `masking_angle_u` | the name is solar.f64.maskingAngle with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `max_power_point_f32` | the name is solar.f32.maxPowerPoint (wasm/js/solar.js precision dispatch). |
| wasm | `noct_simple_temperature_f32` | the name is solar.f32.noctSimpleTemperature (wasm/js/solar.js precision dispatch). |
| wasm | `open_circuit_voltage_f32` | the name is solar.f32.openCircuitVoltage (wasm/js/solar.js precision dispatch). |
| wasm | `orgill_hollands_diffuse_fraction_f32` | the name is solar.f32.orgillHollandsDiffuseFraction (wasm/js/solar.js precision dispatch). |
| wasm | `orgill_hollands_f32` | the name is solar.f32.orgillHollands (wasm/js/solar.js precision dispatch). |
| wasm | `orgill_hollands_u` | the name is solar.f64.orgillHollands with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `perez_components_f32` | the name is solar.f32.perezComponents (wasm/js/solar.js precision dispatch). |
| wasm | `perez_sky_diffuse_f32` | the name is solar.f32.perezSkyDiffuse (wasm/js/solar.js precision dispatch). |
| wasm | `physical_iam_f32` | the name is solar.f32.physicalIam (wasm/js/solar.js precision dispatch). |
| wasm | `physical_iam_u` | the name is solar.f64.physicalIam with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `profile_angle_f32` | the name is solar.f32.profileAngle (wasm/js/solar.js precision dispatch). |
| wasm | `profile_angle_u` | the name is solar.f64.profileAngle with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `pvsyst_temperature_f32` | the name is solar.f32.pvsystTemperature (wasm/js/solar.js precision dispatch). |
| wasm | `reindl_sky_diffuse_f32` | the name is solar.f32.reindlSkyDiffuse (wasm/js/solar.js precision dispatch). |
| wasm | `relative_air_mass_f32` | the name is solar.f32.relativeAirMass (wasm/js/solar.js precision dispatch). |
| wasm | `ross_temperature_f32` | the name is solar.f32.rossTemperature (wasm/js/solar.js precision dispatch). |
| wasm | `row_shaded_fraction_f32` | the name is solar.f32.rowShadedFraction (wasm/js/solar.js precision dispatch). |
| wasm | `sandia_cell_temperature_f32` | the name is solar.f32.sandiaCellTemperature (wasm/js/solar.js precision dispatch). |
| wasm | `sandia_module_temperature_f32` | the name is solar.f32.sandiaModuleTemperature (wasm/js/solar.js precision dispatch). |
| wasm | `sapm_iam_f32` | the name is solar.f32.sapmIam (wasm/js/solar.js precision dispatch). |
| wasm | `schlick_iam_f32` | the name is solar.f32.schlickIam (wasm/js/solar.js precision dispatch). |
| wasm | `schlick_iam_u` | the name is solar.f64.schlickIam with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `short_circuit_current_f32` | the name is solar.f32.shortCircuitCurrent (wasm/js/solar.js precision dispatch). |
| wasm | `solar_position_u` | the name is solar.f64.solarPosition with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `spa_geocentric_u` | the name is solar.f64.spaGeocentric with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `sunset_hour_angle_f32` | the name is solar.f32.sunsetHourAngle (wasm/js/solar.js precision dispatch). |
| wasm | `table_iam_f32` | the name is solar.f32.tableIam (wasm/js/solar.js precision dispatch). |
| wasm | `tracker_ideal_rotation_f32` | the name is solar.f32.trackerIdealRotation (wasm/js/solar.js precision dispatch). |
| wasm | `tracker_rotation_f32` | the name is solar.f32.trackerRotation (wasm/js/solar.js precision dispatch). |
| wasm | `tracker_surface_f32` | the name is solar.f32.trackerSurface (wasm/js/solar.js precision dispatch). |
| wasm | `tracker_surface_u` | the name is solar.f64.trackerSurface with measured inputs; the result includes a gradient (wasm/src/propagate.rs). |
| wasm | `voltage_at_current_f32` | the name is solar.f32.voltageAtCurrent (wasm/js/solar.js precision dispatch). |

| wasm | `*_ratio` | the forms of this language come with its own task |
| wasm | `*_i64` | the forms of this language come with its own task |
| wasm | `julian_day_f32` | the forms of this language come with its own task |
| wasm | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| go | `*_ratio` | the forms of this language come with its own task |
| go | `*_i64` | the forms of this language come with its own task |
| go | `julian_day_f32` | the forms of this language come with its own task |
| go | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| ada | `*_ratio` | the forms of this language come with its own task |
| ada | `*_i64` | the forms of this language come with its own task |
| ada | `julian_day_f32` | the forms of this language come with its own task |
| ada | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| r | `*_ratio` | the forms of this language come with its own task |
| r | `*_i64` | the forms of this language come with its own task |
| r | `julian_day_f32` | the forms of this language come with its own task |
| r | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| java | `*_ratio` | the forms of this language come with its own task |
| java | `*_i64` | the forms of this language come with its own task |
| java | `julian_day_f32` | the forms of this language come with its own task |
| java | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| csharp | `*_ratio` | the forms of this language come with its own task |
| csharp | `*_i64` | the forms of this language come with its own task |
| csharp | `julian_day_f32` | the forms of this language come with its own task |
| csharp | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| fortran | `*_ratio` | the forms of this language come with its own task |
| fortran | `*_i64` | the forms of this language come with its own task |
| fortran | `julian_day_f32` | the forms of this language come with its own task |
| fortran | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| cobol | `*_ratio` | the forms of this language come with its own task |
| cobol | `*_i64` | the forms of this language come with its own task |
| cobol | `julian_day_f32` | the forms of this language come with its own task |
| cobol | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| perl | `*_ratio` | the forms of this language come with its own task |
| perl | `*_i64` | the forms of this language come with its own task |
| perl | `julian_day_f32` | the forms of this language come with its own task |
| perl | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| matlab | `*_ratio` | the forms of this language come with its own task |
| matlab | `*_i64` | the forms of this language come with its own task |
| matlab | `julian_day_f32` | the forms of this language come with its own task |
| matlab | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| excel | `*_ratio` | the forms of this language come with its own task |
| excel | `*_i64` | the forms of this language come with its own task |
| excel | `julian_day_f32` | the forms of this language come with its own task |
| excel | `unix_to_julian_day_f32` | the forms of this language come with its own task |
| excel-xll | `*_ratio` | the forms of this language come with its own task |
| excel-xll | `*_i64` | the forms of this language come with its own task |
| excel-xll | `julian_day_f32` | the forms of this language come with its own task |
| excel-xll | `unix_to_julian_day_f32` | the forms of this language come with its own task |
