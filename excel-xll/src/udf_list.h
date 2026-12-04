/* Function, Excel identifier, signature shape, help with units. */
UDF(error_norm, ERROR_NORM, norm, "Dimensionless RMS scaled error; err,y0,y1 in state units; atol in state units; rtol dimensionless.")
UDF(hermite, HERMITE, hermite, "Cubic Hermite state; step rows t0,t1 (time),y0,y1 (state),f0,f1 (state/time); t in time units; out selects count.")
UDF(work_len, WORK_LEN, length, "Adaptive solver work values (dimensionless); stages,n integers from 0 to 16777216.")
UDF(richardson_work_len, RICHARDSON_WORK_LEN, length, "Richardson solver work values (dimensionless); stages,n integers from 0 to 16777216.")
