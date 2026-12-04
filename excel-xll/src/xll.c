#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <stddef.h>
#include "ricemath_ode.h"
#include <math.h>
#include <float.h>
#include <stdlib.h>
#include <string.h>
static int finite_number(double value) { return value >= -DBL_MAX && value <= DBL_MAX; }
static ExcelCallback12 callback;
static int Excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) { return callback(fn, count, args, out); }
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *result_cells;
static XLOPER12 *error(int32_t status) {
    result.xltype = xltypeErr;
    int32_t kind = rm_ode_error_kind(status);
    result.val.err = kind == RM_ODE_INVALID_INPUT || kind == RM_ODE_NON_FINITE_VALUE ? xlerrNum : xlerrValue;
    return &result; }

static XLOPER12 *number(double value, int32_t status) {
    if (status != 0) { return error(status); }

    if (!finite_number(value)) { return error(RM_ODE_NON_FINITE_VALUE); }

    result.xltype = xltypeNum; result.val.num = value; return &result; }

typedef struct { XLOPER12 coerced; double *values; size_t n; int owned; } Slice;
static void release(Slice *slice) {
    free(slice->values);
    if (slice->owned != 0) { XLOPER12 *args[] = {&slice->coerced}; (void)Excel12v(xlFree, NULL, 1, args); }
}
static int coerce(XLOPER12 *input, Slice *slice) {
    XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (callback == NULL || input == NULL || Excel12v(xlCoerce, &slice->coerced, 2, args) != xlretSuccess) { return 0; }

    slice->owned = 1;
    const XLOPER12 *v = &slice->coerced;
    if ((v->xltype & 0xFFFU) != xltypeMulti || v->val.array.rows < 0 || v->val.array.columns < 0) { return 0; }

    size_t rows = (size_t)v->val.array.rows;
    size_t cols = (size_t)v->val.array.columns;
    if (cols != 0 && rows > (size_t)PTRDIFF_MAX / sizeof(XLOPER12) / cols) { return 0; }

    slice->n = rows * cols;
    if (slice->n != 0 && v->val.array.lparray == NULL) { return 0; }

    slice->values = malloc((slice->n == 0 ? 1 : slice->n) * sizeof(double));
    if (slice->values == NULL) { return 0; }

    for (size_t i = 0; i < slice->n; ++i) {
        const XLOPER12 *cell = &v->val.array.lparray[i];
        if ((cell->xltype & 0xFFFU) == xltypeNum) { slice->values[i] = cell->val.num;
        } else if ((cell->xltype & 0xFFFU) == xltypeInt) { slice->values[i] = cell->val.w;
        } else { return 0; }

        if (!finite_number(slice->values[i])) { return 0; }

    }
    return 1; }

typedef int32_t (*LengthFn)(size_t, size_t, size_t *, rm_ode_error_detail *);
static XLOPER12 *length_call(LengthFn fn, double stages, double n) {
    if (!finite_number(stages) || !finite_number(n) || stages < 0 || n < 0 || stages > 16777216 || n > 16777216 || floor(stages) != stages || floor(n) != n) { return error(RM_ODE_INVALID_INPUT); }

    size_t value = 0; int32_t status = fn((size_t)stages, (size_t)n, &value, NULL); return number((double)value, status); }

static XLOPER12 *norm_call(XLOPER12 *err, XLOPER12 *y0, XLOPER12 *y1, double atol, double rtol) {
    Slice e = {0};
    Slice a = {0};
    Slice b = {0}; double value = 0; int32_t status = RM_ODE_INVALID_INPUT;
    if (finite_number(atol) && finite_number(rtol) && atol >= 0 && rtol >= 0 && coerce(err, &e) && coerce(y0, &a) && coerce(y1, &b) && a.n >= e.n && b.n >= e.n) {
        status = rm_ode_error_norm(e.values, a.values, b.values, e.n, atol, rtol, &value, NULL); }

    release(&e); release(&a); release(&b); return number(value, status); }

static int32_t interpolate(Slice *s, double t, Slice *o) {
    size_t cols = (size_t)s->coerced.val.array.columns;
    size_t n = o->n < cols ? o->n : cols;
    if (s->n < 6 * cols || n > (size_t)INT32_MAX || n > (size_t)PTRDIFF_MAX / sizeof(XLOPER12)) { return RM_ODE_INVALID_INPUT; }
    rm_ode_accepted step = {s->values[0], s->values[cols], s->values + 2 * cols, s->values + 3 * cols, s->values + 4 * cols, s->values + 5 * cols, n};
    int32_t status = rm_ode_hermite(&step, t, o->values, n, NULL);
    if (status != 0) { return status; }
    for (size_t i = 0; i < n; ++i) { if (!finite_number(o->values[i])) { return RM_ODE_NON_FINITE_VALUE; } }
    XLOPER12 *cells = realloc(result_cells, (n == 0 ? 1 : n) * sizeof(XLOPER12));
    if (cells == NULL) { return RM_ODE_UNKNOWN_ERROR; }
    result_cells = cells;
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = o->values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)n;
    return 0; }

static XLOPER12 *hermite_call(XLOPER12 *input, double t, XLOPER12 *out) {
    Slice s = {0}; Slice o = {0}; int32_t status = RM_ODE_INVALID_INPUT;
    if (coerce(input, &s) && coerce(out, &o) && s.coerced.val.array.rows == 6 && s.coerced.val.array.columns > 0 && finite_number(t)) { status = interpolate(&s, t, &o); }
    release(&s); release(&o); return status == 0 ? &result : error(status); }

#define WRAP_length(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double stages, double n); XLOPER12 *WINAPI xll_##name(double stages, double n) { return length_call(rm_ode_##name, stages, n); }
#define WRAP_norm(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *e, XLOPER12 *a, XLOPER12 *b, double atol, double rtol); XLOPER12 *WINAPI xll_##name(XLOPER12 *e, XLOPER12 *a, XLOPER12 *b, double atol, double rtol) { return norm_call(e, a, b, atol, rtol); }
#define WRAP_hermite(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *s, double t, XLOPER12 *o); XLOPER12 *WINAPI xll_##name(XLOPER12 *s, double t, XLOPER12 *o) { return hermite_call(s, t, o); }
#define UDF(name, id, shape, help) WRAP_##shape(name)
#include "udf_list.h"
#undef UDF
#define TYPE_length "QBB$"
#define TYPE_norm "QQQQBB$"
#define TYPE_hermite "QQBQ$"
#define ARGS_length "stages,n"
#define ARGS_norm "err,y0,y1,atol,rtol"
#define ARGS_hermite "step,t,out"
#define COUNT_length 2
#define COUNT_norm 5
#define COUNT_hermite 3
#define HELP_length "Tableau stage count, dimensionless integer, 0 to 16777216.", "State dimension, dimensionless integer, 0 to 16777216."
#define HELP_norm "Error estimates, state units, range read row by row; may be empty.", "Initial state, state units, at least as many values as err.", "Final state, state units, at least as many values as err.", "Absolute tolerance, state units, nonnegative; scale must be nonzero.", "Relative tolerance, dimensionless, nonnegative."
#define HELP_hermite "Six rows: t0, t1 (one time each), y0, y1 (state units), f0, f1 (state/time).", "Time, preferably within the step; outside extrapolates.", "Output range, state units; its cell count selects the returned component count."
static int text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t n = strlen(source); if (n > 255) { return 0; }

    buffer[0] = (XCHAR)n; for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)source[i]; }

    value->xltype = xltypeStr; value->val.str = buffer; return 1; }

static int register_udf(const XLOPER12 *module, const char *fn, const char *type, const char *id, const char *names, const char *help, const char *const *helps, size_t count) {
    XLOPER12 fields[15] = {0};
    XLOPER12 response = {0}; XLOPER12 *args[15]; XCHAR strings[13][256];
    const char *texts[] = {fn, type, id, names, "ricemath ode", "", "", help};
    fields[0] = *module; fields[5].xltype = xltypeNum; fields[5].val.num = 1;
    size_t j = 0;
    for (size_t i = 1; i < 10; ++i) { if (i != 5) { if (j >= sizeof texts / sizeof texts[0] || !text(&fields[i], strings[j], texts[j])) { return 0; 
}++j; }
}
    if (count > 5) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (!text(&fields[10 + i], strings[8 + i], helps[i])) { return 0; } }
    for (size_t i = 0; i < 10 + count; ++i) { args[i] = &fields[i]; }

    int status = Excel12v(xlfRegister, &response, (int)(10 + count), args); XLOPER12 *free_args[] = {&response};
    int ok = status == xlretSuccess && response.xltype == xltypeNum; (void)Excel12v(xlFree, NULL, 1, free_args); return ok; }

__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof callback == sizeof address, "function pointer size"); memcpy((void *)&callback, (const void *)&address, sizeof callback); if (callback == NULL) { return 0; }

    XLOPER12 module = {0}; if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }

    int ok = 1;
#define UDF(name, id, shape, help) ok = register_udf(&module, "xll_" #name, TYPE_##shape, "ODE." #id, ARGS_##shape, help, (const char *const[]){HELP_##shape}, COUNT_##shape) && ok;
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&module}; (void)Excel12v(xlFree, NULL, 1, args); return ok; }

__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { free(result_cells); result_cells = NULL; return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR title[256];
    if (action == NULL || (action->xltype != xltypeNum && action->xltype != xltypeInt) || (action->xltype == xltypeNum ? action->val.num != 1 : action->val.w != 1)) { return error(RM_ODE_UNKNOWN_ERROR); }

    (void)text(&result, title, "ricemath ode"); return &result; }

