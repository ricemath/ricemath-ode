function [result, err] = error_kind(varargin)
% ERROR_KIND Call C error_kind.
% Usage: result = ricemath.ode.error_kind(code)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: real numeric array with the broadcast input shape; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('error_kind', nargout, varargin{:});
end
