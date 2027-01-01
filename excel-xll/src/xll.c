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

        /* the core judges non-finite values; band storage legitimately holds NaN padding */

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

static int integer(double v) { return finite_number(v) && v >= 0 && v <= 16777216 && floor(v) == v; }
static XLOPER12 *array_result(const double *values, size_t n, const size_t *pivots, size_t np) {
    if (n > (size_t)INT32_MAX || np > (size_t)INT32_MAX - n || n + np > (size_t)PTRDIFF_MAX / sizeof(XLOPER12)) { return error(RM_ODE_INVALID_INPUT); }
    XLOPER12 *cells = realloc(result_cells, (n + np == 0 ? 1 : n + np) * sizeof *cells);
    if (cells == NULL) { return error(RM_ODE_UNKNOWN_ERROR); } result_cells = cells;
    for (size_t i = 0; i < n + np; ++i) { double v = i < n ? values[i] : (double)pivots[i - n]; cells[i].xltype = xltypeNum; cells[i].val.num = v; } /* band storage keeps NaN padding: the core already rejected non-finite results */
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)(n + np); return &result;
}
/* Interpolation helpers: each returns the n state values of the interpolant as one row. */
static XLOPER12 *interp_done(const double *values, size_t n, int32_t status) {
    if (status == 0) { for (size_t i = 0; i < n; ++i) { if (!finite_number(values[i])) { return error(RM_ODE_NON_FINITE_VALUE); } } }
    return status == 0 ? array_result(values, n, NULL, 0) : error(status);
}
static XLOPER12 *bdf_interp_call(double s, double order, XLOPER12 *d, double n) {
    Slice ds = {0}; double *out = NULL; int32_t status = RM_ODE_INVALID_INPUT; size_t count = 0;
    if (integer(order) && integer(n) && n >= 1 && coerce(d, &ds)) {
        count = (size_t)n; out = calloc(count, sizeof *out);
        if (out == NULL) { status = RM_ODE_UNKNOWN_ERROR; }
        else { status = rm_ode_bdf_interp(s, (size_t)order, ds.values, ds.n, out, count, NULL); }
    }
    XLOPER12 *v = interp_done(out, count, status); release(&ds); free(out); return v;
}
static XLOPER12 *radau5_interp_call(double theta, XLOPER12 *y0, XLOPER12 *z) {
    Slice ys = {0}; Slice zs = {0}; double *out = NULL; int32_t status = RM_ODE_INVALID_INPUT; size_t n = 0;
    if (coerce(y0, &ys) && coerce(z, &zs) && ys.n >= 1) {
        n = ys.n; out = calloc(n, sizeof *out);
        if (out == NULL) { status = RM_ODE_UNKNOWN_ERROR; }
        else { status = rm_ode_radau5_interp(theta, ys.values, ys.n, zs.values, zs.n, out, n, NULL); }
    }
    XLOPER12 *v = interp_done(out, n, status); release(&ys); release(&zs); free(out); return v;
}
static XLOPER12 *dense_eval_call(double t0, double h, XLOPER12 *y0, XLOPER12 *rc, double t) {
    Slice ys = {0}; Slice rs = {0}; double *out = NULL; int32_t status = RM_ODE_INVALID_INPUT; size_t n = 0;
    if (coerce(y0, &ys) && coerce(rc, &rs) && ys.n >= 1) {
        n = ys.n; out = calloc(n, sizeof *out);
        if (out == NULL) { status = RM_ODE_UNKNOWN_ERROR; }
        else { status = rm_ode_dop853_dense_eval(t0, h, ys.values, ys.n, rs.values, rs.n, t, out, n, NULL); }
    }
    XLOPER12 *v = interp_done(out, n, status); release(&ys); release(&rs); free(out); return v;
}
static XLOPER12 *dop_norm_call(XLOPER12 *err5, XLOPER12 *err3, XLOPER12 *y0, XLOPER12 *y1, double atol, double rtol) {
    Slice e5 = {0}; Slice e3 = {0}; Slice a = {0}; Slice b = {0};
    double value = 0; int32_t status = RM_ODE_INVALID_INPUT;
    if (finite_number(atol) && finite_number(rtol) && atol >= 0 && rtol >= 0 &&
        coerce(err5, &e5) && coerce(err3, &e3) && coerce(y0, &a) && coerce(y1, &b) &&
        e3.n >= e5.n && a.n >= e5.n && b.n >= e5.n) {
        status = rm_ode_dop853_error_norm(e5.values, e3.values, a.values, b.values, e5.n, atol, rtol, &value, NULL);
    }
    release(&e5); release(&e3); release(&a); release(&b); return number(value, status);
}
static XLOPER12 *band_work_length(int32_t (*fn)(size_t, size_t, size_t, size_t *, rm_ode_error_detail *), double n, double kl, double ku) {
    if (!integer(n) || !integer(kl) || !integer(ku)) { return error(RM_ODE_INVALID_INPUT); }
    size_t value = 0; int32_t status = fn((size_t)n, (size_t)kl, (size_t)ku, &value, NULL);
    return number((double)value, status);
}
static XLOPER12 *one_length(int32_t (*fn)(size_t, size_t *, rm_ode_error_detail *), double n) {
    if (!integer(n)) { return error(RM_ODE_INVALID_INPUT); } size_t value = 0; int32_t status = fn((size_t)n, &value, NULL); return number((double)value, status);
}
static XLOPER12 *band_length(double n, double kl, double ku) {
    if (!integer(n) || !integer(kl) || !integer(ku)) { return error(RM_ODE_INVALID_INPUT); }
    size_t value = 0; int32_t status = rm_ode_band_len((size_t)n, (size_t)kl, (size_t)ku, &value, NULL); return number((double)value, status);
}
enum { op_lu_factor, op_lu_solve, op_band_lu_factor, op_band_lu_solve, op_lu_det, op_lu_solve_transpose, op_band_lu_det, op_matrix_norm1, op_lu_rcond1 };
typedef struct { Slice a, p, b; size_t *pivots; size_t n, kl, ku; double anorm, value; } Matrix;
static int32_t matrix_run(int op, Matrix *m) {
    switch (op) {
    case op_lu_factor: return rm_ode_lu_factor(m->a.values, m->a.n, m->n, m->pivots, m->p.n, NULL);
    case op_lu_solve: return rm_ode_lu_solve(m->a.values, m->a.n, m->n, m->pivots, m->p.n, m->b.values, m->b.n, NULL);
    case op_band_lu_factor: return rm_ode_band_lu_factor(m->a.values, m->a.n, m->n, m->kl, m->ku, m->pivots, m->p.n, NULL);
    case op_band_lu_solve: return rm_ode_band_lu_solve(m->a.values, m->a.n, m->n, m->kl, m->ku, m->pivots, m->p.n, m->b.values, m->b.n, NULL);
    case op_lu_det: return rm_ode_lu_det(m->a.values, m->a.n, m->n, m->pivots, m->p.n, &m->value, NULL);
    case op_lu_solve_transpose: return rm_ode_lu_solve_transpose(m->a.values, m->a.n, m->n, m->pivots, m->p.n, m->b.values, m->b.n, NULL);
    case op_band_lu_det: return rm_ode_band_lu_det(m->a.values, m->a.n, m->n, m->kl, m->ku, m->pivots, m->p.n, &m->value, NULL);
    case op_matrix_norm1: return rm_ode_matrix_norm1(m->a.values, m->a.n, m->n, &m->value, NULL);
    default: return rm_ode_lu_rcond1(m->a.values, m->a.n, m->n, m->pivots, m->p.n, m->anorm, m->b.values, m->b.n, &m->value, NULL);
    }
}
static int matrix_inputs(Matrix *m, int op, XLOPER12 *a, XLOPER12 *p, XLOPER12 *b) {
    if (!coerce(a, &m->a) || (p != NULL && !coerce(p, &m->p)) || (b != NULL && !coerce(b, &m->b))) { return 0; }
    m->pivots = calloc(m->p.n == 0 ? 1 : m->p.n, sizeof *m->pivots); if (m->pivots == NULL) { return 0; }
    if (op == op_lu_factor || op == op_band_lu_factor) { return 1; }
    for (size_t i = 0; i < m->p.n; ++i) { if (!integer(m->p.values[i])) { return 0; } m->pivots[i] = (size_t)m->p.values[i]; } return 1;
}
static XLOPER12 *matrix_call(int op, XLOPER12 *a, double n, double kl, double ku, XLOPER12 *p, XLOPER12 *b, double anorm) {
    Matrix m = {0}; int32_t status = RM_ODE_INVALID_INPUT;
    if (integer(n) && integer(kl) && integer(ku) && finite_number(anorm) && matrix_inputs(&m, op, a, p, b)) {
        m.n = (size_t)n; m.kl = (size_t)kl; m.ku = (size_t)ku; m.anorm = anorm; status = matrix_run(op, &m);
    }
    XLOPER12 *out;
    if (status != 0) { out = error(status); }
    else if (op == op_lu_factor || op == op_band_lu_factor) { out = array_result(m.a.values, m.a.n, m.pivots, m.n); }
    else if (op == op_lu_solve || op == op_lu_solve_transpose || op == op_band_lu_solve) { out = array_result(m.b.values, m.n, NULL, 0); }
    else { out = number(m.value, 0); }
    release(&m.a); release(&m.p); release(&m.b); free(m.pivots); return out;
}
static int text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t n = strlen(source); if (n > 255) { return 0; }

    buffer[0] = (XCHAR)n; for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)source[i]; }

    value->xltype = xltypeStr; value->val.str = buffer; return 1; }


static XLOPER12 *method_stages_call(double method) {
    if (!integer(method)) { return error(RM_ODE_INVALID_INPUT); }
    size_t value = 0; int32_t status = rm_ode_method_stages((int32_t)method, &value, NULL);
    return number((double)value, status);
}
static XLOPER12 *validate_options_call(double rtol, double atol, double first_step, double max_step, double max_steps) {
    if (!finite_number(rtol) || !finite_number(atol) || !finite_number(first_step) || !finite_number(max_step) || !integer(max_steps)) { return error(RM_ODE_INVALID_INPUT); }
    rm_ode_options options = {rtol, atol, first_step, max_step, (uint32_t)max_steps};
    int32_t status = rm_ode_validate_options(&options, NULL); return number(0, status);
}
static XLOPER12 *radau5_tableau_call(void) {
    double values[12] = {0}; int32_t status = rm_ode_radau5_tableau(values, values + 3, NULL);
    return status == 0 ? array_result(values, 12, NULL, 0) : error(status);
}
static XLOPER12 *version_call(void) {
    static _Thread_local XCHAR buffer[256];
    return text(&result, buffer, rm_ode_version()) ? &result : error(RM_ODE_UNKNOWN_ERROR);
}
#define WRAP_method(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double method); XLOPER12 *WINAPI xll_##name(double method) { return method_stages_call(method); }
#define TYPE_method "QB$"
#define ARGS_method "method"
#define COUNT_method 1
#define HELP_method "Method ID, dimensionless integer: BS23=0, DOPRI5=1, RKF45=2, CASH_KARP=3, RK4=4."
#define WRAP_options(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double rtol, double atol, double first_step, double max_step, double max_steps); XLOPER12 *WINAPI xll_##name(double rtol, double atol, double first_step, double max_step, double max_steps) { return validate_options_call(rtol, atol, first_step, max_step, max_steps); }
#define TYPE_options "QBBBBB$"
#define ARGS_options "rtol,atol,first_step,max_step,max_steps"
#define COUNT_options 5
#define HELP_options "Relative tolerance, dimensionless, nonnegative.", "Absolute tolerance, state units, nonnegative.", "Initial step, time units; zero selects automatic.", "Maximum step, time units, finite and positive.", "Step limit, dimensionless integer, 1 to 16777216."
#define WRAP_noargs(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(void); XLOPER12 *WINAPI xll_##name(void) { return name##_call(); }
#define TYPE_noargs "Q$"
#define ARGS_noargs ""
#define COUNT_noargs 0
#define HELP_noargs ""
#define WRAP_bandwork(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double kl, double ku); XLOPER12 *WINAPI xll_##name(double n, double kl, double ku) { return band_work_length(rm_ode_##name, n, kl, ku); }
#define TYPE_bandwork "QBBB$"
#define ARGS_bandwork "n,kl,ku"
#define COUNT_bandwork 3
#define HELP_bandwork "State dimension, dimensionless integer.", "Lower bandwidth, dimensionless integer.", "Upper bandwidth, dimensionless integer."
#define WRAP_dopnorm(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *e5, XLOPER12 *e3, XLOPER12 *a, XLOPER12 *b, double atol, double rtol); XLOPER12 *WINAPI xll_##name(XLOPER12 *e5, XLOPER12 *e3, XLOPER12 *a, XLOPER12 *b, double atol, double rtol) { return dop_norm_call(e5, e3, a, b, atol, rtol); }
#define TYPE_dopnorm "QQQQQBB$"
#define ARGS_dopnorm "err5,err3,y0,y1,atol,rtol"
#define COUNT_dopnorm 6
#define HELP_dopnorm "Fifth-order error estimate, state units.", "Third-order error estimate, state units.", "Initial state, state units.", "Final state, state units.", "Absolute tolerance, state units.", "Relative tolerance, dimensionless."
#define WRAP_onelength(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n); XLOPER12 *WINAPI xll_##name(double n) { return one_length(rm_ode_##name, n); }
#define TYPE_onelength "QB$"
#define ARGS_onelength "n"
#define COUNT_onelength 1
#define HELP_onelength "State dimension, dimensionless integer."
#define WRAP_bandlength(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double kl, double ku); XLOPER12 *WINAPI xll_##name(double n, double kl, double ku) { return band_length(n, kl, ku); }
#define TYPE_bandlength "QBBB$"
#define ARGS_bandlength "n,kl,ku"
#define COUNT_bandlength 3
#define HELP_bandlength "State dimension, dimensionless integer.", "Lower bandwidth, dimensionless integer.", "Upper bandwidth, dimensionless integer."
#define WRAP_factor(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, XLOPER12 *p); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, XLOPER12 *p) { return matrix_call(op_##name, a, n, 0, 0, p, NULL, 0); }
#define TYPE_factor "QQBQ$"
#define ARGS_factor "a,n,pivots"
#define COUNT_factor 3
#define HELP_factor "Row-major factors, matrix units.", "Matrix dimension, dimensionless integer.", "Zero-based pivots, dimensionless integer range; factor uses its length."
#define WRAP_linsolve(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, XLOPER12 *p, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, XLOPER12 *p, XLOPER12 *b) { return matrix_call(op_##name, a, n, 0, 0, p, b, 0); }
#define TYPE_linsolve "QQBQQ$"
#define ARGS_linsolve "a,n,pivots,b"
#define COUNT_linsolve 4
#define HELP_linsolve "Row-major factors, matrix units.", "Matrix dimension, dimensionless integer.", "Zero-based pivots, dimensionless integer range.", "Right-hand side, state units."
#define WRAP_bandfactor(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, double kl, double ku, XLOPER12 *p); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, double kl, double ku, XLOPER12 *p) { return matrix_call(op_##name, a, n, kl, ku, p, NULL, 0); }
#define TYPE_bandfactor "QQBBBQ$"
#define ARGS_bandfactor "ab,n,kl,ku,pivots"
#define COUNT_bandfactor 5
#define HELP_bandfactor "Band factors, matrix units.", "Matrix dimension, dimensionless integer.", "Lower bandwidth, dimensionless integer.", "Upper bandwidth, dimensionless integer.", "Zero-based pivots, dimensionless integer range."
#define WRAP_bandsolve(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, double kl, double ku, XLOPER12 *p, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, double kl, double ku, XLOPER12 *p, XLOPER12 *b) { return matrix_call(op_##name, a, n, kl, ku, p, b, 0); }
#define TYPE_bandsolve "QQBBBQQ$"
#define ARGS_bandsolve "ab,n,kl,ku,pivots,b"
#define COUNT_bandsolve 6
#define HELP_bandsolve "Band factors, matrix units.", "Matrix dimension, dimensionless integer.", "Lower bandwidth, dimensionless integer.", "Upper bandwidth, dimensionless integer.", "Zero-based pivots, dimensionless integer range.", "Right-hand side, state units."
#define WRAP_matrixnorm(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n) { return matrix_call(op_##name, a, n, 0, 0, NULL, NULL, 0); }
#define TYPE_matrixnorm "QQB$"
#define ARGS_matrixnorm "a,n"
#define COUNT_matrixnorm 2
#define HELP_matrixnorm "Row-major matrix, matrix units.", "Matrix dimension, dimensionless integer."
#define WRAP_rcond(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, XLOPER12 *p, double anorm, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double n, XLOPER12 *p, double anorm, XLOPER12 *b) { return matrix_call(op_##name, a, n, 0, 0, p, b, anorm); }
#define TYPE_rcond "QQBQBQ$"
#define ARGS_rcond "a,n,pivots,anorm,work"
#define COUNT_rcond 5
#define HELP_rcond "Row-major factors, matrix units.", "Matrix dimension, dimensionless integer.", "Zero-based pivots, dimensionless integer range.", "Original matrix norm, matrix units.", "Workspace, at least twice n entries."
#define WRAP_bdfinterp(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double s, double order, XLOPER12 *d, double n); XLOPER12 *WINAPI xll_##name(double s, double order, XLOPER12 *d, double n) { return bdf_interp_call(s, order, d, n); }
#define TYPE_bdfinterp "QBBQB$"
#define ARGS_bdfinterp "s,order,d,n"
#define COUNT_bdfinterp 4
#define HELP_bdfinterp "Step fraction, dimensionless; 0 is the end of the last step.", "BDF order, dimensionless integer 1 to 5.", "Difference table, state units, order+1 rows of n values.", "State dimension, dimensionless integer."
#define WRAP_radauinterp(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double theta, XLOPER12 *y0, XLOPER12 *z); XLOPER12 *WINAPI xll_##name(double theta, XLOPER12 *y0, XLOPER12 *z) { return radau5_interp_call(theta, y0, z); }
#define TYPE_radauinterp "QBQQ$"
#define ARGS_radauinterp "theta,y0,z"
#define COUNT_radauinterp 3
#define HELP_radauinterp "Step fraction, dimensionless.", "State at the start of the step, state units.", "Stage increments, state units, 3 rows of n values."
#define WRAP_denseeval(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double t0, double h, XLOPER12 *y0, XLOPER12 *rc, double t); XLOPER12 *WINAPI xll_##name(double t0, double h, XLOPER12 *y0, XLOPER12 *rc, double t) { return dense_eval_call(t0, h, y0, rc, t); }
#define TYPE_denseeval "QBBQQB$"
#define ARGS_denseeval "t0,h,y0,rc,t"
#define COUNT_denseeval 5
#define HELP_denseeval "Step start, time units.", "Step size, time units, nonzero.", "State at the start of the step, state units.", "Dense coefficients, state units, 7 rows of n values.", "Evaluation time, time units."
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

static int register_udf(const XLOPER12 *module, const char *fn, const char *type, const char *id, const char *names, const char *help, const char *const *helps, size_t count) {
    XLOPER12 fields[16] = {0};
    XLOPER12 response = {0}; XLOPER12 *args[16]; XCHAR strings[14][256];
    const char *texts[] = {fn, type, id, names, "ricemath ode", "", "", help};
    fields[0] = *module; fields[5].xltype = xltypeNum; fields[5].val.num = 1;
    size_t j = 0;
    for (size_t i = 1; i < 10; ++i) { if (i != 5) { if (j >= sizeof texts / sizeof texts[0] || !text(&fields[i], strings[j], texts[j])) { return 0; 
}++j; }
}
    if (count > 6) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (!text(&fields[10 + i], strings[8 + i], helps[i])) { return 0; } }
    for (size_t i = 0; i < 10 + count; ++i) { args[i] = &fields[i]; }

    int status = Excel12v(xlfRegister, &response, (int)(10 + count), args); XLOPER12 *free_args[] = {&response};
    int ok = status == xlretSuccess && response.xltype == xltypeNum; (void)Excel12v(xlFree, NULL, 1, free_args); return ok; }

static void register_into(int *ok, const XLOPER12 *module, const char *symbol, const char *type, const char *name, const char *arg_names, const char *help, const char *const *helps, size_t count) {
    if (!register_udf(module, symbol, type, name, arg_names, help, helps, count)) { *ok = 0; }
}

__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof callback == sizeof address, "function pointer size"); memcpy((void *)&callback, (const void *)&address, sizeof callback); if (callback == NULL) { return 0; }

    XLOPER12 module = {0}; if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }

    int ok = 1;
#define UDF(name, id, shape, help) register_into(&ok, &module, "xll_" #name, TYPE_##shape, "ODE." #id, ARGS_##shape, help, (const char *const[]){HELP_##shape}, COUNT_##shape);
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
