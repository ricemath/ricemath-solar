function [result, err] = solar_position(jd, delta_t, site)
%SOLAR_POSITION  Solar solar position (ricemath.solar, C export rm_solar_solar_position).
%   RESULT = ricemath.solar.solar_position(JD, DELTA_T, SITE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     jd  days
%     delta_t  s
%     site  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%   SITE is a vector in this field order:
%     latitude
%     longitude
%     elevation
%     pressure
%     temperature
%     atmospheric_refraction
%   Output: a struct with the fields hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth.
%   A single input is converted to double (no _f32 export).
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'solar_position', jd, delta_t, site);
end
