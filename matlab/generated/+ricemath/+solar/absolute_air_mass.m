function [result, err] = absolute_air_mass(relative_air_mass, pressure)
%ABSOLUTE_AIR_MASS  Solar absolute air mass (ricemath.solar, C export rm_solar_absolute_air_mass).
%   RESULT = ricemath.solar.absolute_air_mass(RELATIVE_AIR_MASS, PRESSURE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     relative_air_mass  dimensionless, see docs/c-api.md
%     pressure  Pa
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'absolute_air_mass', relative_air_mass, pressure);
end
