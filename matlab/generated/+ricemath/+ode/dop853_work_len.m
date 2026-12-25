function [result, err] = dop853_work_len(varargin)
% DOP853_WORK_LEN Call C dop853_work_len.
% Usage: result = ricemath.ode.dop853_work_len(n)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: real numeric array with the broadcast input shape; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('dop853_work_len', nargout, varargin{:});
end
