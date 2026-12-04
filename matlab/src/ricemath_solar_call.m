function varargout = ricemath_solar_call(name, varargin)
    % RICEMATH_SOLAR_CALL  Call the MEX gateway of the ricemath.solar wrappers.
    %   R = ricemath_solar_call(NAME, ARG1, ARG2, ...) runs the C function NAME for the real
    %   arrays ARG1, ARG2, ... (scalars broadcast) and gives an array or a struct of arrays.
    %   NAME 'version' gives the library version; 'functions' lists the bound names.
    %   A C status throws ricemath:solar:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    varargout{1} = ricemath_solar_mex(name, varargin{:});
end
