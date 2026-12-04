function test_errors()
    % TEST_ERRORS Check the public two-output C error contract.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid options, the two-output wrapper returns the C error detail.
%! options = struct('rtol', 1, 'atol', 1, 'first_step', 0, ...
%!                  'max_step', Inf, 'max_steps', 1);
%! options.rtol = -1;
%! [result, err] = ricemath.ode.validate_options(options);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'rtol');
%! assert(err.reason, 'must be finite and at least 0');
%! assert(err.message, 'invalid input rtol: must be finite and at least 0');
%! assert(~isfield(err, 'found_value'));
%! assert(~isfield(err, 'index'));
%!test
%! % Given valid options, the two-output wrapper returns an empty error.
%! options = struct('rtol', 1, 'atol', 1, 'first_step', 0, ...
%!                  'max_step', Inf, 'max_steps', 1);
%! [result, err] = ricemath.ode.validate_options(options);
%! assert(isempty(err));
%! assert(result, options);

%!test
%! % Given each remaining core error, both output forms keep kind, text and details.
%! options = ricemath.ode.default_options();
%! options.max_steps = 1; options.first_step = .01;
%! cases = {
%!     'solve', {0, @(t, y) -y, 0, 1, 1, 1, options}, ...
%!         'too_many_steps', 'found_value', .01, 'too many steps, stopped at t = 0.01';
%!     'lu_factor', {[0; 0; 0; 1], 2}, ...
%!         'singular_matrix', 'index', uint64(0), 'singular matrix at column 0';
%!     'solve', {0, @(t, y) NaN, 0, 1, 1, 1, options}, ...
%!         'non_finite_value', 'found_value', 0, 'non-finite value of f at t = 0';
%! };
%! for item = 1:rows(cases)
%!     name = cases{item, 1}; args = cases{item, 2};
%!     [result, err] = feval(['ricemath.ode.' name], args{:});
%!     assert(isempty(result));
%!     assert(err.kind_name, cases{item, 3});
%!     assert(err.(cases{item, 4}), cases{item, 5});
%!     assert(err.message, cases{item, 6});
%!     assert(~isfield(err, 'expected'));
%!     assert(~isfield(err, 'position'));
%!     try
%!         feval(['ricemath.ode.' name], args{:});
%!         error('test:missing', 'Expected C error');
%!     catch fault
%!         assert(fault.identifier, ['ricemath:ode:' err.kind_name]);
%!         assert(fault.message, err.message);
%!     end
%! end
%!test
%! % Given invalid options, one output throws the same message as the error record.
%! options = ricemath.ode.default_options(); options.rtol = -1;
%! [result, err] = ricemath.ode.validate_options(options);
%! assert(err.position, 0);
%! try
%!     result = ricemath.ode.validate_options(options);
%!     error('test:missing', 'Expected C error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:ode:invalid_input');
%!     assert(fault.message, err.message);
%! end
%!test
%! % Given a callback making a failed nested call, its detail stays independent.
%! options = ricemath.ode.default_options(); options.max_steps = 1;
%! f = @(t, y) ricemath.ode.lu_factor(0, 1);
%! try
%!     [result, err] = ricemath.ode.solve(0, f, 0, 1, 1, 1, options);
%!     error('test:missing', 'Expected callback error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:ode:singular_matrix');
%!     assert(fault.message, 'singular matrix at column 0');
%! end
