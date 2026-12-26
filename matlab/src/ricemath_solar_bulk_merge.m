function stats = ricemath_solar_bulk_merge(first, second)
    % RICEMATH_SOLAR_BULK_MERGE  Add the statistics SECOND to the statistics FIRST.
    %   STATS = ricemath_solar_bulk_merge(FIRST, SECOND) takes two STATS structs of
    %   ricemath_solar_bulk made with the same options. The C library joins them: the result
    %   is the statistics of the joined rows. A different shape gives an error.
    %   Copyright (c) 2026 Kevin J. Rice
    stats = ricemath_solar_mex('bulk_merge', first, second);
end
