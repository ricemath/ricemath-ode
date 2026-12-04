function result = rosenbrock23_work_len(varargin)
% ROSENBROCK23_WORK_LEN Call C rosenbrock23_work_len.
% Usage: result = ricemath.ode.rosenbrock23_work_len(varargin)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% default_options accepts an optional single precision exemplar.
% Outputs: numeric array or struct with C field names; single stays single.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ode_call('rosenbrock23_work_len', varargin{:});
end
