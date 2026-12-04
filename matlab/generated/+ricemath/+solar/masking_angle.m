function [result, err] = masking_angle(surface_tilt, gcr, slant_height)
%MASKING_ANGLE  Solar masking angle (ricemath.solar, C export rm_solar_masking_angle).
%   RESULT = ricemath.solar.masking_angle(SURFACE_TILT, GCR, SLANT_HEIGHT)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     gcr  dimensionless, see docs/c-api.md
%     slant_height  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'masking_angle', surface_tilt, gcr, slant_height);
end
