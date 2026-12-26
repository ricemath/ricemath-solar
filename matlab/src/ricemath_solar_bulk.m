function [value, status] = ricemath_solar_bulk(name, varargin)
    % RICEMATH_SOLAR_BULK  Run a function of the bulk table on whole arrays with one C call.
    %   [VALUE, STATUS] = ricemath_solar_bulk(NAME, A1, A2, ...) takes the inputs of the plain
    %   function NAME in order. An input with one element is used for every row; the others have
    %   one size. VALUE has NaN for a bad row. STATUS is an int32 array: 0 ok, 1 invalid input,
    %   2 no value. Each row is the plain function of the same name.
    %   Copyright (c) 2026 Kevin J. Rice
    [value, status] = ricemath_solar_mex('bulk', name, varargin{:});
end
