function [result, err] = unix_to_julian_day(seconds)
%UNIX_TO_JULIAN_DAY  Solar unix to julian day (ricemath.solar, C export rm_solar_unix_to_julian_day).
%   RESULT = ricemath.solar.unix_to_julian_day(SECONDS)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     seconds  s
%   Output: an array of the input shape.
%   A single input is converted to double (no _f32 export).
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'unix_to_julian_day', seconds);
end
