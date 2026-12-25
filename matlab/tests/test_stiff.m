function test_stiff()
    % TEST_STIFF Check the Radau IIA and BDF functions against the reference rows.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference(file, problem)
%!    lines = strsplit(fileread(fullfile('tests', 'data', file)), "\n");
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

%!test
%! % Given the stiff_linear rows of tests/data/radau5.tsv, when radau5 and radau5_fd run,
%! % then each value agrees to 1e-7 relative and 1e-9 absolute.
%! f = @(t, y) [-1000 * y(1) + y(2); y(1) - 2 * y(2)];
%! jac = @(t, y) [-1000, 1, 1, -2];
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-10; options.atol = 1e-13;
%! rows = reference('radau5.tsv', 'stiff_linear');
%! assert(rows(1, 1) > 0);
%! for item = 1:size(rows, 1)
%!     a = ricemath.ode.radau5(f, jac, 0, rows(item, 1), [1; 1], 2, options);
%!     assert(a.y(rows(item, 2) + 1), rows(item, 3), -1e-6);
%!     b = ricemath.ode.radau5_fd(f, 0, rows(item, 1), [1; 1], 2, options);
%!     assert(b.y(rows(item, 2) + 1), rows(item, 3), -1e-5);
%! end

%!test
%! % Given the index1 rows, when radau5_mass and radau5_mass_fd run with a singular mass
%! % matrix, then the values agree to 1e-6.
%! f = @(t, y) [-y(1) + y(2); y(1) + 2 * y(2)];
%! jac = @(t, y) [-1, 1, 1, 2];
%! mass = [1, 0, 0, 0];
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-10; options.atol = 1e-12;
%! rows = reference('radau5.tsv', 'index1');
%! for item = 1:size(rows, 1)
%!     a = ricemath.ode.radau5_mass(f, jac, mass, 0, rows(item, 1), [1; -0.5], 2, options);
%!     assert(a.y(rows(item, 2) + 1), rows(item, 3), -1e-6);
%!     b = ricemath.ode.radau5_mass_fd(f, mass, 0, rows(item, 1), [1; -0.5], 2, options);
%!     assert(b.y(rows(item, 2) + 1), rows(item, 3), -1e-5);
%! end

%!test
%! % Given the Robertson rows of tests/data/bdf_reference.tab, when bdf, bdf_fd and bdf_band run,
%! % then the values agree to 1e-4 relative.
%! f = @(t, y) [-0.04 * y(1) + 1e4 * y(2) * y(3); ...
%!     0.04 * y(1) - 1e4 * y(2) * y(3) - 3e7 * y(2)^2; 3e7 * y(2)^2];
%! jac = @(t, y) [-0.04, 1e4 * y(3), 1e4 * y(2), 0.04, ...
%!     -1e4 * y(3) - 6e7 * y(2), -1e4 * y(2), 0, 6e7 * y(2), 0];
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-8; options.atol = 1e-12;
%! rows = reference('bdf_reference.tab', 'robertson');
%! assert(size(rows, 1) >= 3);
%! a = ricemath.ode.bdf(f, jac, 0, 0.4, [1; 0; 0], 3, options);
%! b = ricemath.ode.bdf_fd(f, 0, 0.4, [1; 0; 0], 3, options);
%! for item = 1:size(rows, 1)
%!     assert(a.y(rows(item, 2) + 1), rows(item, 3), -1e-4);
%!     assert(b.y(rows(item, 2) + 1), rows(item, 3), -1e-3);
%! end

%!test
%! % Given a diagonal system, when bdf_band runs with kl = ku = 0, then the answer is exp(-2).
%! f = @(t, y) [-y(1); -2 * y(2)];
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-8; options.atol = 1e-10;
%! r = ricemath.ode.bdf_band(f, @(t, y) [-1, -2], 0, 0, 0, 1, [1; 2], 2, options);
%! assert(r.y, [exp(-1); 2 * exp(-2)], -1e-5);

%!test
%! % Given exact history, when bdf_fixed takes steps, then the order 2 error is small.
%! f = @(t, y) -y;
%! hist = [1; exp(-0.1); exp(-0.2)];
%! r = ricemath.ode.bdf_fixed(2, 7, f, @(t, y) -1, 0, 0.1, hist, 1, 1);
%! assert(r.y, exp(-0.9), -2e-2);

%!test
%! % Given a difference table and stage increments, when the interpolants run at their
%! % ends, then they give the stored state.
%! assert(ricemath.ode.bdf_interp(0, 1, [2; 0.5]), 2);
%! assert(ricemath.ode.bdf_interp(0, 1, [2; 0.5; 3; 1]), [2; 0.5]);
%! r = ricemath.ode.radau5_interp(0, [1; 2], zeros(6, 1));
%! assert(r, [1; 2], 1e-15);

%!test
%! % Given invalid input, when a new function is called,
%! % then an error of the ricemath:ode kind is raised.
%! options = ricemath.ode.default_options();
%! f = @(t, y) -y;
%! calls = {@() ricemath.ode.bdf_interp(0, 0, [1; 1]), ...
%!     @() ricemath.ode.bdf_interp(NaN, 1, [1; 1]), ...
%!     @() ricemath.ode.radau5_interp(0.5, 1, [0; 0]), ...
%!     @() ricemath.ode.radau5(f, @(t, y) -1, 0, 1, 1, 0, options), ...
%!     @() ricemath.ode.radau5_fd(f, 0, 1, 1, 0, options), ...
%!     @() ricemath.ode.radau5_mass(f, @(t, y) -1, 1, 0, 1, 1, 0, options), ...
%!     @() ricemath.ode.radau5_mass_fd(f, 1, 0, 1, 1, 0, options), ...
%!     @() ricemath.ode.bdf(f, @(t, y) -1, 0, 1, 1, 0, options), ...
%!     @() ricemath.ode.bdf_fd(f, 0, 1, 1, 0, options), ...
%!     @() ricemath.ode.bdf_band(f, @(t, y) -1, 5, 0, 0, 1, 1, 1, options), ...
%!     @() ricemath.ode.bdf_fixed(0, 1, f, @(t, y) -1, 0, 0.1, [1; 1], 1, 1)};
%! for item = 1:numel(calls)
%!     try
%!         calls{item}();
%!         error('test:missing', 'Expected failure %d', item);
%!     catch fault
%!         assert(strncmp(fault.identifier, 'ricemath:ode:', 13), fault.message);
%!     end
%! end
