function test_errors()
    % TEST_ERRORS Check both public error forms and caller-owned details.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! [result, err] = ricemath.ode.method_stages(99);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.position, 0);
%! assert(err.field, 'method');
%! assert(err.message, ['invalid input method: ' err.reason]);
%! try
%!     ricemath.ode.method_stages(99);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:ode:invalid_input');
%!     assert(fault.message, err.message);
%! end
%! [result, err] = ricemath.ode.method_stages(0);
%! assert(result, 4);
%! assert(isempty(err));

%!test
%! % A singular matrix supplies an integer detail in both precisions.
%! for value = {0, single(0)}
%!     [result, err] = ricemath.ode.lu_factor(value{1}, 1);
%!     assert(isempty(result));
%!     assert(err.kind_name, 'singular_matrix');
%!     assert(err.index, uint64(0));
%!     assert(err.message, 'singular matrix at column 0');
%!     try
%!         ricemath.ode.lu_factor(value{1}, 1);
%!         error('test:missing', 'Expected an error');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:ode:singular_matrix');
%!         assert(fault.message, err.message);
%!     end
%! end

%!test
%! % Solver errors expose time, and never suppress the one-output exception.
%! names = {'step_size_too_small', 'too_many_steps', 'non_finite_value'};
%! for precision = {0, single(0)}
%!     for kind = 1:3
%!         options = ricemath.ode.default_options(precision{1});
%!         rhs = @(t, y) -y;
%!         if kind == 1
%!             options.first_step = eps(class(precision{1}))^2;
%!         elseif kind == 2
%!             options.max_steps = 1;
%!         else
%!             rhs = @(t, y) NaN(size(y));
%!         end
%!         args = {0, rhs, 1, 2, cast(1, class(precision{1})), 1, options};
%!         [result, err] = ricemath.ode.solve(args{:});
%!         assert(isempty(result));
%!         assert(err.status, kind + 1);
%!         assert(err.kind_name, names{kind});
%!         assert(isfield(err, 'found_value'));
%!         assert(isfinite(err.found_value));
%!         assert(~isfield(err, 'index'));
%!         assert(~isfield(err, 'position'));
%!         if kind ~= 2
%!             assert(err.found_value, 1);
%!         end
%!         try
%!             ricemath.ode.solve(args{:});
%!             error('test:missing', 'Expected an error');
%!         catch fault
%!             assert(fault.identifier, ['ricemath:ode:' names{kind}]);
%!             assert(fault.message, err.message);
%!         end
%!     end
%! end

%!test
%! [result, err] = ricemath.ode.solve(0, @(t, y) NaN, 1.1, 2, 1, 1, ...
%!                                   ricemath.ode.default_options());
%! assert(isempty(result));
%! assert(err.message, 'non-finite value of f at t = 1.1');
%! assert(num2hex(err.found_value), num2hex(1.1));

%!test
%! % Given appended method codes, stage counts preserve the original catalog.
%! assert(ricemath.ode.method_stages(0:10), [4 7 6 6 4 1 2 2 2 3 4]);
%! for method = 5:10
%!     result = ricemath.ode.solve_fixed(method, @(t, y) -y, 0, 1, 8, 1, 1);
%!     assert(isfinite(result.y));
%! end
