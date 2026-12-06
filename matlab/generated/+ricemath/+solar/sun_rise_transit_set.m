function [result, err] = sun_rise_transit_set(jd_0h_ut, delta_t, site)
%SUN_RISE_TRANSIT_SET  Solar sun rise transit set (ricemath.solar, C export rm_solar_sun_rise_transit_set).
%   RESULT = ricemath.solar.sun_rise_transit_set(JD_0H_UT, DELTA_T, SITE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     jd_0h_ut  days
%     delta_t  s
%     site  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%   SITE is a vector in this field order:
%     latitude
%     longitude
%     elevation
%     pressure
%     temperature
%     atmospheric_refraction
%   Output: a struct with the fields transit, sunrise, sunset.
%   A single input is converted to double (no _f32 export).
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'sun_rise_transit_set', jd_0h_ut, delta_t, site);
end
