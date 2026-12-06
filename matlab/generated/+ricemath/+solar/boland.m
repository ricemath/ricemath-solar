function [result, err] = boland(ghi, zenith, dni_extra, a, b)
%BOLAND  Solar boland (ricemath.solar, C export rm_solar_boland).
%   RESULT = ricemath.solar.boland(GHI, ZENITH, DNI_EXTRA, A, B)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     ghi  W/m^2
%     zenith  degrees
%     dni_extra  W/m^2
%     a  dimensionless, see docs/c-api.md
%     b  dimensionless, see docs/c-api.md
%   Output: a struct with the fields ghi, dni, dhi.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'boland', ghi, zenith, dni_extra, a, b);
end
