function [result, err] = ground_diffuse(surface_tilt, ghi, albedo)
%GROUND_DIFFUSE  Solar ground diffuse (ricemath.solar, C export rm_solar_ground_diffuse).
%   RESULT = ricemath.solar.ground_diffuse(SURFACE_TILT, GHI, ALBEDO)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     ghi  W/m^2
%     albedo  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'ground_diffuse', surface_tilt, ghi, albedo);
end
