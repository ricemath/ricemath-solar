function [result, err] = boland_diffuse_fraction(clearness_index, a, b)
%BOLAND_DIFFUSE_FRACTION  Solar boland diffuse fraction (ricemath.solar, C export rm_solar_boland_diffuse_fraction).
%   RESULT = ricemath.solar.boland_diffuse_fraction(CLEARNESS_INDEX, A, B)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     clearness_index  dimensionless, see docs/c-api.md
%     a  dimensionless, see docs/c-api.md
%     b  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'boland_diffuse_fraction', clearness_index, a, b);
end
