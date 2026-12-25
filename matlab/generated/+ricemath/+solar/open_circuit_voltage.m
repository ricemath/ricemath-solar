function [result, err] = open_circuit_voltage(il, i0, a, rs, rsh)
%OPEN_CIRCUIT_VOLTAGE  Solar open circuit voltage (ricemath.solar, C export rm_solar_open_circuit_voltage).
%   RESULT = ricemath.solar.open_circuit_voltage(IL, I0, A, RS, RSH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     il  dimensionless, see docs/c-api.md
%     i0  dimensionless, see docs/c-api.md
%     a  dimensionless, see docs/c-api.md
%     rs  dimensionless, see docs/c-api.md
%     rsh  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'open_circuit_voltage', il, i0, a, rs, rsh);
end
