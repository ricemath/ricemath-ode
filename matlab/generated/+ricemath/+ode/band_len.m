function [result, err] = band_len(varargin)
% BAND_LEN Call C band_len.
% Usage: result = ricemath.ode.band_len(n, kl, ku)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: real numeric array with the broadcast input shape; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('band_len', nargout, varargin{:});
end
