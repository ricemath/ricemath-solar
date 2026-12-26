function test_panel_energy_day()
    % TEST_PANEL_ENERGY_DAY  Compare the complete daily record with native Rust bits.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv("RICEMATH_SOLAR_RESULTS");
    assert(~isempty(path), "RICEMATH_SOLAR_RESULTS must name the native results file");
    path = fullfile(fileparts(path), "panel_energy_day_results.tsv");
    rows = strsplit(strtrim(fileread(path)), "\n");
    fields = {"beam", "sky_diffuse", "ground_reflected", "plane_energy", ...
              "horizontal_energy", "peak_irradiance", "peak_hour", "sun_hours", ...
              "output_kwh", "has_peak_hour"};
    assert(numel(rows) == 4, "both seasons, coarse steps and polar night must be covered");
    for index = 1:numel(rows)
        bits = strsplit(strtrim(rows{index}));
        assert(numel(bits) == 29, "expected 19 inputs and 10 result fields");
        values = hex2num(char(bits(1:19)));
        [result, err] = ricemath.solar.panel_energy_day( ...
                                                        values(1), values(2), values(3), values(4), values(5:10), ...
                                                        values(11:14), values(15:18), values(19));
        assert(isempty(err));
        assert(isequal(sort(fieldnames(result)), sort(fields(:))));
        for field = 1:numel(fields)
            assert(strcmp(num2hex(double(result.(fields{field}))), bits{19 + field}), ...
                   ["native bits differ for " fields{field}]);
        end
        assert(result.has_peak_hour == (index ~= 4));
        if index == 4
            assert(isnan(result.peak_hour) && result.plane_energy == 0);
        end
    end
    site = [48, 11, 500, 954.6, 12, 0.5667];
    panel = [30, 180, 10, 0.2];
    sky = [3, 0.2, 1361, 69.2];
    for offset = [15, NaN, Inf, -Inf]
        [result, err] = ricemath.solar.panel_energy_day( ...
                                                        2026, 6, 21, offset, site, panel, sky, 24);
        assert(isempty(result) && strcmp(err.kind_name, "invalid_input"));
        assert(strcmp(err.field, "utc_offset_hours"));
    end
    try
        ricemath.solar.panel_energy_day(2026, 6, 21, NaN, site, panel, sky, 24);
        error("expected invalid input to fail");
    catch failure
        assert(strcmp(failure.identifier, "ricemath:solar:invalid_input"));
        assert(~isempty(strfind(failure.message, "utc_offset_hours")));
    end
end

%!test
%! % Given native daily records, when MATLAB calls the binding, then every field has the same bits.
%! test_panel_energy_day();
