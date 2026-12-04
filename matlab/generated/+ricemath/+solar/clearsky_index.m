function [result, err] = clearsky_index(ghi, clearsky_ghi, max_index)
%CLEARSKY_INDEX  Solar clearsky index (ricemath.solar, C export rm_solar_clearsky_index).
%   RESULT = ricemath.solar.clearsky_index(GHI, CLEARSKY_GHI, MAX_INDEX)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     ghi  W/m^2
%     clearsky_ghi  W/m^2
%     max_index  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'clearsky_index', ghi, clearsky_ghi, max_index);
end
