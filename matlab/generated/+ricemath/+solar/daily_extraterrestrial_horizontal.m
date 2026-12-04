function [result, err] = daily_extraterrestrial_horizontal(latitude, declination, dni_extra)
%DAILY_EXTRATERRESTRIAL_HORIZONTAL  Solar daily extraterrestrial horizontal (ricemath.solar, C export rm_solar_daily_extraterrestrial_horizontal).
%   RESULT = ricemath.solar.daily_extraterrestrial_horizontal(LATITUDE, DECLINATION, DNI_EXTRA)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     latitude  degrees
%     declination  degrees
%     dni_extra  W/m^2
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'daily_extraterrestrial_horizontal', latitude, declination, dni_extra);
end
