function [result, err] = ineichen_perez(zenith, air_mass, linke_turbidity, altitude, dni_extra)
%INEICHEN_PEREZ  Solar ineichen perez (ricemath.solar, C export rm_solar_ineichen_perez).
%   RESULT = ricemath.solar.ineichen_perez(ZENITH, AIR_MASS, LINKE_TURBIDITY, ALTITUDE, DNI_EXTRA)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     zenith  degrees
%     air_mass  dimensionless, see docs/c-api.md
%     linke_turbidity  dimensionless, see docs/c-api.md
%     altitude  m
%     dni_extra  W/m^2
%   Output: a struct with the fields ghi, dni, dhi.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'ineichen_perez', zenith, air_mass, linke_turbidity, altitude, dni_extra);
end
