function result = ricemath_solar_shape(name, info, raw)
    % RICEMATH_SOLAR_SHAPE  Make the result struct of a measured call and warn on notes.
    %   Copyright (c) 2026 Kevin J. Rice
    names = info.outputs;
    n = numel(info.inputs);
    entries = struct();
    unavailable = struct();
    warned = {};
    for j = 1:numel(names)
        kind = mod(raw.note(j), 256);
        at = floor(raw.note(j) / 256);
        if kind == 2
            unavailable.(names{j}) = raw.text{j};
            entries.(names{j}) = struct('value', NaN, 'std_dev', NaN, 'gradient', NaN(1, n));
            continue
        end
        if kind == 1
            where = 'a seam';
            if at >= 1 && at <= n
                where = ['input ' info.inputs{at}];
            end
            if ~any(strcmp(warned, where))
                warned{end + 1} = where; %#ok<AGROW>
                warning('ricemath:solar:near_limit', ...
                        'near_limit: %s is within two standard deviations of a limit or a corner', ...
                        where);
            end
        end
        entries.(names{j}) = struct('value', raw.value(j), 'std_dev', raw.std_dev(j), ...
                                    'gradient', raw.gradient(j, :));
    end
    failed = fieldnames(unavailable);
    if numel(names) == 1
        if ~isempty(failed)
            error('ricemath:solar:unavailable', '%s unavailable: %s', name, ...
                  unavailable.(failed{1}));
        end
        result = entries.(names{1});
        return
    end
    if numel(failed) == numel(names)
        error('ricemath:solar:unavailable', '%s unavailable for every output', name);
    end
    result = entries;
    if ~isempty(failed)
        result.unavailable = unavailable;
    end
end
