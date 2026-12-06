function [result, err] = klucher_sky_diffuse(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi)
%KLUCHER_SKY_DIFFUSE  Solar klucher sky diffuse (ricemath.solar, C export rm_solar_klucher_sky_diffuse).
%   RESULT = ricemath.solar.klucher_sky_diffuse(SURFACE_TILT, SURFACE_AZIMUTH, SOLAR_ZENITH, SOLAR_AZIMUTH, GHI, DHI)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     surface_azimuth  degrees
%     solar_zenith  degrees
%     solar_azimuth  degrees
%     ghi  W/m^2
%     dhi  W/m^2
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'klucher_sky_diffuse', surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, ghi, dhi);
end
