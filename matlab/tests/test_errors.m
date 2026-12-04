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
