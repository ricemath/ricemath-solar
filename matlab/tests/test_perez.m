function test_perez()
    % TEST_PEREZ  Replay the Perez reference files in place and check invalid input.
    %   test_perez()
    %
    %   Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename("fullpath")), "..", "..");
    valid = 0;
    invalid = 0;
    for single_precision = [false, true]
        name = "perez_sky_diffuse";
        eps_value = 2^-52;
        if single_precision
            name = [name, "_f32"];
            eps_value = 2^-23;
        end
        rows = strsplit(strtrim(fileread(fullfile(root, "tests", "data", [name, ".tsv"]))), "\n");
        for index = 1:numel(rows)
            line = rows{index};
            if isempty(line) || line(1) == "#" || strncmp(line, "function", 8)
                continue
            end
            c = strsplit(line, "\t", "collapsedelimiters", false);
            args = num2cell(str2double(c(2:9)));
            if single_precision
                args = cellfun(@single, args, "UniformOutput", false);
            end
            if strcmp(c{10}, "-")
                call = @() ricemath.solar.perez_sky_diffuse(args{:});
            else
                call = @() getfield(ricemath.solar.perez_components(args{:}), ...
                                    {"isotropic", "circumsolar", "horizon"}{str2double(c{10}) + 1});
            end
            if strcmp(c{11}, "-")
                got = double(call());
                bound = str2double(c{14}) * eps_value * str2double(c{13});
                assert(abs(got - str2double(c{12})) <= bound, line);
                valid = valid + 1;
            else
                expected = "ricemath:solar:invalid_input";
                if strcmp(c{11}, "NoValue")
                    expected = "ricemath:solar:no_value";
                end
                try
                    call();
                    error("expected an error for: %s", line);
                catch failure
                    assert(strcmp(failure.identifier, expected), line);
                end
                invalid = invalid + 1;
            end
        end
    end
    assert(valid > 200 && invalid > 0);
    % Given a tilt above 180, when perez_sky_diffuse runs, then it fails and names the input.
    try
        ricemath.solar.perez_sky_diffuse(200, 180, 40, 150, 800, 100, 1361, 1.3);
        error("expected invalid input to fail");
    catch failure
        assert(strcmp(failure.identifier, "ricemath:solar:invalid_input"));
        assert(~isempty(strfind(failure.message, "surface_tilt")));
    end
end

%!test
%! % Given the Perez reference files and an invalid tilt, both must agree with the Rust results.
%! test_perez();
