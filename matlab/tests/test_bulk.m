function test_bulk()
    % TEST_BULK  The bulk call is checked by the Octave test blocks below.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given fixture rows with bad rows, when the bulk call runs, then the good rows equal the plain
%! % call and a bad row is NaN with its status code.
%! path = getenv('RICEMATH_SOLAR_FIXTURES');
%! if isempty(path)
%!   path = fullfile(fileparts(which('test_bulk')), '..', '..', 'tests', 'fixtures', 'values.tsv');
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

%!test
%! % Given a column with failed rows, when the statistics are asked for, then the named fields
%! % agree with a second pass over the stored results and the values are not changed.
%! col = [linspace(100, 1099, 40), -1, 5000]';
%! [w, t] = ricemath_solar_bulk('ross_temperature', col, 20, 45);
%! [v, s, st] = ricemath_solar_bulk('ross_temperature', col, 20, 45, 'Summary', true, ...
%!                                  'Limits', [25 40], 'Histogram', [20 60 8]);
%! assert(v, w);
%! assert(s, t);
%! ok = (t == 0);
%! x = w(ok);
%! assert(st.summary.count, sum(ok));
%! assert(st.summary.failed, sum(~ok));
%! assert(st.summary.mean, mean(x), 1e-12 * abs(mean(x)));
%! assert(st.summary.std_dev, std(x), 1e-10 * std(x));
%! assert(st.summary.min, min(x));
%! assert(st.summary.max, max(x));
%! rows = find(ok) - 1;
%! [~, i] = min(x);
%! assert(st.summary.min_row, rows(i));
%! [~, i] = max(x);
%! assert(st.summary.max_row, rows(i));
%! assert(st.limits.below, [sum(x < 25); sum(x < 40)]);
%! assert(st.limits.at_or_above, [sum(x >= 25); sum(x >= 40)]);
%! assert(st.histogram.below, sum(x < 20));
%! assert(st.histogram.above, sum(x >= 60));
%! assert(sum(st.histogram.counts) + st.histogram.below + st.histogram.above, sum(ok));

%!test
%! % Given Values false, then VALUE is empty and the statistics are the same.
%! col = linspace(100, 1099, 30)';
%! [~, ~, a] = ricemath_solar_bulk('ross_temperature', col, 20, 45, 'Summary', true);
%! [v, ~, b] = ricemath_solar_bulk('ross_temperature', col, 20, 45, 'Summary', true, ...
%!                                 'Values', false);
%! assert(isempty(v));
%! assert(a.summary.count, b.summary.count);
%! assert(a.summary.max, b.summary.max);

%!test
%! % Given two partial statistics, when merged, then the result equals the statistics of the
%! % joined rows.
%! col = [linspace(100, 1099, 40), -1, 5000]';
%! opts = {'Summary', true, 'Limits', [25 40], 'Histogram', [20 60 8]};
%! [~, ~, whole] = ricemath_solar_bulk('ross_temperature', col, 20, 45, opts{:});
%! [~, ~, a] = ricemath_solar_bulk('ross_temperature', col(1:17), 20, 45, opts{:});
%! [~, ~, b] = ricemath_solar_bulk('ross_temperature', col(18:end), 20, 45, opts{:}, ...
%!                                 'FirstRow', 17);
%! m = ricemath_solar_bulk_merge(a, b);
%! assert(m.summary.count, whole.summary.count);
%! assert(m.summary.failed, whole.summary.failed);
%! assert(m.summary.min, whole.summary.min);
%! assert(m.summary.max, whole.summary.max);
%! assert(m.summary.min_row, whole.summary.min_row);
%! assert(m.summary.max_row, whole.summary.max_row);
%! assert(m.summary.mean, whole.summary.mean, 1e-12 * abs(whole.summary.mean));
%! assert(m.summary.std_dev, whole.summary.std_dev, 1e-10 * whole.summary.std_dev);
%! assert(m.limits, whole.limits);
%! assert(m.histogram.counts, whole.histogram.counts);

%!test
%! % Given zero good rows, then the call raises no error and the count is 0.
%! [~, ~, st] = ricemath_solar_bulk('ross_temperature', [-1; -2; -3], 20, 45, 'Summary', true);
%! assert(st.summary.count, 0);
%! assert(st.summary.failed, 3);

%!error <unknown option> ricemath_solar_bulk('ross_temperature', 1, 20, 45, 'Nope', 1)
