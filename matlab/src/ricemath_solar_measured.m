function [result, err] = ricemath_solar_measured(name, varargin)
    % RICEMATH_SOLAR_MEASURED  Measured call: numbers and scalar { value, std_dev } structs.
    %   [R, ERR] = ricemath_solar_measured(NAME, ...) takes the arguments of the plain
    %   function in the same order. Each real input is a number (exact) or a scalar struct
    %   with the fields value and std_dev. A vector argument (the site of solar_position)
    %   is a real vector or a cell array of numbers and structs. Inputs are independent.
    %   For one output R is a struct with value, std_dev and gradient (1 by n, in input
    %   order). For several outputs R has one such struct per output name and, when an
    %   output is not available, a struct unavailable with the reason of each; its value,
    %   std_dev and gradient are NaN. Near a limit or a corner the call warns with the
    %   identifier ricemath:solar:near_limit.
    %   Copyright (c) 2026 Kevin J. Rice
    info = ricemath_solar_mex('propagate_info', name);
    if nargin - 1 ~= info.nargs
        error('ricemath:solar:nargin', '%s takes %d arguments', name, info.nargs);
    end
    [value, deviation, backtrack] = ricemath_solar_split(info, varargin);
    if numel(value) ~= numel(info.inputs)
        error('ricemath:solar:size', '%s needs %d real inputs', name, numel(info.inputs));
    end
    [raw, err] = ricemath_solar_mex('propagate', name, value, deviation, backtrack);
    result = [];
    if isempty(err)
        result = ricemath_solar_shape(name, info, raw);
    end
end
