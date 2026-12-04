function [result, err] = tracker_surface(rotation, axis_tilt, axis_azimuth)
%TRACKER_SURFACE  Solar tracker surface (ricemath.solar, C export rm_solar_tracker_surface).
%   RESULT = ricemath.solar.tracker_surface(ROTATION, AXIS_TILT, AXIS_AZIMUTH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     rotation  degrees
%     axis_tilt  degrees
%     axis_azimuth  degrees
%   Output: a struct with the fields surface_tilt, surface_azimuth.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'tracker_surface', rotation, axis_tilt, axis_azimuth);
end
