function test_coverage()
    % TEST_COVERAGE Each C function of the header has a MATLAB function or a reason.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function excused = binding_exceptions()
%!    excused = {'radau5_observe', 'bdf_observe', 'radau5_work_len', 'radau5_fd_work_len', ...
%!               'bdf_work_len', 'bdf_fd_work_len', 'bdf_band_work_len', 'radau5_tableau', ...
%!               'dae_observe', 'dae_work_len', 'dae_fd_work_len', 'dae_band_work_len', ...
%!               'dae_consistent_start_work_len', ...
%!               'dae_consistent_start_fd_work_len'};
%! end

%!function missing = uncovered(header, folder, excused)
%!    names = regexp(fileread(header), 'rm_ode_([a-z0-9_]+)\(', 'tokens');
%!    names = unique(cellfun(@(c) c{1}, names, 'UniformOutput', false));
%!    names = names(cellfun(@isempty, regexp(names, '_f32$', 'once')));
%!    missing = {};
%!    for item = 1:numel(names)
%!        present = exist(fullfile(folder, [names{item} '.m']), 'file');
%!        if ~present && ~any(strcmp(names{item}, excused))
%!            missing{end + 1} = names{item};
%!        end
%!    end
%! end

%!test
%! % Given the C header, when the folder matlab/generated is read, then each double-precision
%! % function has a file, or the exception list gives the reason.
%! % Reasons: the observer functions call back with the step tables of the method, which
%! % the callback guard of this package does not pass to MATLAB; the work length of a
%! % method is not needed because the package makes the work memory itself;
%! % radau5_tableau gives two fixed constant tables that the page of the method prints.
%! % dae_observe calls back with the difference table of the method, as bdf_observe.
%! excused = binding_exceptions();
%! folder = fullfile('matlab', 'generated', '+ricemath', '+ode');
%! missing = uncovered(fullfile('capi', 'include', 'ricemath_ode.h'), folder, excused);
%! assert(isempty(missing), ['missing MATLAB functions: ' strjoin(missing, ', ')]);

%!test
%! % Given a copy of the folder without one new function, when the coverage check runs,
%! % then it names the function.
%! copy = tempname();
%! mkdir(copy);
%! confirm_recursive_rmdir(false, 'local');
%! cleanup = onCleanup(@() rmdir(copy, 's'));
%! source = fullfile('matlab', 'generated', '+ricemath', '+ode');
%! files = dir(fullfile(source, '*.m'));
%! for item = 1:numel(files)
%!     if ~strcmp(files(item).name, 'bdf_interp.m')
%!         copyfile(fullfile(source, files(item).name), copy);
%!     end
%! end
%! excused = binding_exceptions();
%! missing = uncovered(fullfile('capi', 'include', 'ricemath_ode.h'), copy, excused);
%! assert(missing, {'bdf_interp'});

%!test
%! % Given the binding exceptions, when the shared coverage table is read,
%! % then every exception has exactly one MATLAB row with a reason and no gap line.
%! document = fileread(fullfile('docs', 'language-coverage.md'));
%! rows = regexp(document, '(?m)^\| matlab \| ([a-z0-9_]+) \| ([^|\n]+) \|$', 'tokens');
%! names = cellfun(@(row) row{1}, rows, 'UniformOutput', false);
%! assert(sort(names), sort(binding_exceptions()));
%! assert(all(cellfun(@(row) ~isempty(strtrim(row{2})), rows)));
%! gaps = strsplit(fileread(fullfile('tools', 'language_gaps', 'matlab.txt')), "\n");
%! assert(~any(ismember(names, gaps)));
