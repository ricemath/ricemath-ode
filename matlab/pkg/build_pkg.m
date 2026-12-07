function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the repository.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'build_pkg:missing_mex', 'Expected a compiled MEX file');
    out_dir = make_absolute_filename(out_dir);
    % Resolve existing ancestors as well, so symlinks cannot target the checkout.
    ancestor = out_dir;
    suffix = '';
    while exist(ancestor, 'dir') ~= 7
        [parent, leaf] = fileparts(ancestor);
        suffix = fullfile(leaf, suffix);
        ancestor = parent;
    end
    out_dir = fullfile(canonicalize_file_name(ancestor), suffix);
    assert(~strcmp(out_dir, root) && ...
           ~strncmp(out_dir, [root filesep], numel(root) + 1), ...
           'build_pkg:checkout', 'Package output must be outside the checkout');
    mkdir(out_dir);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate_version{1}), 'Package version differs from Cargo.toml');
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-ode-' version{1}];
    package = fullfile(staging, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), inst);
    copyfile(mex_file, fullfile(inst, ['ricemath_ode_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, license{1}), package);
    end
    % Octave requires COPYING; retain both original license filenames too.
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted = ['''' strrep(generator, '''', '''"''"''') ''''];
    [status, names] = system(['python3 -I ' quoted ' --list']);
    assert(status == 0, 'Could not list generated bindings');
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'Could not write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-ode >> Ordinary differential equation solvers\nSolvers and helpers\n');
    for item = strsplit(strtrim(names))
        fprintf(index, ' ricemath.ode.%s\n', item{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end
