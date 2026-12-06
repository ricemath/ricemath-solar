function [result, err] = sunset_hour_angle(latitude, declination)
%SUNSET_HOUR_ANGLE  Solar sunset hour angle (ricemath.solar, C export rm_solar_sunset_hour_angle).
%   RESULT = ricemath.solar.sunset_hour_angle(LATITUDE, DECLINATION)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     latitude  degrees
%     declination  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'sunset_hour_angle', latitude, declination);
end
