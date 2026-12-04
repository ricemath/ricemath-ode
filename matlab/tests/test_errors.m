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
