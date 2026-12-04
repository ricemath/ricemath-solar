function [result, err] = cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)
%COS_ANGLE_OF_INCIDENCE  Solar cos angle of incidence (ricemath.solar, C export rm_solar_cos_angle_of_incidence).
%   RESULT = ricemath.solar.cos_angle_of_incidence(SURFACE_TILT, SURFACE_AZIMUTH, SOLAR_ZENITH, SOLAR_AZIMUTH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     surface_azimuth  degrees
%     solar_zenith  degrees
%     solar_azimuth  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'cos_angle_of_incidence', surface_tilt, surface_azimuth, solar_zenith, solar_azimuth);
end
