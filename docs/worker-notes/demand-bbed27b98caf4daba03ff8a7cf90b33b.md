# demand-bbed27b98caf4daba03ff8a7cf90b33b
Plan: move tests/data replay of decomposition_more, sun_geometry, sun_times, tracker to tests/common/data.rs.
Check InvalidInput rows per argument; add via generators if missing.
Run focused tests then tools/gate.sh.
- sun_geometry lacks InvalidInput rows (sunset_hour_angle declination; daily_extraterrestrial_horizontal latitude, declination); fluids not installed, generator only uses it for header version -> drop that header field and regenerate with ~/.venvs/sverif. Azimuth modulo 360 needed in common/data.rs.
- focused tests green (4 files); running tools/gate.sh
