function [result, err] = beam_component(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni)
%BEAM_COMPONENT  Solar beam component (ricemath.solar, C export rm_solar_beam_component).
%   RESULT = ricemath.solar.beam_component(SURFACE_TILT, SURFACE_AZIMUTH, SOLAR_ZENITH, SOLAR_AZIMUTH, DNI)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     surface_azimuth  degrees
%     solar_zenith  degrees
%     solar_azimuth  degrees
%     dni  W/m^2
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'beam_component', surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni);
end
