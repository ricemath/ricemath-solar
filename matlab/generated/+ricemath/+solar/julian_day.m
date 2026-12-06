function [result, err] = julian_day(year, month, day)
%JULIAN_DAY  Solar julian day (ricemath.solar, C export rm_solar_julian_day).
%   RESULT = ricemath.solar.julian_day(YEAR, MONTH, DAY)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     year  dimensionless, see docs/c-api.md
%     month  dimensionless, see docs/c-api.md
%     day  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input is converted to double (no _f32 export).
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'julian_day', year, month, day);
end
