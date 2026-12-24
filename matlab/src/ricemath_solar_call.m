function [result, err] = ricemath_solar_call(name, varargin)
    % RICEMATH_SOLAR_CALL  Call the MEX gateway, with optional status output.
    %   [R, ERR] = ricemath_solar_call(NAME, ...) returns [] for ERR on success.
    %   A single output throws ricemath:solar:<kind name> on a C status.
    %   Generated wrappers pass their output count before NAME.
    %   The plain path runs first. Only when the gateway rejects an argument class
    %   (ricemath:solar:type) and an argument is a struct or a cell, the call goes to
    %   ricemath_solar_measured, which takes scalar { value, std_dev } structs.
    %   Copyright (c) 2026 Kevin J. Rice
    outputs = nargout;
    if isnumeric(name)
        outputs = name;
        name = varargin{1};
        varargin = varargin(2:end);
    end
    try
        [result, err] = ricemath_solar_mex(name, varargin{:});
    catch caught
        if ~strcmp(caught.identifier, 'ricemath:solar:type') || ...
                ~any(cellfun(@(a) isstruct(a) || iscell(a), varargin))
            rethrow(caught);
        end
        [result, err] = ricemath_solar_measured(name, varargin{:});
    end
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ' err.field ': ' err.reason];
        else
            err.message = [strrep(err.kind_name, '_', ' ') ': ' err.reason];
        end
        if outputs < 2
            error(['ricemath:solar:' err.kind_name], '%s', err.message);
        end
    end
end
