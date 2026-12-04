function [result, err] = profile_angle(solar_zenith, solar_azimuth, surface_azimuth)
%PROFILE_ANGLE  Solar profile angle (ricemath.solar, C export rm_solar_profile_angle).
%   RESULT = ricemath.solar.profile_angle(SOLAR_ZENITH, SOLAR_AZIMUTH, SURFACE_AZIMUTH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     solar_zenith  degrees
%     solar_azimuth  degrees
%     surface_azimuth  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'profile_angle', solar_zenith, solar_azimuth, surface_azimuth);
end
