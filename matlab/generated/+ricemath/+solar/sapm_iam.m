function [result, err] = sapm_iam(aoi, b)
%SAPM_IAM  Solar sapm iam (ricemath.solar, C export rm_solar_sapm_iam).
%   RESULT = ricemath.solar.sapm_iam(AOI, B)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     aoi  degrees
%     b  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%   B must contain exactly six coefficients.
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'sapm_iam', aoi, b);
end
