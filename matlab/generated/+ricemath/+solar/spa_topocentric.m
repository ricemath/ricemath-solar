function [result, err] = spa_topocentric(geocentric, site)
%SPA_TOPOCENTRIC  Solar spa topocentric (ricemath.solar, C export rm_solar_spa_topocentric).
%   RESULT = ricemath.solar.spa_topocentric(GEOCENTRIC, SITE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     geocentric  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%     site  dimensionless, see docs/c-api.md; real vector (shared by all angles)
%   GEOCENTRIC is a vector in this field order:
%     heliocentric_longitude
%     heliocentric_latitude
%     radius_vector
%     nutation_longitude
%     nutation_obliquity
%     true_obliquity
%     apparent_longitude
%     apparent_sidereal_time
%     right_ascension
%     declination
%     equation_of_time
%   SITE is a vector in this field order:
%     latitude
%     longitude
%     elevation
%     pressure
%     temperature
%     atmospheric_refraction
%   Output: a struct with the fields hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith, azimuth.
%   A single input is converted to double (no _f32 export).
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'spa_topocentric', geocentric, site);
end
