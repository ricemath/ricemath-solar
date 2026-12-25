function [result, err] = disc_kn(kt, airmass)
%DISC_KN  Solar disc kn (ricemath.solar, C export rm_solar_disc_kn).
%   RESULT = ricemath.solar.disc_kn(KT, AIRMASS)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     kt  dimensionless, see docs/c-api.md
%     airmass  dimensionless, see docs/c-api.md
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'disc_kn', kt, airmass);
end
