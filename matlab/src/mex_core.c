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

static void check_args(int argc, const mxArray *argv[], int count, int optional)
{
    if (argc < 1 || !mxIsLogicalScalar(argv[0]) ||
        (argc != count + 1 && !(optional && argc == 2))) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Wrong number of inputs");
    }
    for (int i = 1; i < argc; ++i) {
        if (!mxIsDouble(argv[i]) || mxIsComplex(argv[i]) || mxIsSparse(argv[i]) ||
            (i > 1 && mxGetNumberOfElements(argv[i]) != mxGetNumberOfElements(argv[1]))) {
            mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Expected equal full real arrays");
        }
    }
    if (count == 5 && mxGetNumberOfElements(argv[1]) != 1) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Options fields must be scalar");
    }
}

#include "ricemath_ode_mex_table.h"

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[80];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Expected a function name and one output");
    }
    if ((strcmp(name, "functions") == 0 && nrhs != 1) ||
        (strcmp(name, "version") == 0 && nrhs != 1 && nrhs != 2)) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Command takes no inputs");
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, sizeof(entries) / sizeof(entries[0]));
        for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(entries[i].name));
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
