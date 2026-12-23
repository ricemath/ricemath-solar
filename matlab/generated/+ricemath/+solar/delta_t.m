function [result, err] = delta_t(year)
%DELTA_T  Solar delta t (ricemath.solar, C export rm_solar_delta_t).
%   RESULT = ricemath.solar.delta_t(YEAR)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     year  decimal year, finite in [-2000, 6000]
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'delta_t', year);
end
