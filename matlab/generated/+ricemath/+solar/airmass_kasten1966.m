function [result, err] = airmass_kasten1966(zenith)
%AIRMASS_KASTEN1966  Solar airmass kasten1966 (ricemath.solar, C export rm_solar_airmass_kasten1966).
%   RESULT = ricemath.solar.airmass_kasten1966(ZENITH)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     zenith  degrees
%   Output: an array of the input shape.
%   A single input calls the _f32 export and gives single.
%   Errors: ricemath:solar:<kind name> (invalid_input, no_value, ...) with the
%   error detail text; ricemath:solar:nargin, ricemath:solar:type and
%   ricemath:solar:size for a wrong argument count, class or shape.
%
%   Copyright (c) 2026 Kevin J. Rice
  [result, err] = ricemath_solar_call(nargout, 'airmass_kasten1966', zenith);
end
