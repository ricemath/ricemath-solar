function [result, err] = spa_geocentric(jd, delta_t)
%SPA_GEOCENTRIC  Solar spa geocentric (ricemath.solar, C export rm_solar_spa_geocentric).
%   RESULT = ricemath.solar.spa_geocentric(JD, DELTA_T)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     jd  days
%     delta_t  s
%   Output: a struct with the fields heliocentric_longitude, heliocentric_latitude, radius_vector, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension, declination, equation_of_time.
%   A single input is converted to double (no _f32 export).
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'spa_geocentric', jd, delta_t);
end
