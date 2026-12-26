function test_dae()
    % TEST_DAE Check the implicit equation solvers against the reference rows.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference(problem)
%!    lines = strsplit(fileread(fullfile('tests', 'data', 'dae_reference.tab')), "\n");
%!    rows = zeros(0, 3);
%!    for item = 1:numel(lines)
%!        if isempty(lines{item}) || lines{item}(1) == '#' || strncmp(lines{item}, 'function', 8)
%!            continue
%!        end
%!        row = strsplit(lines{item}, "\t");
%!        if strcmp(row{3}, problem)
%!            rows(end + 1, :) = [str2double(row{4}), str2double(row{5}), str2double(row{6})];
%!        end
%!    end
%! end

%!function r = res(t, y, yp)
%!    r = [yp(1) + 0.04 * y(1) - 1e4 * y(2) * y(3); ...
%!         yp(2) - 0.04 * y(1) + 1e4 * y(2) * y(3) + 3e7 * y(2)^2; ...
%!         y(1) + y(2) + y(3) - 1];
%! end

%!function j = jac(t, y, yp, c)
%!    j = [0.04 + c, -1e4 * y(3), -1e4 * y(2), -0.04, ...
%!         1e4 * y(3) + 6e7 * y(2) + c, 1e4 * y(2), 1, 1, 1];
%! end

%!test
%! % Given the Robertson rows of tests/data/dae_reference.tab, when dae and dae_fd run,
%! % then each value agrees to 1e-5 relative and 1e-9 absolute.
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-8; options.atol = 1e-12;
%! rows = reference('robertson');
%! assert(size(rows, 1) >= 3);
%! for item = 1:size(rows, 1)
%!     a = ricemath.ode.dae(@res, @jac, 0, rows(item, 1), [1; 0; 0], [-0.04; 0.04; 0], 3, options);
%!     b = ricemath.ode.dae_fd(@res, 0, rows(item, 1), [1; 0; 0], [-0.04; 0.04; 0], 3, options);
%!     want = rows(item, 3);
%!     assert(abs(a.y(rows(item, 2) + 1) - want) <= 1e-5 * abs(want) + 1e-9);
%!     assert(abs(b.y(rows(item, 2) + 1) - want) <= 1e-5 * abs(want) + 1e-9);
%! end

%!test
%! % Given the Robertson problem, when dae_differential runs, then it agrees with dae.
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-8; options.atol = 1e-12;
%! a = ricemath.ode.dae(@res, @jac, 0, 0.4, [1; 0; 0], [-0.04; 0.04; 0], 3, options);
%! b = ricemath.ode.dae_differential(@res, @jac, [1; 1; 0], 0, 0.4, [1; 0; 0], ...
%!     [-0.04; 0.04; 0], 3, options);
%! assert(b.y(1), a.y(1), -1e-6);
%! assert(b.out.steps > 0);

%!test
%! % Given a diagonal system, when dae_band runs with kl = ku = 0, then y(1) is exp(-1).
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-8; options.atol = 1e-10;
%! r = ricemath.ode.dae_band(@(t, y, yp) yp + y, @(t, y, yp, c) [1 + c, 1 + c], 0, 0, 0, 1, ...
%!     [1; 2], [-1; -2], 2, options);
%! assert(r.y(1), exp(-1), -1e-6);

%!test
%! % Given the Robertson start, when dae_consistent_start and its fd form run, then yp(1) is -0.04.
%! options = ricemath.ode.default_options();
%! a = ricemath.ode.dae_consistent_start(@res, @jac, 0, [1; 0; 0], [0; 0; 0], 3, [1; 1; 0], options);
%! b = ricemath.ode.dae_consistent_start_fd(@res, 0, [1; 0; 0], [0; 0; 0], 3, [1; 1; 0], options);
%! assert(a.yp(1), -0.04, -1e-6);
%! assert(b.yp(1), -0.04, -1e-6);

%!test
%! % Given n = 3, when the work functions run, then each length is positive.
%! assert(ricemath.ode.dae_work_len(3) > 0);
%! assert(ricemath.ode.dae_fd_work_len(3) >= ricemath.ode.dae_work_len(3));
%! assert(ricemath.ode.dae_band_work_len(3, 1, 1) > 0);
%! assert(ricemath.ode.dae_consistent_start_work_len(3) > 0);
%! assert(ricemath.ode.dae_consistent_start_fd_work_len(3) > 0);

%!test
%! % Given single inputs, when dae runs, then it returns a single result near exp(-1).
%! options = ricemath.ode.default_options(single(0));
%! options.rtol = single(1e-5); options.atol = single(1e-8);
%! r = ricemath.ode.dae(@(t, y, yp) yp + y, @(t, y, yp, c) 1 + c, single(0), single(1), ...
%!     single(1), single(-1), 1, options);
%! assert(double(r.y), exp(-1), -1e-3);

%!test
%! % Given a negative rtol, when dae runs, then it fails with a ricemath:ode: error.
%! options = ricemath.ode.default_options();
%! options.rtol = -1;
%! try
%!     ricemath.ode.dae(@res, @jac, 0, 1, [1; 0; 0], [-0.04; 0.04; 0], 3, options);
%!     error('test:missing', 'Expected failure');
%! catch fault
%!     assert(strncmp(fault.identifier, 'ricemath:ode:', 13), fault.message);
%! end

%!test
%! % Given a residual that throws, when dae runs, then the error comes back after the C call.
%! options = ricemath.ode.default_options();
%! try
%!     ricemath.ode.dae(@(t, y, yp) error('test:boom', 'res boom'), @jac, 0, 1, ...
%!         [1; 0; 0], [-0.04; 0.04; 0], 3, options);
%!     error('test:missing', 'Expected failure');
%! catch fault
%!     assert(fault.identifier, 'test:boom');
%! end
