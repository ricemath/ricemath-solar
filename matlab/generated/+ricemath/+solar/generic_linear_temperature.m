function [result, err] = generic_linear_temperature(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance)
%GENERIC_LINEAR_TEMPERATURE  Solar generic linear temperature (ricemath.solar, C export rm_solar_generic_linear_temperature).
%   RESULT = ricemath.solar.generic_linear_temperature(POA_GLOBAL, TEMP_AIR, WIND_SPEED, U_CONST, DU_WIND, MODULE_EFFICIENCY, ABSORPTANCE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     poa_global  W/m^2
%     temp_air  degrees Celsius
%     wind_speed  m/s
%     u_const  dimensionless, see docs/c-api.md
%     du_wind  dimensionless, see docs/c-api.md
%     module_efficiency  dimensionless, see docs/c-api.md
%     absorptance  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'generic_linear_temperature', poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance);
end
