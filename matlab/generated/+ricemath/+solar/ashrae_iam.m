function [result, err] = ashrae_iam(aoi, b0)
%ASHRAE_IAM  Solar ashrae iam (ricemath.solar, C export rm_solar_ashrae_iam).
%   RESULT = ricemath.solar.ashrae_iam(AOI, B0)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     aoi  degrees
%     b0  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'ashrae_iam', aoi, b0);
end
