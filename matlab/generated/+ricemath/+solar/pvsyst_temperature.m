function [result, err] = pvsyst_temperature(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption)
%PVSYST_TEMPERATURE  Solar pvsyst temperature (ricemath.solar, C export rm_solar_pvsyst_temperature).
%   RESULT = ricemath.solar.pvsyst_temperature(POA_GLOBAL, TEMP_AIR, WIND_SPEED, U_C, U_V, MODULE_EFFICIENCY, ALPHA_ABSORPTION)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     poa_global  W/m^2
%     temp_air  degrees Celsius
%     wind_speed  m/s
%     u_c  dimensionless, see docs/c-api.md
%     u_v  dimensionless, see docs/c-api.md
%     module_efficiency  dimensionless, see docs/c-api.md
%     alpha_absorption  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'pvsyst_temperature', poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption);
end
