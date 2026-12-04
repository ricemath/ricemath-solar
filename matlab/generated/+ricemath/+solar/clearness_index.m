function [result, err] = clearness_index(ghi, zenith, dni_extra)
%CLEARNESS_INDEX  Solar clearness index (ricemath.solar, C export rm_solar_clearness_index).
%   RESULT = ricemath.solar.clearness_index(GHI, ZENITH, DNI_EXTRA)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     ghi  W/m^2
%     zenith  degrees
%     dni_extra  W/m^2
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'clearness_index', ghi, zenith, dni_extra);
end
