function test_docs(document)
    % TEST_DOCS  Keep the documented script, output and API list executable.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename("fullpath"))));
    if nargin == 0
        document = fileread(fullfile(root, "docs", "matlab.md"));
    end
    example = fullfile(root, "matlab", "examples", "example.m");
    pattern = '```matlab\n([^`]*)```\n\n```text\n([^`]*)```';
    [blocks, starts] = regexp(document, pattern, 'tokens', 'start');
    assert(numel(blocks) >= 55, "expected an example for every function");
    found = false;
    for number = 1:numel(blocks)
        found = found || strcmp(blocks{number}{1}, fileread(example));
        line = sum(document(1:starts(number)) == newline) + 1;
        actual = evalc_block(blocks{number}{1});
        expected_lines = strsplit(blocks{number}{2}, "\n");
        actual_lines = strsplit(actual, "\n");
        assert(numel(actual_lines) == numel(expected_lines), ...
               sprintf("docs/matlab.md line %d: output line count differs", line));
        for index = 1:numel(expected_lines)
            assert(strcmp(actual_lines{index}, expected_lines{index}), ...
                   sprintf("docs/matlab.md line %d: expected <%s>, got <%s>", ...
                           line + index, expected_lines{index}, actual_lines{index}));
        end
    end
    assert(found, "documented MATLAB block differs from example.m");
    [status, listed] = system("python3 -I tools/matlab/gen_mex.py --list");
    assert(status == 0);
    names = strsplit(strtrim(listed), "\n");
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ["`ricemath.solar." names{index} "("])), ...
               ["missing documented function: " names{index}]);
    end
end

function actual = evalc_block(code)
    % EVALC_BLOCK  Run one documented block in its own workspace and return its printed text.
    actual = evalc(code);
end

%!test
%! % Given the published example, running it must match both fenced blocks.
%! test_docs();

%!test
%! % Given an edited output line, the check must fail with its document line number.
%! document = fileread('docs/matlab.md');
%! changed = strrep(document, 'julian_day 246', 'julian_day changed246');
%! assert(!strcmp(document, changed));
%! fail('test_docs(changed)', 'docs/matlab.md line [0-9]+: expected');
