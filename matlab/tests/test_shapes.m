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
%! % All mathematical C exports must be bound; status helpers are gateway commands.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(isempty(strtrim(skipped)));
