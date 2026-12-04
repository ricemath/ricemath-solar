function test_docs(document)
    % TEST_DOCS  Keep the documented script, output and API list executable.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename("fullpath"))));
    if nargin == 0
        document = fileread(fullfile(root, "docs", "matlab.md"));
    end
    example = fullfile(root, "matlab", "examples", "example.m");
    section = regexp(document, '## Example\n([\s\S]*)', 'tokens', 'once');
    code = regexp(section{1}, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(strcmp(code{1}, fileread(example)), "documented MATLAB block differs from example.m");
    marker = '<!-- expected output of matlab/examples/example.m -->';
    start = strfind(document, marker);
    assert(numel(start) == 1, "expected exactly one output marker");
    output = regexp(document(start:end), '```text\n([\s\S]*?)```', 'tokens', 'once');
    actual = evalc('eval(fileread(example))');
    expected_lines = strsplit(output{1}, "\n");
    actual_lines = strsplit(actual, "\n");
    assert(numel(actual_lines) == numel(expected_lines), "example output line count differs");
    first = strfind(document, ["```text" newline output{1}]);
    line = sum(document(1:first) == newline) + 1;
    for index = 1:numel(expected_lines)
        assert(strcmp(actual_lines{index}, expected_lines{index}), ...
               sprintf("docs/matlab.md line %d: expected <%s>, got <%s>", ...
                       line + index, expected_lines{index}, actual_lines{index}));
    end
    [status, listed] = system("python3 -I tools/matlab/gen_mex.py --list");
    assert(status == 0);
    names = strsplit(strtrim(listed), "\n");
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ["`ricemath.solar." names{index} "("])), ...
               ["missing documented function: " names{index}]);
    end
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
