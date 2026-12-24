function [value, deviation, backtrack] = ricemath_solar_split(info, args)
    % RICEMATH_SOLAR_SPLIT  Split the arguments of a measured call into values and deviations.
    %   Copyright (c) 2026 Kevin J. Rice
    value = [];
    deviation = [];
    backtrack = 0;
    for k = 1:numel(args)
        arg = args{k};
        if k == info.backtrack_arg
            backtrack = ricemath_solar_number(arg, k);
        elseif bitand(info.vectors, 2^(k - 1)) ~= 0
            if iscell(arg)
                items = arg(:).';
            elseif isnumeric(arg)
                items = num2cell(double(arg(:).'));
            else
                error('ricemath:solar:type', 'argument %d must be a vector or a cell array', k);
            end
            for i = 1:numel(items)
                [value(end + 1), deviation(end + 1)] = ricemath_solar_item(items{i}, k); %#ok<AGROW>
            end
        else
            [value(end + 1), deviation(end + 1)] = ricemath_solar_item(arg, k); %#ok<AGROW>
        end
    end
end

function [v, u] = ricemath_solar_item(arg, k)
    if ~isstruct(arg)
        v = ricemath_solar_number(arg, k);
        u = 0;
        return
    end
    if ~isscalar(arg)
        error('ricemath:solar:type', ...
              'argument %d must be one struct with value and std_dev, not an array of structs', k);
    end
    if ~isfield(arg, 'value') || ~isfield(arg, 'std_dev')
        error('ricemath:solar:type', 'argument %d needs the fields value and std_dev', k);
    end
    v = ricemath_solar_number(arg.value, k);
    u = ricemath_solar_number(arg.std_dev, k);
end
