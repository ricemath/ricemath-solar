function [result, err] = masked_sky_view_factor(surface_tilt, masking_angle)
%MASKED_SKY_VIEW_FACTOR  Solar masked sky view factor (ricemath.solar, C export rm_solar_masked_sky_view_factor).
%   RESULT = ricemath.solar.masked_sky_view_factor(SURFACE_TILT, MASKING_ANGLE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     masking_angle  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'masked_sky_view_factor', surface_tilt, masking_angle);
end
