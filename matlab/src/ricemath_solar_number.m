function x = ricemath_solar_number(arg, k)
    % RICEMATH_SOLAR_NUMBER  Return a real double or single scalar as double.
    %   Copyright (c) 2026 Kevin J. Rice
    if ~(isa(arg, 'double') || isa(arg, 'single')) || ~isreal(arg) || ~isscalar(arg)
        error('ricemath:solar:type', ...
              'argument %d must be a real double or single scalar or a value and std_dev struct', k);
    end
    x = double(arg);
end
