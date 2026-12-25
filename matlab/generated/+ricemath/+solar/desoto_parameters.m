function [result, err] = desoto_parameters(s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt)
%DESOTO_PARAMETERS  Solar desoto parameters (ricemath.solar, C export rm_solar_desoto_parameters).
%   RESULT = ricemath.solar.desoto_parameters(S, T_CELL, ALPHA_SC, A_REF, IL_REF, I0_REF, RSH_REF, RS, EG_REF, DEG_DT)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     s  dimensionless, see docs/c-api.md
%     t_cell  dimensionless, see docs/c-api.md
%     alpha_sc  dimensionless, see docs/c-api.md
%     a_ref  dimensionless, see docs/c-api.md
%     il_ref  dimensionless, see docs/c-api.md
%     i0_ref  dimensionless, see docs/c-api.md
%     rsh_ref  dimensionless, see docs/c-api.md
%     rs  dimensionless, see docs/c-api.md
%     eg_ref  dimensionless, see docs/c-api.md
%     deg_dt  dimensionless, see docs/c-api.md
%   Output: a struct with the fields il, i0, a, rs, rsh.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'desoto_parameters', s, t_cell, alpha_sc, a_ref, il_ref, i0_ref, rsh_ref, rs, eg_ref, deg_dt);
end
