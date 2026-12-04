function [result, err] = physical_iam(aoi, n, extinction, thickness)
%PHYSICAL_IAM  Solar physical iam (ricemath.solar, C export rm_solar_physical_iam).
%   RESULT = ricemath.solar.physical_iam(AOI, N, EXTINCTION, THICKNESS)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     aoi  degrees
%     n  dimensionless, see docs/c-api.md
%     extinction  dimensionless, see docs/c-api.md
%     thickness  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'physical_iam', aoi, n, extinction, thickness);
end
