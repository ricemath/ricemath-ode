/* Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_ode.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static bool check_status(int32_t status, const rm_ode_error_detail *detail,
                         mxArray **error) {
    if (status == 0) { return false; }
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    *error = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(*error, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(*error, 0, "kind_name", mxCreateString(rm_ode_error_kind_name(status)));
    mxSetField(*error, 0, "field", mxCreateString(detail->field));
    mxSetField(*error, 0, "reason", mxCreateString(detail->reason));
    if (status >= 256) {
        const int32_t position = status / 256 - 1;
        mxAddField(*error, "position");
        mxSetField(*error, 0, "position", mxCreateDoubleScalar((double)position));
    }
    const char *numeric[] = {"expected", "found", "index", "expected_value", "found_value"};
    for (size_t i = 0; i < 5; ++i) {
        if ((detail->set & (1u << i)) == 0) { continue; }
        mxAddField(*error, numeric[i]);
        mxArray *value;
        if (i < 3) {
            const uint64_t counts[] = {detail->expected, detail->found, detail->index};
            value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            *(uint64_t *)mxGetData(value) = counts[i];
        } else {
            value = mxCreateDoubleScalar(i == 3 ? detail->expected_value : detail->found_value);
        }
        mxSetField(*error, 0, numeric[i], value);
    }
    return true;
}
static double integer_arg(double value, double lower, double upper) {
    if (!isfinite(value) || value < lower || value >= upper || floor(value) != value) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Expected a representable integer");
    }
    return value;
}
static mxArray *number(double value, bool single_precision) {
    mxArray *result = mxCreateNumericMatrix(1, 1,
        single_precision ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (single_precision) { *(float *)mxGetData(result) = (float)value; }
    else { *(double *)mxGetData(result) = value; }
    return result;
}
static void check_args(int argc, const mxArray *argv[], int count, int optional) {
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
static void require(bool valid) { if (!valid) { mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Invalid input shape or type"); } }
static double scalar(const mxArray *value) { require(mxIsNumeric(value) && !mxIsComplex(value) && !mxIsSparse(value) && mxGetNumberOfElements(value) == 1); return mxGetScalar(value); }
static size_t vector_length(const mxArray *value) { require(mxIsDouble(value) && !mxIsComplex(value) && !mxIsSparse(value) && mxGetNumberOfDimensions(value) == 2 && (mxGetM(value) <= 1 || mxGetN(value) <= 1)); return mxGetNumberOfElements(value); }
static void require_length(size_t found, size_t expected) { if (found < expected) { mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Invalid slice length"); } }
static size_t product(size_t left, size_t right) { require(right == 0 || left <= SIZE_MAX / right); return left * right; }
static void copy_in(const mxArray *source, void *dest, size_t length, bool integer, bool single_precision) { const double *values = mxGetPr(source); for (size_t i = 0; i < length; ++i) { if (integer) { ((size_t *)dest)[i] = (size_t)integer_arg(values[i], 0, (double)SIZE_MAX); } else if (single_precision) { ((float *)dest)[i] = (float)values[i]; } else { ((double *)dest)[i] = values[i]; } } }
static void copy_flags(const mxArray *source, uint8_t *dest, size_t length) { const double *values = mxGetPr(source); for (size_t i = 0; i < length; ++i) { dest[i] = values[i] != 0.0 ? 1U : 0U; } }
static mxArray *pack_vector(const void *source, size_t length, bool integer, bool single_precision) { mxArray *result = mxCreateNumericMatrix((mwSize)length, 1, single_precision ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL); for (size_t i = 0; i < length; ++i) { double value = 0; if (integer) { value = (double)((const size_t *)source)[i]; } else if (single_precision) { value = (double)((const float *)source)[i]; } else { value = ((const double *)source)[i]; } if (single_precision) { ((float *)mxGetData(result))[i] = (float)value; } else { mxGetPr(result)[i] = value; } } return result; }
typedef struct { const mxArray *handles[4]; mxArray *arguments[3]; size_t jac_len; } callback_context;
static mxArray *callback_call(callback_context *context, size_t slot, mxArray *time, mxArray *state) { context->arguments[0] = mxDuplicateArray(context->handles[slot]); context->arguments[1] = time; context->arguments[2] = state; mxArray *result = NULL; (void)mexCallMATLAB(1, &result, 3, context->arguments, "feval"); for (size_t i = 0; i < 3; ++i) { mxDestroyArray(context->arguments[i]); } return result; }
static mxArray *pack_stats(const rm_ode_stats *stats) { const char *fields[] = {"steps", "accepted", "rejected", "evaluations", "jacobians"}; const uint32_t values[] = {stats->steps, stats->accepted, stats->rejected, stats->evaluations, stats->jacobians}; mxArray *result = mxCreateStructMatrix(1, 1, 5, fields); for (size_t i = 0; i < 5; ++i) { mxSetField(result, 0, fields[i], mxCreateDoubleScalar((double)values[i])); } return result; }
static const mxArray *field(const mxArray *value, const char *name) { require(mxIsStruct(value) && mxGetNumberOfElements(value) == 1); const mxArray *result = mxGetField(value, 0, name); require(result != NULL); return result; }
#include "ricemath_ode_mex_table.h"
static void finish_call(mxArray *outputs[], int count, mxArray *error) {
    if (error == NULL) { return; }
    outputs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (count > 1) { mxDestroyArray(outputs[1]); outputs[1] = error; return; }
    char identifier[96];
    const int32_t status = (int32_t)mxGetScalar(mxGetField(error, 0, "status"));
    (void)snprintf(identifier, sizeof(identifier), "ricemath:ode:%s",
                   rm_ode_error_kind_name(status));
    mexErrMsgIdAndTxt(identifier, "%s", "C call failed; use the public wrapper for details");
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[80];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Expected a function name and at most two outputs");
    }
    if ((strcmp(name, "functions") == 0 && nrhs != 1) ||
        (strcmp(name, "version") == 0 && nrhs != 1 && nrhs != 2)) {
        mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Command takes no inputs");
    }
    if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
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
            mxArray *error = NULL;
            plhs[0] = entries[i].call(nrhs - 1, prhs + 1, &error);
            finish_call(plhs, nlhs, error);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:ode:invalid_input", "Unknown function: %s", name);
}
