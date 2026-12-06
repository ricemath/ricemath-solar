function [result, err] = tracker_rotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack)
%TRACKER_ROTATION  Solar tracker rotation (ricemath.solar, C export rm_solar_tracker_rotation).
%   RESULT = ricemath.solar.tracker_rotation(SOLAR_ZENITH, SOLAR_AZIMUTH, AXIS_TILT, AXIS_AZIMUTH, MAX_ANGLE, GCR, BACKTRACK)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     solar_zenith  degrees
%     solar_azimuth  degrees
%     axis_tilt  degrees
%     axis_azimuth  degrees
%     max_angle  degrees
%     gcr  dimensionless, see docs/c-api.md
%     backtrack  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'tracker_rotation', solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack);
end
