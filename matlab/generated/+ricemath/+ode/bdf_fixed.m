function [result, err] = bdf_fixed(varargin)
% BDF_FIXED Call C bdf_fixed.
% Usage: result = ricemath.ode.bdf_fixed(order, steps, f, jac, t0, h, hist, y, n)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: column buffer, or struct of C output buffers and out record; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].
% g(t,y), observe(t,y): real scalar; nonzero observe stops.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('bdf_fixed', nargout, varargin{:});
end
