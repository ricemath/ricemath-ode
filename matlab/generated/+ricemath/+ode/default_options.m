function result = default_options(varargin)
% DEFAULT_OPTIONS Call C default_options.
% Usage: result = ricemath.ode.default_options(varargin)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% default_options accepts an optional single precision exemplar.
% Outputs: numeric array or struct with C field names; single stays single.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ode_call('default_options', varargin{:});
end
