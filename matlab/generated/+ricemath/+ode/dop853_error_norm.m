function [result, err] = dop853_error_norm(varargin)
% DOP853_ERROR_NORM Call C dop853_error_norm.
% Usage: result = ricemath.ode.dop853_error_norm(err5, err3, y0, y1, n, atol, rtol)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: column buffer, or struct of C output buffers and out record; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].
% g(t,y), observe(t,y): real scalar; nonzero observe stops.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('dop853_error_norm', nargout, varargin{:});
end
