function [result, err] = sandia_module_temperature(poa_global, temp_air, wind_speed, a, b)
%SANDIA_MODULE_TEMPERATURE  Solar sandia module temperature (ricemath.solar, C export rm_solar_sandia_module_temperature).
%   RESULT = ricemath.solar.sandia_module_temperature(POA_GLOBAL, TEMP_AIR, WIND_SPEED, A, B)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     poa_global  W/m^2
%     temp_air  degrees Celsius
%     wind_speed  m/s
%     a  dimensionless, see docs/c-api.md
%     b  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'sandia_module_temperature', poa_global, temp_air, wind_speed, a, b);
end
