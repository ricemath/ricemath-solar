function [result, err] = table_iam(aoi, angles, values)
%TABLE_IAM  Solar table iam (ricemath.solar, C export rm_solar_table_iam).
%   RESULT = ricemath.solar.table_iam(AOI, ANGLES, VALUES)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     aoi  degrees
%     angles  degrees; real vector (shared by all angles)
%     values  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%   ANGLES and VALUES must have equal lengths, with at least two knots.
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'table_iam', aoi, angles, values);
end
