function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Stage a local Octave binary package outside the checkout.
    %   ARCHIVE = build_pkg(OUT_DIR, MEX_FILE) needs Octave, Python 3 and tar.
    %   The MEX file must match the installing Octave and platform.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename("fullpath"))));
    out_dir = external_directory(out_dir, root);
    assert(exist(mex_file, "file") == 3, "MEX file must exist");
    description = fileread(fullfile(root, "matlab", "pkg", "DESCRIPTION"));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, "Cargo.toml"));
    core_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, core_version{1}), "package and Cargo versions differ");
    mkdir(out_dir);
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, "s"));
    name = ["ricemath-solar-" version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, "inst");
    copyfile(fullfile(root, "matlab", "src"), inst);
    copyfile(fullfile(root, "matlab", "generated", "+ricemath"), fullfile(inst, "+ricemath"));
    copyfile(mex_file, fullfile(inst, ["ricemath_solar_mex." mexext()]));
    copyfile(fullfile(root, "matlab", "pkg", "DESCRIPTION"), package);
    copyfile(fullfile(root, "LICENSE-MIT"), fullfile(package, "COPYING"));
    copyfile(fullfile(root, "LICENSE-MIT"), package);
    copyfile(fullfile(root, "LICENSE-APACHE"), package);
    generator = fullfile(root, "tools", "matlab", "gen_mex.py");
    [status, listed] = system(["python3 -I " shell_quote(generator) " --list"]);
    assert(status == 0, "cannot list the public functions");
    names = strsplit(strtrim(listed), "\n");
    index_file = fopen(fullfile(package, "INDEX"), "w");
    assert(index_file >= 0, "cannot write INDEX");
    close_index = onCleanup(@() fclose(index_file));
    fprintf(index_file, "ricemath-solar >> Solar calculations\nSolar Energy\n");
    for index = 1:numel(names)
        fprintf(index_file, " ricemath.solar.%s\n", names{index});
    end
    fprintf(index_file, " ricemath.solar.version\n");
    clear close_index;
    archive = fullfile(out_dir, [name ".tar.gz"]);
    tar(archive, {name}, stage);
end

function folder = external_directory(folder, root)
    % Resolve existing ancestors so a symlink cannot put staging in the checkout.
    folder = make_absolute_filename(folder);
    ancestor = folder;
    suffix = "";
    while ~exist(ancestor, "dir")
        [parent, leaf, extension] = fileparts(ancestor);
        assert(~strcmp(parent, ancestor), "output directory has no existing ancestor");
        suffix = fullfile([leaf extension], suffix);
        ancestor = parent;
    end
    folder = fullfile(canonicalize_file_name(ancestor), suffix);
    root = canonicalize_file_name(root);
    assert(~strcmp(folder, root) && ~strncmp(folder, [root filesep], numel(root) + 1), ...
           "package output must be outside the checkout");
end

function quoted = shell_quote(value)
    % Quote a repository path as one POSIX shell argument.
    quoted = [char(39) strrep(value, char(39), char([39, 34, 39, 34, 39])) char(39)];
end
