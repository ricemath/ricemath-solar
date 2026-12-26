function [value, status, stats] = ricemath_solar_bulk(name, varargin)
    % RICEMATH_SOLAR_BULK  Run a function of the bulk table on whole arrays with one C call.
    %   [VALUE, STATUS] = ricemath_solar_bulk(NAME, A1, A2, ...) takes the inputs of the plain
    %   function NAME in order. An input with one element is used for every row; the others have
    %   one size. VALUE has NaN for a bad row. STATUS is an int32 array: 0 ok, 1 invalid input,
    %   2 no value. Each row is the plain function of the same name.
    %
    %   Statistics are optional name-value arguments after the inputs. The C library calculates
    %   them in the same pass:
    %     'Summary'   true: count, failed, mean, std_dev, min, min_row, max, max_row
    %     'Limits'    vector of limits: rows below and at or above each (at most 64)
    %     'Histogram' [low high bins]: bin counts, rows below and above (bins at most 4096)
    %     'FirstRow'  number of the first row of this call in the whole table (rows count from 0)
    %     'Values'    false: VALUE is empty, only the statistics are made
    %   [VALUE, STATUS, STATS] = ricemath_solar_bulk(NAME, A1, ..., 'Summary', true) returns
    %   the struct STATS with the fields summary, limits and histogram. Join the statistics of
    %   two parts with ricemath_solar_bulk_merge. A call with no statistics is unchanged.
    %   Copyright (c) 2026 Kevin J. Rice
    first = find(cellfun(@ischar, varargin), 1);
    if isempty(first)
        [value, status] = ricemath_solar_mex('bulk', name, varargin{:});
        return
    end
    options = struct('summary', 0, 'limits', [], 'histogram', [], 'first_row', 0, 'values', 1);
    keys = struct('summary', 'Summary', 'limits', 'Limits', 'histogram', 'Histogram', ...
                  'first_row', 'FirstRow', 'values', 'Values');
    pairs = varargin(first:end);
    if mod(numel(pairs), 2) ~= 0
        error('ricemath:solar:nargin', 'a statistics option needs a value');
    end
    fields = fieldnames(keys);
    for index = 1:2:numel(pairs)
        match = find(strcmpi(pairs{index}, cellfun(@(f) keys.(f), fields, 'UniformOutput', false)));
        if isempty(match)
            error('ricemath:solar:nargin', 'unknown option %s', pairs{index});
        end
        options.(fields{match}) = double(pairs{index + 1});
    end
    [value, status, stats] = ricemath_solar_mex('bulk_stats', name, options, varargin{1:first - 1});
end
