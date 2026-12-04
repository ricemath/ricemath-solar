function test_pkg(folder)
    % TEST_PKG  Install the archive without using checkout functions or user state.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename("fullpath"))));
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, "s"));
        command = ["addpath(" octave_quote(fullfile(root, "matlab", "tests")) ");" ...
                   "test_pkg(" octave_quote(folder) ");"];
        [status, output] = system(["octave --no-gui --norc --quiet --eval " ...
                                   shell_quote(command)]);
        assert(status == 0, output);
        return
    end
    addpath(fullfile(root, "matlab", "src"), fullfile(root, "matlab", "generated"), ...
            fullfile(root, "target", "matlab"));
    addpath(fullfile(root, "matlab", "pkg"));
    mex_file = which("ricemath_solar_mex");
    expected_version = ricemath.solar.version();
    fail('build_pkg(root, mex_file)', 'outside the checkout');
    fail('build_pkg(fullfile(folder, "missing"), "missing.mex")', 'MEX file must exist');
    archive = build_pkg(fullfile(folder, "build"), mex_file);
    files = dir(fullfile(folder, "build"));
    assert({files(~[files.isdir]).name}, {["ricemath-solar-" expected_version ".tar.gz"]});
    assert(sum([files.isdir]) == 2, "staging directories must be removed");
    unpacked = fullfile(folder, "unpacked");
    mkdir(unpacked);
    untar(archive, unpacked);
    package = fullfile(unpacked, ["ricemath-solar-" expected_version]);
    for licence = {"LICENSE-MIT", "LICENSE-APACHE"}
        assert(fileread(fullfile(package, licence{1})), fileread(fullfile(root, licence{1})));
    end
    description = fileread(fullfile(package, "DESCRIPTION"));
    copyright = regexp(fileread(fullfile(root, "LICENSE-MIT")), ...
                       'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(description, ["Author: " copyright])));
    assert(~isempty(strfind(description, ["Maintainer: " copyright])));
    index_text = fileread(fullfile(package, "INDEX"));
    names = ricemath_solar_call("functions");
    for index = 1:numel(names)
        assert(~isempty(strfind(index_text, [" ricemath.solar." names{index} newline])));
    end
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
    assert(ricemath.solar.version(), expected_version);
    pkg("unload", "ricemath-solar");
    pkg("uninstall", "-local", "ricemath-solar");
    assert(isempty(pkg("list")));
end

function quoted = octave_quote(value)
    % Quote a literal Octave character vector for the isolated test process.
    quoted = ["'" strrep(value, "'", "''") "'"];
end

function quoted = shell_quote(value)
    % Quote the Octave expression as one POSIX shell argument.
    quoted = [char(39) strrep(value, char(39), char([39, 34, 39, 34, 39])) char(39)];
end

%!test
%! % Given a built MEX file, a temporary package must install, load and call the library.
%! test_pkg();
