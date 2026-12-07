function [result, err] = lu_solve_transpose(varargin)
% LU_SOLVE_TRANSPOSE Call C lu_solve_transpose.
% Usage: result = ricemath.ode.lu_solve_transpose(a, n, pivots, b)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: column buffer, or struct of C output buffers and out record; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].
% g(t,y), observe(t,y): real scalar; nonzero observe stops.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('lu_solve_transpose', nargout, varargin{:});
end
