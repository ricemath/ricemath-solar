function test_bulk()
    % TEST_BULK  The bulk call is checked by the Octave test blocks below.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given fixture rows with bad rows, when the bulk call runs, then the good rows equal the plain
%! % call and a bad row is NaN with its status code.
%! path = getenv('RICEMATH_SOLAR_FIXTURES');
%! if isempty(path)
%!   path = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'fixtures', 'values.tsv');
%! end
%! text = fileread(path);
%! lines = strsplit(text, "\n");
%! zen = [];
%! bad = [];
%! for i = 1:numel(lines)
%!   f = strsplit(lines{i}, "\t");
%!   if numel(f) >= 14 && strcmp(f{1}, 'haurwitz_ghi')
%!     zen(end + 1) = str2double(f{3});
%!     bad(end + 1) = ~strcmp(f{13}, '-');
%!   end
%! end
%! assert(numel(zen) > 10 && any(bad) && any(~bad));
%! [v, s] = ricemath_solar_bulk('haurwitz_ghi', zen);
%! assert(size(v), size(zen));
%! assert(class(s), 'int32');
%! for i = find(~bad)
%!   assert(v(i), ricemath.solar.haurwitz_ghi(zen(i)));
%!   assert(s(i), int32(0));
%! end
%! assert(all(isnan(v(logical(bad)))));
%! assert(all(s(logical(bad)) == 1));

%!test
%! % Given a column of 1000 rows, when the bulk call runs, then the C library is called one time.
%! ghi = linspace(100, 1099, 1000);
%! before = ricemath_solar_mex('bulk_calls');
%! [v, s] = ricemath_solar_bulk('ross_temperature', ghi, 20, 45);
%! assert(ricemath_solar_mex('bulk_calls') - before, 1);
%! assert(size(v), [1 1000]);
%! assert(all(s == 0));

%!test
%! % Given a constant input, then it is used for every row; a failed row is marked.
%! ghi = [800; 600; -1; 400];
%! [v, s] = ricemath_solar_bulk('ross_temperature', ghi, 20, 45);
%! [w, t] = ricemath_solar_bulk('ross_temperature', ghi, [20; 20; 20; 20], 45 * ones(4, 1));
%! assert(v, w);
%! assert(s, t);
%! assert(s, int32([0; 0; 1; 0]));
%! assert(isnan(v(3)));
%! assert(v(4), ricemath.solar.ross_temperature(400, 20, 45));

%!error <unknown function> ricemath_solar_bulk('no_such_function', 1)

%!error <different size> ricemath_solar_bulk('ross_temperature', [1 2 3], [1 2], 1)

%!error <real double> ricemath_solar_bulk('ross_temperature', single(1), 1, 1)

%!error <do not fit> ricemath_solar_bulk('ross_temperature', 1, 2)
