function [result, err] = hour_angle(hours_ut, longitude, equation_of_time)
%HOUR_ANGLE  Solar hour angle (ricemath.solar, C export rm_solar_hour_angle).
%   RESULT = ricemath.solar.hour_angle(HOURS_UT, LONGITUDE, EQUATION_OF_TIME)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     hours_ut  hours
%     longitude  degrees
%     equation_of_time  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'hour_angle', hours_ut, longitude, equation_of_time);
end
