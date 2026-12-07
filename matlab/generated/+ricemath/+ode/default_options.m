function [result, err] = default_options(varargin)
% DEFAULT_OPTIONS Call C default_options.
% Usage: result = ricemath.ode.default_options([precision_exemplar])
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: options struct: rtol, atol, first_step, max_step, max_steps; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('default_options', nargout, varargin{:});
end
