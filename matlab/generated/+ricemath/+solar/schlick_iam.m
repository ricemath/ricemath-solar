function [result, err] = schlick_iam(aoi)
%SCHLICK_IAM  Solar schlick iam (ricemath.solar, C export rm_solar_schlick_iam).
%   RESULT = ricemath.solar.schlick_iam(AOI)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     aoi  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'schlick_iam', aoi);
end
