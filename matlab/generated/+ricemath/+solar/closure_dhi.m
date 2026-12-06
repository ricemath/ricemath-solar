function [result, err] = closure_dhi(ghi, dni, zenith)
%CLOSURE_DHI  Solar closure dhi (ricemath.solar, C export rm_solar_closure_dhi).
%   RESULT = ricemath.solar.closure_dhi(GHI, DNI, ZENITH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     ghi  W/m^2
%     dni  W/m^2
%     zenith  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'closure_dhi', ghi, dni, zenith);
end
