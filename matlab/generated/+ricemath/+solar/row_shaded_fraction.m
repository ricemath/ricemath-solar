function [result, err] = row_shaded_fraction(profile_angle, surface_tilt, gcr)
%ROW_SHADED_FRACTION  Solar row shaded fraction (ricemath.solar, C export rm_solar_row_shaded_fraction).
%   RESULT = ricemath.solar.row_shaded_fraction(PROFILE_ANGLE, SURFACE_TILT, GCR)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     profile_angle  degrees
%     surface_tilt  degrees
%     gcr  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'row_shaded_fraction', profile_angle, surface_tilt, gcr);
end
