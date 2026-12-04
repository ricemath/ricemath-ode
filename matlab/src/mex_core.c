/* Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_ode.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static void check_status(int32_t status, const rm_ode_error_detail *detail)
{
    if (status != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:ode:%s",
                       rm_ode_error_kind_name(status));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}

static double integer_arg(double value, double lower, double upper)
{
    if (!isfinite(value) || value < lower || value >= upper || floor(value) != value) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Expected a representable integer");
    }
    return value;
}

static mxArray *number(double value, bool single_precision)
{
    mxArray *result = mxCreateNumericMatrix(1, 1,
        single_precision ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (single_precision) { *(float *)mxGetData(result) = (float)value; }
    else { *(double *)mxGetData(result) = value; }
    return result;
}

#include "ricemath_ode_mex_table.h"

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[80];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Expected a function name and one output");
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, sizeof(entries) / sizeof(entries[0]));
        for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
            mxSetCell(plhs[0], i, mxCreateString(entries[i].name));
        }
        return;
    }
    if (strcmp(name, "version") == 0) { plhs[0] = mxCreateString(rm_ode_version()); return; }
    for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (strcmp(name, entries[i].name) == 0) {
            plhs[0] = entries[i].call(nrhs - 1, prhs + 1);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Unknown function: %s", name);
}
