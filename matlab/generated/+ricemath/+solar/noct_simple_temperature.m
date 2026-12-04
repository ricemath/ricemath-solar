function [result, err] = noct_simple_temperature(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance)
%NOCT_SIMPLE_TEMPERATURE  Solar noct simple temperature (ricemath.solar, C export rm_solar_noct_simple_temperature).
%   RESULT = ricemath.solar.noct_simple_temperature(POA_GLOBAL, TEMP_AIR, NOCT, MODULE_EFFICIENCY, TRANSMITTANCE_ABSORPTANCE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     poa_global  W/m^2
%     temp_air  degrees Celsius
%     noct  dimensionless, see docs/c-api.md
%     module_efficiency  dimensionless, see docs/c-api.md
%     transmittance_absorptance  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'noct_simple_temperature', poa_global, temp_air, noct, module_efficiency, transmittance_absorptance);
end
