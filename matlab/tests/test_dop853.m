% Copyright (c) 2026 Kevin J. Rice
%!test
%! % Given the mpmath rows of tests/data/dop853.tsv, when dop853_solve runs,
%! % then values agree to 1e-11.
%! lines = strsplit(fileread(fullfile('tests', 'data', 'dop853.tsv')), "\n");
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-13; options.atol = 1e-14;
%! decay = @(t, y) -y; oscillator = @(t, y) [y(2); -y(1)];
%! count = 0;
%! for item = 1:numel(lines)
%!     if isempty(lines{item}) || lines{item}(1) == '#' || strncmp(lines{item}, 'function', 8)
%!         continue
%!     end
%!     row = strsplit(lines{item}, "\t");
%!     t = str2double(row{4}); index = str2double(row{5}); want = str2double(row{6});
%!     if strcmp(row{3}, 'decay')
%!         got = ricemath.ode.dop853_solve(decay, 0, t, 1, 1, options);
%!     else
%!         got = ricemath.ode.dop853_solve(oscillator, 0, t, [1; 0], 2, options);
%!     end
%!     assert(abs(got.y(index + 1) - want) < 1e-11);
%!     count = count + 1;
%! end
%! assert(count, 18);
%!test
%! % Given one step, when dense output is prepared, then its ends match the step.
%! f = @(t, y) [y(2); -y(1)];
%! y = [1; 0];
%! k = zeros(26, 1); k(1:2) = f(0, y);
%! s = ricemath.ode.dop853_step(f, 0, 0.3, y, 2, k);
%! k16 = zeros(32, 1); k16(1:26) = s.k;
%! r = ricemath.ode.dop853_dense_prepare(f, 0, 0.3, y, 2, s.y_new, k16);
%! assert(numel(r.rc), 14);
%! assert(ricemath.ode.dop853_dense_eval(0, 0.3, y, 2, r.rc, 0), y);
%! assert(ricemath.ode.dop853_dense_eval(0, 0.3, y, 2, r.rc, 0.3), s.y_new, 1e-14);
%! assert(ricemath.ode.dop853_work_len(2), 52);
%!test
%! % Given known errors, when the norm is taken, then it follows the combined rule.
%! sc = 2e-6; q5 = (3e-9 / sc)^2; q3 = (4e-9 / sc)^2;
%! got = ricemath.ode.dop853_error_norm(3e-9, 4e-9, 1, 0.5, 1, 1e-6, 1e-6);
%! assert(got, q5 / sqrt(q5 + 0.01 * q3), 1e-13);
%! assert(ricemath.ode.dop853_error_norm(0, 0, 1, 1, 1, 1e-6, 1e-6), 0);
%!test
%! % Given output times and an event, when solved, then the result matches the exact answer.
%! f = @(t, y) [y(2); -y(1)];
%! options = ricemath.ode.default_options();
%! options.rtol = 1e-13; options.atol = 1e-14;
%! d = ricemath.ode.dop853_solve_dense(f, 0, [1; 0], 2, [0.5; 1; 2], options);
%! assert(d.y_out(1:2:end), cos([0.5; 1; 2]), 1e-10);
%! e = ricemath.ode.dop853_solve_event(f, @(t, y) y(1), 0, 3, [1; 0], 2, options);
%! assert(e.out.found);
%! assert(e.out.t, pi / 2, 1e-9);
%!test
%! % Given invalid input or a failing callback, when called, then an error is raised.
%! options = ricemath.ode.default_options();
%! try
%!     ricemath.ode.dop853_solve(@(t, y) -y, 0, 1, 1, 0, options);
%!     error('test:missing', 'Expected failure');
%! catch fault
%!     assert(strncmp(fault.identifier, 'ricemath:ode:', 13));
%! end
%! try
%!     ricemath.ode.dop853_solve(@(t, y) error('user:boom', 'boom'), 0, 1, 1, 1, options);
%!     error('test:missing', 'Expected failure');
%! catch fault
%!     assert(fault.identifier, 'user:boom');
%! end
