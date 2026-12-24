function test_measured()
    % TEST_MEASURED  Measured calls: plain path, reference replay, errors, warnings, seams.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given plain numbers, when a function runs, then the result and the errors are the plain ones.
%! assert(ricemath.solar.sandia_module_temperature(800, 25, 2, -3.56, -0.075), 44.582018617322134);
%! assert(class(ricemath.solar.relative_air_mass(single(30))), "single");
%! try
%!   ricemath.solar.relative_air_mass("x");
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(caught.identifier, "ricemath:solar:type");
%!   assert(caught.message, "argument 1 must be a real double or single array");
%! end
%! try
%!   ricemath.solar.relative_air_mass(1, 2);
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(caught.identifier, "ricemath:solar:nargin");
%! end

%!test
%! % Given the reference file, when each function runs with records, then nominal bits, std_dev
%! % and gradient agree, also for inputs with std_dev 0.
%! path = getenv("RICEMATH_UNCERTAIN_REFERENCE");
%! if isempty(path)
%!   path = fullfile("tests", "data", "uncertain_reference.tsv");
%! end
%! rows = strsplit(strtrim(fileread(path)), "\n");
%! close_to = @(a, b) abs(a - b) <= 1e-9 * max([1, abs(a), abs(b)]);
%! checked = 0;
%! lastwarn("");
%! warning("off", "ricemath:solar:near_limit");
%! for r = 2:numel(rows)
%!   c = strsplit(rows{r}, "\t");
%!   parts = strsplit(c{1}, ".");
%!   name = parts{1};
%!   info = ricemath_solar_mex("propagate_info", name);
%!   v = str2double(c(3:9));
%!   u = str2double(c(10:16));
%!   d = str2double(c(17:23));
%!   plain = num2cell(v(1:info.nargs));
%!   args = plain;
%!   for k = 1:info.nargs
%!     if k ~= info.backtrack_arg && (u(k) ~= 0 || mod(k, 2) == 1)
%!       args{k} = struct("value", v(k), "std_dev", u(k));
%!     end
%!   end
%!   nominal = ricemath.solar.(name)(plain{:});
%!   got = ricemath.solar.(name)(args{:});
%!   if numel(parts) == 2
%!     got = got.(parts{2});
%!     nominal = nominal.(parts{2});
%!   end
%!   assert(typecast(got.value, "uint64"), typecast(nominal, "uint64"), [c{1} " nominal bits"]);
%!   assert(close_to(got.std_dev, str2double(c{end})), [c{1} " std_dev"]);
%!   keep = [1:info.backtrack_arg - 1, info.backtrack_arg + 1:info.nargs] .* (info.backtrack_arg > 0) ...
%!          + (1:info.nargs) .* (info.backtrack_arg == 0);
%!   keep = keep(keep > 0);
%!   for k = 1:numel(keep)
%!     assert(close_to(got.gradient(k), d(keep(k))), [c{1} " gradient " num2str(k)]);
%!   end
%!   checked = checked + 1;
%! end
%! warning("on", "ricemath:solar:near_limit");
%! assert(checked > 50);

%!test
%! % Given all-exact inputs, when the call runs, then the std_dev is zero and the gradient is full.
%! r = ricemath.solar.sandia_module_temperature(struct("value", 800, "std_dev", 0), 25, 2, -3.56, -0.075);
%! assert(r.std_dev, 0);
%! assert(numel(r.gradient), 5);
%! assert(r.value, 44.582018617322134);

%!test
%! % Given invalid inputs, when MEX calls run, then each error names its reason.
%! pair = [struct("value", 30, "std_dev", 1), struct("value", 30, "std_dev", 1)];
%! try
%!   ricemath.solar.relative_air_mass(pair);
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(caught.identifier, "ricemath:solar:type");
%!   assert(!isempty(strfind(caught.message, "array of structs")));
%! end
%! for bad = [-1, Inf, NaN]
%!   try
%!     ricemath.solar.relative_air_mass(struct("value", 30, "std_dev", bad));
%!     error("test:missing", "missing error");
%!   catch caught
%!     assert(caught.identifier, "ricemath:solar:invalid_input");
%!     assert(!isempty(strfind(caught.message, "std_dev")));
%!   end
%! end
%! try
%!   ricemath.solar.relative_air_mass(struct("value", 300, "std_dev", 1));
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(caught.identifier, "ricemath:solar:invalid_input");
%!   assert(!isempty(strfind(caught.message, "zenith")));
%! end
%! try
%!   ricemath.solar.relative_air_mass(struct("value", 30));
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(caught.identifier, "ricemath:solar:type");
%! end
%! try
%!   ricemath.solar.julian_day(struct("value", 2000, "std_dev", 1), 1, 1);
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(!isempty(strfind(caught.message, "no measured form")));
%! end
%! [r, e] = ricemath.solar.relative_air_mass(struct("value", 30, "std_dev", -1));
%! assert(isempty(r));
%! assert(e.field, "std_dev");

%!test
%! % Given an input within two std_dev of its limit, when the call runs, then it warns with near_limit.
%! lastwarn("");
%! warning("on", "ricemath:solar:near_limit");
%! r = ricemath.solar.relative_air_mass(struct("value", 89, "std_dev", 1));
%! [text, id] = lastwarn();
%! assert(id, "ricemath:solar:near_limit");
%! assert(!isempty(strfind(text, "zenith")));
%! assert(isfinite(r.value));

%!test
%! % Given a jump, when the call runs, then affected outputs are NaN with a reason and others stay.
%! warning("off", "ricemath:solar:near_limit");
%! r = ricemath.solar.erbs(struct("value", 500, "std_dev", 1), struct("value", 87, "std_dev", 0.5), 1361);
%! assert(isfinite(r.ghi.value));
%! assert(isnan(r.dni.value));
%! assert(isnan(r.dhi.std_dev));
%! assert(!isempty(r.unavailable.dni));
%! assert(isfield(r.unavailable, "dhi"));
%! assert(!isfield(r.unavailable, "ghi"));
%! try
%!   ricemath.solar.erbs_diffuse_fraction(struct("value", 0.22, "std_dev", 0.05));
%!   error("test:missing", "missing error");
%! catch caught
%!   assert(caught.identifier, "ricemath:solar:no_value");
%! end
%! warning("on", "ricemath:solar:near_limit");

%!test
%! % Given correlated inputs, when the gradient is used, then a covariance matches the call.
%! r = ricemath.solar.faiman_temperature(struct("value", 800, "std_dev", 8), ...
%!                                       struct("value", 25, "std_dev", 0.5), 2, 25, 6);
%! u = [8, 0.5, 0, 0, 0];
%! assert(sqrt(sum((r.gradient .* u) .^ 2)), r.std_dev, 1e-12);

%!test
%! % Given a site as a cell array, when solar_position runs, then the site records are inputs.
%! site = {40, -105, 0, 1013.25, 15, struct("value", 0.5667, "std_dev", 0.01)};
%! r = ricemath.solar.solar_position(2451545, 64, site);
%! assert(numel(r.zenith.gradient), 8);
%! plain = ricemath.solar.solar_position(2451545, 64, [40 -105 0 1013.25 15 0.5667]);
%! assert(r.zenith.value, plain.zenith(1));
