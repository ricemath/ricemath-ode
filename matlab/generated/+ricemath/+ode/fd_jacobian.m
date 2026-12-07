function [result, err] = fd_jacobian(varargin)
% FD_JACOBIAN Call C fd_jacobian.
% Usage: result = ricemath.ode.fd_jacobian(f, t, y, n, f0)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: column buffer, or struct of C output buffers and out record; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].
% g(t,y), observe(t,y): real scalar; nonzero observe stops.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('fd_jacobian', nargout, varargin{:});
end
