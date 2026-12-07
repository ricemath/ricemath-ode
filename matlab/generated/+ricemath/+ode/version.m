function [result, err] = version(varargin)
% VERSION Call C version.
% Usage: result = ricemath.ode.version()
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: character string (cell array for nonscalar error codes); single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('version', nargout, varargin{:});
end
