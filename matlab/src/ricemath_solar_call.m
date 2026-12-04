function [result, err] = ricemath_solar_call(name, varargin)
    % RICEMATH_SOLAR_CALL  Call the MEX gateway, with optional status output.
    %   [R, ERR] = ricemath_solar_call(NAME, ...) returns [] for ERR on success.
    %   A single output throws ricemath:solar:<kind name> on a C status.
    %   Generated wrappers pass their output count before NAME.
    %   Copyright (c) 2026 Kevin J. Rice
    outputs = nargout;
    if isnumeric(name)
        outputs = name;
        name = varargin{1};
        varargin = varargin(2:end);
    end
    [result, err] = ricemath_solar_mex(name, varargin{:});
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
