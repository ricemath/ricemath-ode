function result = lu_det(varargin)
% LU_DET Call C lu_det.
% Usage: result = ricemath.ode.lu_det(a, n, pivots)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: real numeric array with the broadcast input shape; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ode_call('lu_det', varargin{:});
end
