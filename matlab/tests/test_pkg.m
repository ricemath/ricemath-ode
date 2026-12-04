function test_pkg()
    % TEST_PKG Install and exercise a package independently of checkout paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = pwd();
    work = tempname();
    mkdir(work);
    old_path = path();
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    cleanup = onCleanup(@() restore(work, old_path, prefix, archprefix, ...
                                    local_list, global_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    [status, before] = system('git status --short --untracked-files=all');
    assert(status, 0);
    mex_file = which('ricemath_ode_mex');
    pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'local_packages'));
    pkg('global_list', fullfile(work, 'global_packages'));
    archive = build_pkg(fullfile(work, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_ode_mex ricemath_ode_call;
    pkg('load', 'ricemath-ode');
    installed = which('ricemath_ode_mex');
    assert(strncmp(installed, work, numel(work)), 'Gateway must come from the installed package');
    assert(ricemath.ode.work_len(4, 2), 12);
    options = ricemath.ode.default_options(single(0));
    result = ricemath.ode.solve(1, @(t, y) -y, 0, 1, single(1), 1, options);
    assert(isa(result.y, 'single'));
    assert(abs(double(result.y) - exp(-1)) < .001);
    pkg('unload', 'ricemath-ode');
    pkg('uninstall', '-local', 'ricemath-ode');
    [status, after] = system('git status --short --untracked-files=all');
    assert(status, 0);
    assert(after, before, 'Package build and install must leave the checkout unchanged');
    clear cleanup;
    assert(exist(work, 'dir'), 0);
end

function restore(work, old_path, prefix, archprefix, local_list, global_list)
    % Restore package configuration and remove only this test's temporary tree.
    packages = pkg('list');
    if any(cellfun(@(item) strcmp(item.name, 'ricemath-ode') && ...
                   strncmp(item.dir, work, numel(work)), packages))
        pkg('unload', 'ricemath-ode');
        pkg('uninstall', '-local', 'ricemath-ode');
    end
    clear ricemath_ode_mex ricemath_ode_call;
    path(old_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    pkg('global_list', global_list);
    rmdir(work, 's');
end

%!test
%! test_pkg();
