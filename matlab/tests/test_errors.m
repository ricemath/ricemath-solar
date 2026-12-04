function test_errors()
    % TEST_ERRORS  Error contracts are exercised by the Octave test blocks below.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input, both output forms preserve the core error detail.
%! [r, e] = ricemath.solar.haurwitz_ghi(-1);
%! assert(isempty(r));
%! assert(e.status, 257);
%! assert(e.kind_name, "invalid_input");
%! assert(e.position, 0);
%! assert(e.field, "zenith");
%! assert(e.set, 0);
%! assert(e.reason, "must be finite and in its stated interval");
%! assert(e.message, ["invalid input zenith: " e.reason]);
%! assert(!isfield(e, "found_value"));
%! try
%!   r = ricemath.solar.haurwitz_ghi(-1);
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(caught.identifier, "ricemath:solar:invalid_input");
%!   assert(!isempty(strfind(caught.message, e.message)));
%! end

%!test
%! % Given no finite value, both forms preserve the reason without an argument.
%! [r, e] = ricemath.solar.relative_air_mass(91);
%! assert(isempty(r));
%! assert(e.status, 2);
%! assert(e.kind_name, "no_value");
%! assert(!isfield(e, "position"));
%! assert(e.field, "");
%! assert(e.set, 0);
%! assert(e.reason, "the zenith angle is above 90 degrees");
%! assert(e.message, ["no value: " e.reason]);
%! try
%!   r = ricemath.solar.relative_air_mass(91);
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(caught.identifier, "ricemath:solar:no_value");
%!   assert(!isempty(strfind(caught.message, e.message)));
%! end

%!test
%! % Given a successful call, the error output is empty and values keep their type.
%! [r, e] = ricemath.solar.haurwitz_ghi(single(0));
%! assert(isempty(e));
%! assert(isa(r, "single"));
%! [r, e] = ricemath.solar.haurwitz_ghi([0, -1]);
%! assert(isempty(r));
%! assert(e.status, 257);
%! [r, e] = ricemath.solar.haurwitz_ghi([]);
%! assert(isempty(r) && isempty(e));

%!test
%! % Given invalid table values, both forms use the C argument position after angles_len.
%! for precision = {"double", "single"}
%!   cast = str2func(precision{1});
%!   args = {cast(30), cast([0, 90]), cast([1, -1])};
%!   [r, e] = ricemath.solar.table_iam(args{:});
%!   assert(isempty(r));
%!   assert(e.status, 1025);
%!   assert(e.position, 3);
%!   assert(e.field, "values");
%!   assert(e.set, 0);
%!   assert(e.message, ["invalid input values: " e.reason]);
%!   try
%!     r = ricemath.solar.table_iam(args{:});
%!     error("test:missing", "missing error");
%!   catch caught
%!     assert(caught.identifier, "ricemath:solar:invalid_input");
%!     assert(!isempty(strfind(caught.message, e.message)));
%!   end
%! end
