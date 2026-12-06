function [result, err] = extraterrestrial_irradiance(day_of_year, solar_constant)
%EXTRATERRESTRIAL_IRRADIANCE  Solar extraterrestrial irradiance (ricemath.solar, C export rm_solar_extraterrestrial_irradiance).
%   RESULT = ricemath.solar.extraterrestrial_irradiance(DAY_OF_YEAR, SOLAR_CONSTANT)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     day_of_year  days
%     solar_constant  W/m^2
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'extraterrestrial_irradiance', day_of_year, solar_constant);
end
