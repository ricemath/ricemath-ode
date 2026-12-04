function test_pkg(work, archive)
    % TEST_PKG Install and exercise a package independently of checkout paths.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        root = pwd();
        work = tempname();
        mkdir(work);
        cleanup = onCleanup(@() rmdir(work, 's'));
        old_path = path();
        restore_path = onCleanup(@() path(old_path));
        addpath(fullfile(root, 'matlab', 'pkg'));
        before = snapshot();
        archive = build_pkg(fullfile(work, 'build'), which('ricemath_ode_mex'));
        assert(exist(archive, 'file'), 2);
        % A child process isolates pkg's registry without touching user settings.
        expression = sprintf('addpath(%s); test_pkg(%s, %s)', ...
                             quote(fullfile(root, 'matlab', 'tests')), quote(work), quote(archive));
        command = ['octave --no-gui --no-window-system --norc --no-site-file --quiet --eval ' ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, output);
        after = snapshot();
        assert(after, before, 'Package build and install must leave the checkout unchanged');
        clear cleanup;
        assert(exist(work, 'dir'), 0);
        return
    end
    pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'local_packages'));
    pkg('global_list', fullfile(work, 'global_packages'));
    pkg('install', '-local', archive);
    cleanup = onCleanup(@() uninstall());
    pkg('load', 'ricemath-ode');
    installed = which('ricemath_ode_mex');
    assert(strncmp(installed, work, numel(work)), 'Gateway must come from the installed package');
    assert(ricemath.ode.work_len(4, 2), 12);
    options = ricemath.ode.default_options(single(0));
    result = ricemath.ode.solve(1, @(t, y) -y, 0, 1, single(1), 1, options);
    assert(isa(result.y, 'single'));
    assert(abs(double(result.y) - exp(-1)) < .001);
end

function uninstall()
    % Remove the temporary installation even if a package assertion fails.
    pkg('unload', 'ricemath-ode');
    pkg('uninstall', '-local', 'ricemath-ode');
end

function text = quote(text)
    % Quote an Octave character string in the child expression.
    text = ['''' strrep(text, '''', '''''') ''''];
end

function text = shell_quote(text)
    % Quote a POSIX shell argument, including embedded apostrophes.
    text = ['''' strrep(text, '''', '''"''"''') ''''];
end

function contents = snapshot()
    % Compare file contents independently of the launcher's commit timing.
    [status, names] = system(['git ls-files --cached --others --exclude-standard ' ...
                              'matlab docs/matlab.md README.md']);
    assert(status, 0);
    names = unique(strsplit(strtrim(names), '\n'));
    contents = [names; cellfun(@fileread, names, 'UniformOutput', false)];
end

%!test
%! test_pkg();
