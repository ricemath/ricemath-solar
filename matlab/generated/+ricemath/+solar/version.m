function result = version()
%VERSION  Version text of the C library (ricemath.solar).
%   V = ricemath.solar.version()
%
%   Copyright (c) 2026 Kevin J. Rice
  result = ricemath_solar_call('version');
end
