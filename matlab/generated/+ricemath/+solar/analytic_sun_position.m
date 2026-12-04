function [result, err] = analytic_sun_position(latitude, declination, hour_angle)
%ANALYTIC_SUN_POSITION  Solar analytic sun position (ricemath.solar, C export rm_solar_analytic_sun_position).
%   RESULT = ricemath.solar.analytic_sun_position(LATITUDE, DECLINATION, HOUR_ANGLE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     latitude  degrees
%     declination  degrees
%     hour_angle  degrees
%   Output: a struct with the fields zenith, azimuth.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'analytic_sun_position', latitude, declination, hour_angle);
end
