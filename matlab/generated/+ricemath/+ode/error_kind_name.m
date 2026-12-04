function result = error_kind_name(varargin)
% ERROR_KIND_NAME Call C error_kind_name.
% Usage: result = ricemath.ode.error_kind_name(varargin)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% default_options accepts an optional single precision exemplar.
% Outputs: numeric array or struct with C field names; single stays single.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ode_call('error_kind_name', varargin{:});
end
