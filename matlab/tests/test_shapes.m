function test_shapes()
    % TEST_SHAPES  Slice arguments stay separate from broadcast angle arrays.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Rust sapm_iam(30, &[1, -0.001, 0, 0, 0, 0]) run: 0x3fef0a3d70a3d70a.
%! result = ricemath.solar.sapm_iam(30, [1, -0.001, 0, 0, 0, 0]);
%! assert(num2hex(result), '3fef0a3d70a3d70a');
%! assert(ricemath.solar.sapm_iam([0; 30; 90], [1; -0.001; 0; 0; 0; 0]), [1; result; 0]);

%!test
%! % Rust table_iam(30, &[0, 60, 90], &[1, 0.8, 0]) run: 0x3feccccccccccccd.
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
