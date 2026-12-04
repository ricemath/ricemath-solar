function [result, err] = relative_air_mass(zenith)
%RELATIVE_AIR_MASS  Solar relative air mass (ricemath.solar, C export rm_solar_relative_air_mass).
%   RESULT = ricemath.solar.relative_air_mass(ZENITH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     zenith  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'relative_air_mass', zenith);
end
