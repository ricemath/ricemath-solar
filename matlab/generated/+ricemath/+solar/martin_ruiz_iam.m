function [result, err] = martin_ruiz_iam(aoi, a_r)
%MARTIN_RUIZ_IAM  Solar martin ruiz iam (ricemath.solar, C export rm_solar_martin_ruiz_iam).
%   RESULT = ricemath.solar.martin_ruiz_iam(AOI, A_R)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     aoi  degrees
%     a_r  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'martin_ruiz_iam', aoi, a_r);
end
