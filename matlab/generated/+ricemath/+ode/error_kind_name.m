function [result, err] = error_kind_name(varargin)
% ERROR_KIND_NAME Call C error_kind_name.
% Usage: result = ricemath.ode.error_kind_name(code)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: character string (cell array for nonscalar error codes); single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('error_kind_name', nargout, varargin{:});
end
