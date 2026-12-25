function [result, err] = disc(ghi, zenith, i0_normal, airmass_absolute)
%DISC  Solar disc (ricemath.solar, C export rm_solar_disc).
%   RESULT = ricemath.solar.disc(GHI, ZENITH, I0_NORMAL, AIRMASS_ABSOLUTE)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     ghi  W/m^2
%     zenith  degrees
%     i0_normal  dimensionless, see docs/c-api.md
%     airmass_absolute  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'disc', ghi, zenith, i0_normal, airmass_absolute);
end
