function [result, err] = max_power_point(il, i0, a, rs, rsh)
%MAX_POWER_POINT  Solar max power point (ricemath.solar, C export rm_solar_max_power_point).
%   RESULT = ricemath.solar.max_power_point(IL, I0, A, RS, RSH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     il  dimensionless, see docs/c-api.md
%     i0  dimensionless, see docs/c-api.md
%     a  dimensionless, see docs/c-api.md
%     rs  dimensionless, see docs/c-api.md
%     rsh  dimensionless, see docs/c-api.md
%   Output: a struct with the fields v_mp, i_mp, p_mp, i_sc, v_oc, fill_factor.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'max_power_point', il, i0, a, rs, rsh);
end
