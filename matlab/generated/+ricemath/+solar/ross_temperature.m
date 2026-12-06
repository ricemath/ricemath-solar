function [result, err] = ross_temperature(poa_global, temp_air, noct)
%ROSS_TEMPERATURE  Solar ross temperature (ricemath.solar, C export rm_solar_ross_temperature).
%   RESULT = ricemath.solar.ross_temperature(POA_GLOBAL, TEMP_AIR, NOCT)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     poa_global  W/m^2
%     temp_air  degrees Celsius
%     noct  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'ross_temperature', poa_global, temp_air, noct);
end
