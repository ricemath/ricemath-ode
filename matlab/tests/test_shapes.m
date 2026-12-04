function test_shapes()
    % TEST_SHAPES Check slice buffers and guarded callbacks.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! assert(ricemath.ode.error_norm([1; 1], [0; 0], [0; 0], 2, 1, 0), 1);
%! fail('ricemath.ode.error_norm(1, [0; 0], [0; 0], 2, 1, 0)', 'length');
%!test
%! options = ricemath.ode.default_options();
%! try
%!     ricemath.ode.solve(0, @(t, y) error('user:original', 'original'), 0, 1, 1, 1, options);
%!     error('test:missing', 'Expected callback failure');
%! catch fault
%!     assert(fault.identifier, 'user:original');
%! end
