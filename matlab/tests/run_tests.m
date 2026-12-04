function failures = run_tests()
    % RUN_TESTS  Run every Octave test file and return the number of failures.
    %   FAILURES = run_tests()
    %
    %   Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename("fullpath")), "test_*.m"));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), "verbose");
        failures = failures + max(1, total) - passed;
    end
end
