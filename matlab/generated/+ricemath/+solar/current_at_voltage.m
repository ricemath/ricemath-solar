function [result, err] = current_at_voltage(v, il, i0, a, rs, rsh)
%CURRENT_AT_VOLTAGE  Solar current at voltage (ricemath.solar, C export rm_solar_current_at_voltage).
%   RESULT = ricemath.solar.current_at_voltage(V, IL, I0, A, RS, RSH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     v  dimensionless, see docs/c-api.md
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
  [result, err] = ricemath_solar_call(nargout, 'current_at_voltage', v, il, i0, a, rs, rsh);
end
