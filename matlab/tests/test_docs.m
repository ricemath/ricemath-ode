function test_docs(document)
    % TEST_DOCS Keep the documented script, output and function catalog checked.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread(fullfile('docs', 'matlab.md'));
    end
    marker = '<!-- expected output of matlab/examples/example.m -->';
    example = fileread(fullfile('matlab', 'examples', 'example.m'));
    script = regexp(document, '```matlab\n([^`]+)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, example), script)), ...
           'Documented MATLAB block differs from matlab/examples/example.m');
    start = strfind(document, marker);
    assert(numel(start) == 1, 'Expected one example output marker');
    block = regexp(document(start:end), '```text\n([^`]+)```', 'tokens', 'once');
    assert(~isempty(block), 'Missing documented output block');
    actual = evalc(example);
    expected_lines = strsplit(block{1}, '\n', 'CollapseDelimiters', false);
    actual_lines = strsplit(actual, '\n', 'CollapseDelimiters', false);
    assert(numel(actual_lines) == numel(expected_lines), 'Example output line count differs');
    for line = 1:numel(expected_lines)
        assert(strcmp(actual_lines{line}, expected_lines{line}), ...
               sprintf('Example output line %d differs: expected "%s", got "%s"', ...
                       line, expected_lines{line}, actual_lines{line}));
    end
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names))
        assert(~isempty(strfind(document, ['ricemath.ode.' name{1} '('])), ...
               ['Missing documented function: ' name{1}]);
    end
end

%!test
%! test_docs();

%!test
%! % Given a changed output line, the checker identifies that exact line.
%! document = fileread(fullfile('docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! output = strfind(document(start:end), sprintf('```text\n')) + start - 1;
%! changed = [document(1:output + 7) 'changed ' document(output + 8:end)];
%! fail('test_docs(changed)', 'Example output line 1 differs');
