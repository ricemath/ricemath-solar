function test_part1()
    % TEST_PART1  Check Rust bits, broadcasting, errors and generated wrappers.
    %   test_part1()
    %
    %   Copyright (c) 2026 Kevin J. Rice
    % Expected bits come from one Rust fixture_results run, supplied by the gate.
    rows = strsplit(strtrim(fileread(getenv("RICEMATH_SOLAR_RESULTS"))), "\n");
    names = {"relative_air_mass", "haurwitz_ghi", "pvsyst_temperature"};
    numbers = [6, 9, 24];
    checked = false(2, 3);
    for index = 1:numel(rows) - 1
        columns = strsplit(rows{index}, "\t", "collapsedelimiters", false);
        module = find(numbers == str2double(columns{3}));
        precision = 1 + strcmp(columns{2}, "f32");
        if isempty(module) || checked(precision, module) || ~strcmp(columns{7}, "0")
            continue
        end
        args = num2cell(hex2num(char(strsplit(columns{5}, ","))));
        if precision == 2
            args = cellfun(@single, args, "UniformOutput", false);
        end
        result = feval(["ricemath.solar.", names{module}], args{:});
        assert(isa(result, class(args{1})));
        bits = lower(dec2hex(typecast(double(result), "uint64"), 16));
        assert(strcmp(bits, columns{6}));
        checked(precision, module) = true;
    end
    assert(all(checked(:)));
    result = ricemath.solar.absolute_air_mass(ones(2, 3), 101325);
    assert(isequal(size(result), [2, 3]));
    assert(isequal(result, ones(2, 3)));
    empty_result = ricemath.solar.relative_air_mass(zeros(0, 3));
    assert(isequal(size(empty_result), [0, 3]));
    try
        ricemath.solar.relative_air_mass(91);
        error("expected invalid input to fail");
    catch failure
        assert(strcmp(failure.identifier, "ricemath:solar:no_value"));
        assert(~isempty(strfind(failure.message, "zenith")));
    end
    assert(isa(ricemath.solar.unix_to_julian_day(single(0)), "double"));
    components = ricemath.solar.erbs(single([500, 600]), single(40), single(1361));
    assert(isequal(sort(fieldnames(components)), {"dhi"; "dni"; "ghi"}));
    assert(isa(components.ghi, "single") && isequal(size(components.dni), [1, 2]));
    bad = {{ones(2, 3), ones(3, 2)}, {sparse(eye(2)), 101325}, {1 + 1i, 101325}};
    identifiers = {"size", "type", "type"};
    for index = 1:numel(bad)
        try
            ricemath.solar.absolute_air_mass(bad{index}{:});
            error("expected argument rejection");
        catch failure
            assert(strcmp(failure.identifier, ["ricemath:solar:", identifiers{index}]));
        end
    end
    manifest = fileread("Cargo.toml");
    version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(ricemath.solar.version(), version{1}));
    [status, listed] = system("python3 -I tools/matlab/gen_mex.py --list");
    assert(status == 0);
    names = strsplit(strtrim(listed), "\n");
    assert(isequal(names(:), ricemath_solar_call("functions")));
    for index = 1:numel(names)
        assert(exist(fullfile("matlab/generated/+ricemath/+solar", [names{index}, ".m"]), ...
                     "file") == 2);
    end
end

%!test
%! test_part1();
