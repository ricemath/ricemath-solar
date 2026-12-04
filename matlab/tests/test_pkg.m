function test_pkg()
    % TEST_PKG  Install the archive without using checkout functions or user state.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename("fullpath"))));
    original_path = path();
    [prefix, archprefix] = pkg("prefix");
    local_list = pkg("local_list");
    global_list = pkg("global_list");
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, original_path, prefix, archprefix, ...
                                            local_list, global_list));
    addpath(fullfile(root, "matlab", "pkg"));
    mex_file = which("ricemath_solar_mex");
    archive = build_pkg(fullfile(folder, "build"), mex_file);
    assert(exist(archive, "file") == 2);
    pkg("prefix", fullfile(folder, "prefix"), fullfile(folder, "arch"));
    pkg("local_list", fullfile(folder, "local.list"));
    pkg("global_list", fullfile(folder, "global.list"));
    pkg("install", "-local", archive);
    rmpath(fullfile(root, "matlab", "src"), fullfile(root, "matlab", "generated"), ...
            fileparts(mex_file));
    clear ricemath_solar_mex ricemath_solar_call;
    pkg("load", "ricemath-solar");
    assert(strncmp(which("ricemath_solar_mex"), folder, numel(folder)));
    assert(strncmp(which("ricemath_solar_call"), folder, numel(folder)));
    result = ricemath.solar.absolute_air_mass([1, 2], 101325);
    assert(result, [1, 2]);
    assert(ricemath.solar.version(), "0.1.0");
    pkg("unload", "ricemath-solar");
    pkg("uninstall", "-local", "ricemath-solar");
    assert(isempty(pkg("list")));
end

function restore_package(folder, original_path, prefix, archprefix, local_list, global_list)
    % Restore the caller even if an installation assertion fails.
    clear ricemath_solar_mex ricemath_solar_call;
    path(original_path);
    pkg("prefix", prefix, archprefix);
    pkg("local_list", local_list);
    pkg("global_list", global_list);
    if exist(folder, "dir")
        rmdir(folder, "s");
    end
end

%!test
%! % Given a built MEX file, a temporary package must install, load and call the library.
%! test_pkg();
