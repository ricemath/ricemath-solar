% Solar calculations through the C library, with one recoverable error.
% Copyright (c) 2026 Kevin J. Rice
jd = ricemath.solar.julian_day(2024, 6, 21.5);
fprintf('julian_day %.12g\n', jd);
ghi = ricemath.solar.haurwitz_ghi(40);
fprintf('haurwitz_ghi %.12g\n', ghi);
parts = ricemath.solar.erbs(single(500), single(40), single(1361));
fprintf('erbs single ghi %.12g dni %.12g dhi %.12g\n', parts.ghi, parts.dni, parts.dhi);
poa = ricemath.solar.isotropic_sky_diffuse(30, 100);
fprintf('isotropic_sky_diffuse %.12g\n', poa);
temperature = ricemath.solar.faiman_temperature(800, 20, 1, 25, 6.84);
fprintf('faiman_temperature %.12g\n', temperature);
[result, err] = ricemath.solar.relative_air_mass(91);
fprintf('relative_air_mass status %.12g %s: %s\n', err.status, err.kind_name, err.reason);
