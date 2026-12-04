function result = method_stages(varargin)
% METHOD_STAGES Call C method_stages.
% Usage: result = ricemath.ode.method_stages(varargin)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% default_options accepts an optional single precision exemplar.
% Outputs: numeric array or struct with C field names; single stays single.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ode_call('method_stages', varargin{:});
end
