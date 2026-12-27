function [result, err] = panel_energy_day(year, month, day, utc_offset_hours, site, panel, sky, steps)
%PANEL_ENERGY_DAY  Solar panel energy day (ricemath.solar, C export rm_solar_panel_energy_day).
%   RESULT = ricemath.solar.panel_energy_day(YEAR, MONTH, DAY, UTC_OFFSET_HOURS, SITE, PANEL, SKY, STEPS)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     year  dimensionless, see docs/c-api.md
%     month  dimensionless, see docs/c-api.md
%     day  dimensionless, see docs/c-api.md
%     utc_offset_hours  dimensionless, see docs/c-api.md
%     site  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%     panel  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%     sky  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%     steps  dimensionless, see docs/c-api.md
%   SITE is a vector in this field order:
%     latitude
%     longitude
%     elevation
%     pressure
%     temperature
%     atmospheric_refraction
%   PANEL is a vector in this field order:
%     tilt
%     azimuth
%     area_m2
%     efficiency
%   SKY is a vector in this field order:
%     linke_turbidity
%     albedo
%     solar_constant
%     delta_t
%   Output: a struct with the fields beam, sky_diffuse, ground_reflected, plane_energy, horizontal_energy, peak_irradiance, peak_hour, sun_hours, output_kwh, has_peak_hour.
%   A single input is converted to double (no _f32 export).
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'panel_energy_day', year, month, day, utc_offset_hours, site, panel, sky, steps);
end
