function [result, err] = closure_ghi(dni, dhi, zenith)
%CLOSURE_GHI  Solar closure ghi (ricemath.solar, C export rm_solar_closure_ghi).
%   RESULT = ricemath.solar.closure_ghi(DNI, DHI, ZENITH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     dni  W/m^2
%     dhi  W/m^2
%     zenith  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'closure_ghi', dni, dhi, zenith);
end
