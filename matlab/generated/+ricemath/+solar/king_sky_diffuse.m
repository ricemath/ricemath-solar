function [result, err] = king_sky_diffuse(surface_tilt, solar_zenith, ghi, dhi)
%KING_SKY_DIFFUSE  Solar king sky diffuse (ricemath.solar, C export rm_solar_king_sky_diffuse).
%   RESULT = ricemath.solar.king_sky_diffuse(SURFACE_TILT, SOLAR_ZENITH, GHI, DHI)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     solar_zenith  degrees
%     ghi  W/m^2
%     dhi  W/m^2
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'king_sky_diffuse', surface_tilt, solar_zenith, ghi, dhi);
end
