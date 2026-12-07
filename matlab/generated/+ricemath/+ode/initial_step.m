function [result, err] = initial_step(varargin)
% INITIAL_STEP Call C initial_step.
% Usage: result = ricemath.ode.initial_step(f, t0, t1, y, f0, n, q, options)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: column buffer, or struct of C output buffers and out record; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].
% g(t,y), observe(t,y): real scalar; nonzero observe stops.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('initial_step', nargout, varargin{:});
end
