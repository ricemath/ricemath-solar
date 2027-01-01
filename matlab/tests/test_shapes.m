function test_shapes()
    % TEST_SHAPES  Slice arguments stay separate from broadcast angle arrays.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Rust sapm_iam(30, &[1, -0.001, 0, 0, 0, 0]) via C ABI: 0x3fef0a3d70a3d70a.
%! result = ricemath.solar.sapm_iam(30, [1, -0.001, 0, 0, 0, 0]);
%! assert(num2hex(result), '3fef0a3d70a3d70a');
%! assert(ricemath.solar.sapm_iam([0; 30; 90], [1; -0.001; 0; 0; 0; 0]), [1; result; 0]);

%!test
%! % Rust table_iam(30, &[0, 60, 90], &[1, 0.8, 0]) via C ABI: 0x3feccccccccccccd.
%! result = ricemath.solar.table_iam(30, [0, 60, 90], [1; 0.8; 0]);
%! assert(num2hex(result), '3feccccccccccccd');
%! assert(ricemath.solar.table_iam([0, 30; 60, 90], [0; 60; 90], [1, 0.8, 0]), ...
%!        [1, result; 0.8, 0]);

%!test
%! try
%!     ricemath.solar.sapm_iam(30, ones(1, 5));
%!     error('test:missing', 'expected length error');
%! catch exception
%!     assert(exception.identifier, 'ricemath:solar:size');
%! end
%! try
%!     ricemath.solar.table_iam(30, [0, 90], 1);
%!     error('test:missing', 'expected length error');
%! catch exception
%!     assert(exception.identifier, 'ricemath:solar:invalid_input');
%! end

%!test
%! % Rust f32 runs through the C ABI of the inputs above give 0x3f7851ec and 0x3f666666.
%! result = ricemath.solar.sapm_iam(30, single([1, -0.001, 0, 0, 0, 0]));
%! assert(isa(result, 'single'));
%! assert(num2hex(result), '3f7851ec');
%! result = ricemath.solar.table_iam(single(30), [0, 60, 90], [1, 0.8, 0]);
%! assert(isa(result, 'single'));
%! assert(num2hex(result), '3f666666');
%! assert(size(ricemath.solar.sapm_iam(zeros(0, 3), ones(1, 6))), [0, 3]);

%!test
%! cases = {{'sapm_iam', 30, ones(2, 3)}, ...
%!          {'table_iam', 30, [0, 30; 60, 90], ones(4, 1)}, ...
%!          {'sapm_iam', 30, sparse(ones(1, 6))}, ...
%!          {'table_iam', 30, [0, 90], [1, 1i]}, ...
%!          {'sapm_iam', 30, int32(ones(1, 6))}, ...
%!          {'table_iam', 30, [], []}, ...
%!          {'table_iam', 30, [90, 0], [1, 0]}, ...
%!          {'sapm_iam', 30, [NaN, 0, 0, 0, 0, 0]}};
%! kinds = {'size', 'size', 'type', 'type', 'type', ...
%!          'invalid_input', 'invalid_input', 'invalid_input'};
%! for index = 1:numel(cases)
%!     args = cases{index};
%!     try
%!         ricemath_solar_call(args{:});
%!         error('test:missing', 'expected argument rejection');
%!     catch exception
%!         assert(exception.identifier, ['ricemath:solar:', kinds{index}]);
%!     end
%! end

%!test
%! % Given deferred C number forms, only ratio and integer forms with a plain export may be skipped.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! header = fileread('capi/include/ricemath_solar.h');
%! lines = strsplit(strtrim(skipped), '\n');
%! for index = 1:numel(lines)
%!     if isempty(lines{index})
%!         continue
%!     end
%!     token = regexp(lines{index}, ...
%!                    '^(\w+)_(ratio|i64): the forms of this language come with its own task$', ...
%!                    'tokens', 'once');
%!     assert(~isempty(token), ['unexpected skipped export: ', lines{index}]);
%!     assert(~isempty(strfind(header, [' rm_solar_', token{1}, '('])));
%! end

%!test
%! % No mathematical export required by these bindings is missing from the C header.
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! bound = strsplit(strtrim(listed), '\n');
%! header = fileread('capi/include/ricemath_solar.h');
%! tokens = regexp(header, 'int32_t rm_solar_(\w+)\([^\n]+error_detail \*detail\);', 'tokens');
%! exports = cellfun(@(token) token{1}, tokens, 'UniformOutput', false);
%! exports = exports(cellfun(@(name) isempty(regexp(name, '_(f32|ratio|i64)$', 'once')), exports));
%! missing = setdiff(exports, bound);
%! assert(isequal(missing, cell(1, 0)));

%!test
%! % Expected field bits are supplied by one native Rust fixture_results run in the gate.
%! rows = strsplit(strtrim(fileread(getenv('RICEMATH_SOLAR_RESULTS'))), '\n');
%! rows = rows(~cellfun(@isempty, regexp(rows, '^R\tf64\t(3|4|46)\t', 'once')));
%! names = {'spa_topocentric', 'solar_position', 'sun_rise_transit_set'};
%! numbers = [3, 4, 46];
%! checked = false(1, 3);
%! for index = 1:numel(rows)
%!     columns = strsplit(rows{index}, '\t', 'collapsedelimiters', false);
%!     module = find(numbers == str2double(columns{3}));
%!     if isempty(module) || checked(module) || ~strcmp(columns{7}, '0')
%!         continue
%!     end
%!     args = hex2num(char(strsplit(columns{5}, ',')));
%!     if module == 1
%!         result = ricemath.solar.spa_topocentric(args(1:11), args(12:17));
%!     else
%!         result = feval(['ricemath.solar.', names{module}], args(1), args(2), args(3:8));
%!     end
%!     expected = strsplit(columns{6}, ',');
%!     fields = fieldnames(result);
%!     assert(numel(fields), numel(expected));
%!     for field = 1:numel(fields)
%!         assert(num2hex(result.(fields{field})), expected{field});
%!     end
%!     checked(module) = true;
%!     if all(checked)
%!         break
%!     end
%! end
%! assert(all(checked));

%!test
%! % Fixed-size struct vectors reject bad lengths before entering C.
%! cases = {{'spa_topocentric', zeros(1, 10), zeros(1, 6)}, ...
%!          {'solar_position', 2451545, 64, zeros(1, 5)}, ...
%!          {'sun_rise_transit_set', 2451544.5, 64, zeros(2, 3)}};
%! for index = 1:numel(cases)
%!     try
%!         ricemath_solar_call(cases{index}{:});
%!         error('test:missing', 'expected length error');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:solar:size');
%!     end
%! end
