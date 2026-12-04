function [result, err] = solve_event_dir(varargin)
% SOLVE_EVENT_DIR Call C solve_event_dir.
% Usage: result = ricemath.ode.solve_event_dir(method, f, g, t0, t1, y, n, options, direction)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: column buffer, or struct of C output buffers and out record; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].
% g(t,y), observe(t,y): real scalar; nonzero observe stops.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('solve_event_dir', nargout, varargin{:});
end
