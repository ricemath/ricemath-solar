function [result, err] = perez_components(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute)
%PEREZ_COMPONENTS  Solar perez components (ricemath.solar, C export rm_solar_perez_components).
%   RESULT = ricemath.solar.perez_components(SURFACE_TILT, SURFACE_AZIMUTH, SOLAR_ZENITH, SOLAR_AZIMUTH, DNI, DHI, DNI_EXTRA, AIRMASS_ABSOLUTE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     surface_tilt  degrees
%     surface_azimuth  degrees
%     solar_zenith  degrees
%     solar_azimuth  degrees
%     dni  W/m^2
%     dhi  W/m^2
%     dni_extra  W/m^2
%     airmass_absolute  dimensionless, see docs/c-api.md
%   Output: a struct with the fields isotropic, circumsolar, horizon.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'perez_components', surface_tilt, surface_azimuth, solar_zenith, solar_azimuth, dni, dhi, dni_extra, airmass_absolute);
end
