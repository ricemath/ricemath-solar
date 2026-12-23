function test_delta_t()
    % TEST_DELTA_T  Given generated years, calls must meet O/X bounds and report year errors.
    %   Copyright (c) 2026 Kevin J. Rice
    lines = strsplit(strtrim(fileread("tests/data/delta_t.tsv")), "\n");
    count = 0;
    for index = 1:numel(lines)
        if lines{index}(1) == '#' || strncmp(lines{index}, "function", 8)
            continue
        end
        columns = strsplit(lines{index}, "\t");
        year = str2double(columns{3});
        [actual, err] = ricemath.solar.delta_t(year);
        if ~strcmp(columns{13}, "-")
            assert(isempty(actual) && err.status == 257 && strcmp(err.field, "year"));
            continue
        end
        expected = str2double(columns{14});
        other = str2double(columns{18});
        bound = str2double(columns{17}) * eps * str2double(columns{16});
        assert(isempty(err) && abs(actual - expected) <= bound);
        assert(abs(actual - other) <= bound + abs(other - expected));
        count = count + 1;
    end
    assert(count > 100);
    for year = [-1000, 0, 1700, 1950.5, 2000, 2024.5, 2100, 3000]
        expected = ricemath.solar.delta_t(year);
        actual = ricemath.solar.delta_t(single(year));
        assert(isa(actual, "single"));
        assert(abs(double(actual) - expected) <= 1e-4 * (1 + abs(expected)));
    end
    for year = single([-2001, 6001, NaN, Inf, -Inf])
        [actual, err] = ricemath.solar.delta_t(year);
        assert(isempty(actual) && err.status == 257 && strcmp(err.field, "year"));
    end
    assert(strcmp(sprintf("%.2f", ricemath.solar.delta_t(2000.0)), "63.86"));
end

%!test
%! % Given reference data and invalid inputs, both numeric classes must agree with Rust bounds.
%! test_delta_t();
