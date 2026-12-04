function [result, err] = band_lu_det(varargin)
% BAND_LU_DET Call C band_lu_det.
% Usage: result = ricemath.ode.band_lu_det(ab, n, kl, ku, pivots)
% Inputs: real arrays; counts are dimensionless, step sizes use time units.
% Options: rtol dimensionless, atol in state units, step sizes in time units.
% Outputs: column buffer, or struct of C output buffers and out record; single input selects single output.
% Errors: ricemath:ode:<kind name>, with C field and reason.
% f(t,y): n derivatives; jac(t,y): [row-major J; dfdt].
% g(t,y), observe(t,y): real scalar; nonzero observe stops.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_ode_call('band_lu_det', nargout, varargin{:});
end
