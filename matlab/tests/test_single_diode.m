function test_single_diode()
    % TEST_SINGLE_DIODE  Replay the single-diode reference files in place and check invalid input.
    %   test_single_diode()
    %
    %   Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename("fullpath")), "..", "..");
    counts = struct("desoto_parameters", 10, "current_at_voltage", 6, ...
                    "voltage_at_current", 6, "open_circuit_voltage", 5, ...
                    "short_circuit_current", 5, "max_power_point", 5);
    seen = struct();
    valid = 0;
    invalid = 0;
    for single_precision = [false, true]
        name = "single_diode";
        if single_precision
            name = [name, "_f32"];
        end
        rows = strsplit(strtrim(fileread(fullfile(root, "tests", "data", [name, ".tsv"]))), "\n");
        for index = 1:numel(rows)
            line = rows{index};
            if isempty(line) || line(1) == "#" || strncmp(line, "function", 8)
                continue
            end
            c = strsplit(line, "\t", "collapsedelimiters", false);
            fname = c{1};
            args = num2cell(str2double(c(2:1 + counts.(fname))));
            if single_precision
                args = cellfun(@single, args, "UniformOutput", false);
            end
            field = c{16};
            call = @() pick(ricemath.solar.(fname)(args{:}), field);
            if strcmp(c{12}, "-")
                got = double(call());
                expected = str2double(c{13});
                tolerance = str2double(c{14});
                assert(abs(got - expected) <= tolerance, line);
                if ~strcmp(c{15}, "-")
                    reference = str2double(c{15});
                    assert(abs(got - reference) <= tolerance + abs(reference - expected), line);
                end
                valid = valid + 1;
                seen.(fname) = true;
            else
                try
                    call();
                    error("expected an error for: %s", line);
                catch failure
                    assert(strncmp(failure.identifier, "ricemath:solar:", 15), line);
                end
                invalid = invalid + 1;
            end
        end
    end
    assert(valid > 150 && invalid > 0);
    assert(isequal(sort(fieldnames(seen)), sort(fieldnames(counts))));
    % Given a negative open-circuit photocurrent, when the function runs, then it
    % fails with an error of the package and no exception comes from the C call.
    try
        ricemath.solar.open_circuit_voltage(-1, 1e-10, 1.8, 0.3, 300);
        error("expected invalid input to fail");
    catch failure
        assert(strcmp(failure.identifier, "ricemath:solar:invalid_input"));
    end
    % Given NaN as an input, when current_at_voltage runs, then it fails the same way.
    try
        ricemath.solar.current_at_voltage(NaN, 6, 1e-10, 1.8, 0.3, 300);
        error("expected invalid input to fail");
    catch failure
        assert(strncmp(failure.identifier, "ricemath:solar:", 15));
    end
end

function value = pick(result, field)
    if strcmp(field, "-")
        value = result;
    else
        value = result.(field);
    end
end

%!test
%! % Given the single-diode reference files and invalid inputs, both must agree with the Rust results.
%! test_single_diode();
