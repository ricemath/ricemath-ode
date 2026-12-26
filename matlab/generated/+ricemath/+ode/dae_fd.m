function [result, err] = dae_fd(varargin)
% DAE_FD Call C dae_fd.
% Usage: result = ricemath.ode.dae_fd(f, t0, t1, y, yp, n, options)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: column buffer, or struct of C output buffers and out record; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% residual(t,y,yp): n values; jac(t,y,yp,c): dF/dy + c dF/dyp, row-major.
% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].
% g(t,y), observe(t,y): real scalar; nonzero observe stops.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('dae_fd', nargout, varargin{:});
end
