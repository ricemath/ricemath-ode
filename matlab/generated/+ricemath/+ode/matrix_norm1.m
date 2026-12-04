function result = matrix_norm1(varargin)
% MATRIX_NORM1 Call C matrix_norm1.
% Usage: result = ricemath.ode.matrix_norm1(a, n)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: real numeric array with the broadcast input shape; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ode_call('matrix_norm1', varargin{:});
end
