function [result, err] = orgill_hollands_diffuse_fraction(clearness_index)
%ORGILL_HOLLANDS_DIFFUSE_FRACTION  Solar orgill hollands diffuse fraction (ricemath.solar, C export rm_solar_orgill_hollands_diffuse_fraction).
%   RESULT = ricemath.solar.orgill_hollands_diffuse_fraction(CLEARNESS_INDEX)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     clearness_index  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'orgill_hollands_diffuse_fraction', clearness_index);
end
