function [result, err] = isotropic_sky_diffuse(surface_tilt, dhi)
%ISOTROPIC_SKY_DIFFUSE  Solar isotropic sky diffuse (ricemath.solar, C export rm_solar_isotropic_sky_diffuse).
%   RESULT = ricemath.solar.isotropic_sky_diffuse(SURFACE_TILT, DHI)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     dhi  W/m^2
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'isotropic_sky_diffuse', surface_tilt, dhi);
end
