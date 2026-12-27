function test_replay()
    % TEST_REPLAY  Replay native Rust records through every public wrapper.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv("RICEMATH_SOLAR_RESULTS");
    assert(~isempty(path), "RICEMATH_SOLAR_RESULTS must name the native results file");
    source = fileread("wasm/src/lib.rs");
    table = regexp(source, 'FUNCTION_NAMES[^=]*= \[([^]]+)\]', 'tokens', 'once');
    names = regexp(table{1}, 'c"([^"]+)"', 'tokens');
    names = cellfun(@(item) item{1}, names, "UniformOutput", false);
    % Function numbers 56 to 67 (one-based) follow the shared replay prefix.
    % Perez, single-diode and panel_energy_day have dedicated tests; DISC has no
    % records here. Keep their function numbers and count any rows without replaying them.
    later = ['^(perez_|desoto_|current_at_|voltage_at_|open_circuit_|short_circuit_|', ...
             'max_power_|airmass_kasten1966|disc|panel_energy_day)'];
    shared = find(cellfun(@isempty, regexp(names, later, 'once')));
    assert(isequal(shared(:)', 1:numel(shared)), "shared names come first");
    lines = regexp(strtrim(fileread(path)), "\n", "split");
    seen = false(numel(shared), 1);
    count = 0;
    differences = 0;
    ended = false;
    for index = 1:numel(lines)
        assert(~ended, "no data after END");
        if strncmp(lines{index}, "END ", 4)
            assert(strcmp(lines{index}, sprintf("END %d", count)), "END count differs");
            ended = true;
            continue
        end
        columns = regexp(lines{index}, "\t", "split");
        assert(numel(columns) == 8 && strcmp(columns{1}, "R"), "bad record");
        number = str2double(columns{3}) + 1;
        assert(number >= 1 && number <= numel(names) && number == fix(number));
        if number > numel(shared)
            count = count + 1;
            continue
        end
        name = names{number};
        message = "status, bits or detail differ";
        try
            equal = replay_row(name, columns);
        catch failure
            equal = false;
            message = failure.message;
        end
        if ~equal
            if differences < 10
                fprintf(2, "line %d %s: %s\n", index, name, message);
            end
            differences = differences + 1;
        end
        seen(number) = true;
        count = count + 1;
    end
    fprintf("Octave replay: %d rows, %d functions, %d differences\n", ...
            count, sum(seen), differences);
    assert(ended, "missing END");
    % DISC has no records here; Perez, single-diode and panel_energy_day have
    % dedicated tests that check their results outside this shared prefix.
    disc_only = {"airmass_kasten1966"; "disc"; "disc_kn"; "desoto_parameters"; ...
                 "current_at_voltage"; "voltage_at_current"; ...
                 "open_circuit_voltage"; "short_circuit_current"; "max_power_point"; ...
                 "panel_energy_day"};
    bound = sort(ricemath_solar_call("functions"));
    bound = bound(~ismember(bound, disc_only));
    bound = bound(cellfun(@isempty, regexp(bound, '^perez_', 'once')));
    assert(isequal(sort(names(shared)(:)), bound(:)));
    assert(all(seen), "every bound function must have a record");
    assert(differences == 0, "native/Octave replay differences");
end

function equal = replay_row(name, columns)
    % Convert the flat replay protocol to the slice arguments of the public API.
    assert(any(strcmp(columns{2}, {"f32", "f64"})), "bad precision");
    values = [];
    if ~strcmp(columns{5}, "-")
        values = hex2num(char(regexp(columns{5}, ",", "split")));
    end
    if strcmp(columns{2}, "f32")
        values = single(values);
    end
    args = num2cell(values);
    switch name
        case "spa_topocentric"
            args = {values(1:11), values(12:17)};
        case {"solar_position", "sun_rise_transit_set"}
            args = {values(1), values(2), values(3:8)};
        case "sapm_iam"
            args = {values(1), values(2:end)};
        case "table_iam"
            half = (numel(values) - 1) / 2;
            args = {values(1), values(2:half + 1), values(half + 2:end)};
    end
    [result, err] = feval(["ricemath.solar." name], args{:});
    status = str2double(columns{7});
    if status ~= 0
        equal = error_matches(result, err, columns, status);
        return
    end
    equal = isempty(err) && strcmp(result_bits(result), columns{6}) && ...
            strcmp(columns{8}, "-");
end

function equal = error_matches(result, err, columns, status)
    % A dash denotes an absent field; argument positions follow the C ABI.
    field = columns{8};
    if strcmp(field, "-")
        field = "";
    end
    position = floor(status / 256) - 1;
    positioned = isfield(err, "position");
    equal = isempty(result) && strcmp(columns{6}, "-") && err.status == status && ...
            strcmp(err.field, field) && err.set == 0 && positioned == (position >= 0);
    if positioned
        equal = equal && err.position == position;
    end
end

function bits = result_bits(result)
    % Preserve NaN payloads and the f64 encoding of widened f32 values.
    if isstruct(result)
        result = cell2mat(struct2cell(result));
    end
    bits = "-";
    if ~isempty(result)
        bits = strjoin(cellstr(num2hex(double(result(:)))), ",");
    end
end

%!test
%! % Given native records, every wrapper must reproduce status, bits and field.
%! test_replay();

%!test
%! % Given no results variable, replay must fail with an actionable message.
%! original = getenv("RICEMATH_SOLAR_RESULTS");
%! unwind_protect
%!   setenv("RICEMATH_SOLAR_RESULTS", "");
%!   fail("test_replay()", "RICEMATH_SOLAR_RESULTS");
%! unwind_protect_cleanup
%!   setenv("RICEMATH_SOLAR_RESULTS", original);
%! end_unwind_protect
