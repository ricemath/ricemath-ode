/* Windows host: registration and direct C results must agree with the XLL. */
#include "xll_abi.h"
#if defined(__clang__) && __clang_major__ < 19
/* Clang 18 needs the MinGW declaration header to identify size_t. */
#include <corecrt.h>
#endif
#include <libloaderapi.h>
#include <minwindef.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <stdint.h>
#include <stddef.h>
#include "ricemath_ode.h"
#include <stdio.h>
#include <string.h>
static int failures, registrations, released;
static const char *const names[] = {"ODE.ERROR_NORM", "ODE.HERMITE", "ODE.WORK_LEN", "ODE.RICHARDSON_WORK_LEN", "ODE.LU_FACTOR", "ODE.LU_SOLVE", "ODE.BAND_LEN", "ODE.BAND_LU_FACTOR", "ODE.BAND_LU_SOLVE", "ODE.LU_DET", "ODE.LU_SOLVE_TRANSPOSE", "ODE.BAND_LU_DET", "ODE.MATRIX_NORM1", "ODE.LU_RCOND1", "ODE.ROSENBROCK23_WORK_LEN", "ODE.ROSENBROCK23_FD_WORK_LEN", "ODE.BDF_INTERP", "ODE.RADAU5_INTERP", "ODE.DOP853_DENSE_EVAL", "ODE.BDF_BAND_WORK_LEN", "ODE.BDF_FD_WORK_LEN", "ODE.BDF_WORK_LEN", "ODE.DAE_BAND_WORK_LEN", "ODE.DAE_CONSISTENT_START_FD_WORK_LEN", "ODE.DAE_CONSISTENT_START_WORK_LEN", "ODE.DAE_FD_WORK_LEN", "ODE.DAE_WORK_LEN", "ODE.DOP853_ERROR_NORM", "ODE.DOP853_WORK_LEN", "ODE.RADAU5_WORK_LEN", "ODE.RADAU5_FD_WORK_LEN", "ODE.METHOD_STAGES", "ODE.RADAU5_TABLEAU", "ODE.VALIDATE_OPTIONS", "ODE.VERSION"};
static const char *const types[] = {"QQQQBB$", "QQBQ$", "QBB$", "QBB$", "QQBQ$", "QQBQQ$", "QBBB$", "QQBBBQ$", "QQBBBQQ$", "QQBQ$", "QQBQQ$", "QQBBBQ$", "QQB$", "QQBQBQ$", "QB$", "QB$", "QBBQB$", "QBQQ$", "QBBQQB$", "QBBB$", "QB$", "QB$", "QBBB$", "QB$", "QB$", "QB$", "QB$", "QQQQQBB$", "QB$", "QB$", "QB$", "QB$", "Q$", "QBBBBB$", "Q$"};
static const int counts[] = {15, 13, 12, 12, 13, 14, 13, 15, 16, 13, 14, 15, 12, 15, 11, 11, 14, 13, 15, 13, 11, 11, 13, 11, 11, 11, 11, 16, 11, 11, 11, 11, 10, 15, 10};
static unsigned seen[35];
static void check(int ok) { if (!ok) { ++failures; fprintf(stderr, "check failed at registration/call %d\n", registrations); } }
static int equal(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s); if (v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }

    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; }

}
    return 1; }

static int registration_check(int n, XLOPER12 **args, XLOPER12 *out) {
    check(n >= 10 && n <= 16); int matched = 0;
    if (n < 10 || n > 16) { return 1; }
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (!equal(args[3], names[i])) { continue; }
        ++seen[i]; matched = 1; check(n == counts[i]); check(equal(args[2], types[i])); check(equal(args[6], "ricemath ode"));
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        if (n > 10) { check(args[10]->xltype == xltypeStr && args[10]->val.str[0] > 0); }
    }
    check(matched); ++registrations; out->xltype = xltypeNum; out->val.num = registrations; return xlretSuccess;
}

__declspec(dllexport) int WINAPI MdCallBack12(int fn, int n, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int n, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++released; return xlretSuccess; }
    if (fn == xlCoerce && n == 2 && args[0] != NULL && args[0]->xltype == xltypeMulti) { *out = *args[0]; return xlretSuccess; }
    if (fn == xlfRegister) { return registration_check(n, args, out); }
    return 1; }

typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 * (WINAPI *Length)(double, double);
typedef XLOPER12 * (WINAPI *Norm)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 * (WINAPI *Hermite)(XLOPER12 *, double, XLOPER12 *);
static void number(const XLOPER12 *v, double expected) {
    check(v != NULL && v->xltype == xltypeNum); if (v == NULL || v->xltype != xltypeNum) { return; }
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &v->val.num, sizeof actual_bits); memcpy(&expected_bits, &expected, sizeof expected_bits); check(actual_bits == expected_bits); }

static void invalid(const XLOPER12 *v) { check(v != NULL && v->xltype == xltypeErr && v->val.err == xlerrNum); }
#define RESOLVE(type, name, symbol) type name; do { FARPROC address = GetProcAddress(dll, symbol); _Static_assert(sizeof (name) == sizeof address, "function pointer size"); memcpy((void *)&(name), (const void *)&address, sizeof (name)); } while (0)
static void test_lengths(HMODULE dll) {
    const char *const exports[] = {"xll_work_len", "xll_richardson_work_len"};
    for (size_t i = 0; i < 2; ++i) {
        RESOLVE(Length, call, exports[i]); size_t expected = 0;
        check(call != NULL); if (call == NULL) { continue; }

        int32_t status = i == 0 ? rm_ode_work_len(7, 2, &expected, NULL) : rm_ode_richardson_work_len(7, 2, &expected, NULL);
        check(status == 0); number(call(7, 2), (double)expected); invalid(call(-1, 2)); invalid(call(1.5, 2)); invalid(call(16777217, 2)); number(call(0, 0), 0);
    }
}
static void test_ranges(HMODULE dll) {
    XLOPER12 cells[12] = {0}; double values[12] = {0, 0, 1, 0, 2, 3, 4, 5, 1, 2, 3, 4};
    for (size_t i = 0; i < 12; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    XLOPER12 range = {.val.array = {cells, 6, 2}, .xltype = xltypeMulti};
    XLOPER12 vector = {.val.array = {cells + 4, 1, 2}, .xltype = xltypeMulti};
    RESOLVE(Norm, norm, "xll_error_norm"); RESOLVE(Hermite, hermite, "xll_hermite");
    check(norm != NULL && hermite != NULL);
    if (norm != NULL) { double expected = 0; check(rm_ode_error_norm(values + 4, values + 4, values + 4, 2, 0.1, 0.01, &expected, NULL) == 0); number(norm(&vector, &vector, &vector, 0.1, 0.01), expected); invalid(norm(&vector, &vector, &vector, -1, 0)); }
    if (hermite != NULL) {
        double expected[2]; rm_ode_accepted step = {0, 1, values + 4, values + 6, values + 8, values + 10, 2};
        check(rm_ode_hermite(&step, 0.25, expected, 2, NULL) == 0); XLOPER12 *v = hermite(&range, 0.25, &vector);
        check(v != NULL && v->xltype == xltypeMulti); if (v != NULL && v->xltype == xltypeMulti) { check(v->val.array.rows == 1 && v->val.array.columns == 2); for (size_t i = 0; i < 2; ++i) { number(&v->val.array.lparray[i], expected[i]); 
}}
        range.val.array.rows = 5; invalid(hermite(&range, 0.25, &vector)); range.val.array.rows = 6;
        vector.val.array.lparray->xltype = xltypeStr; invalid(hermite(&range, 0.25, &vector));
    }
}
#include <stdlib.h>
static const char *const functions[] = {
    "error_norm", "initial_step", "hermite", "step", "work_len", "solve", "solve_with", "solve_dense", "solve_integral", "solve_event", "solve_event_dir", "solve_fixed", "richardson_work_len", "solve_fixed_richardson", "lu_factor", "lu_solve", "band_len", "band_lu_factor", "band_lu_solve", "lu_det", "lu_solve_transpose", "band_lu_det", "matrix_norm1", "lu_rcond1", "rosenbrock23_work_len", "fd_jacobian", "rosenbrock23_step", "rosenbrock23", "rosenbrock23_fd_work_len", "rosenbrock23_fd"
};
static int registered(size_t id) { return id == 0 || id == 2 || id == 4 || id == 12 || (id >= 14 && id <= 24) || id == 28; }
static XLOPER12 make_range(XLOPER12 *cells, size_t n) {
    XLOPER12 v = {.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti}; return v;
}
typedef XLOPER12 *(WINAPI *One)(double);
typedef XLOPER12 *(WINAPI *Three)(double, double, double);
typedef XLOPER12 *(WINAPI *Factor)(XLOPER12 *, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Solve)(XLOPER12 *, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *BandFactor)(XLOPER12 *, double, double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *BandSolve)(XLOPER12 *, double, double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *MatrixNorm)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Rcond)(XLOPER12 *, double, XLOPER12 *, double, XLOPER12 *);
typedef union { FARPROC address; Length length; One one; Three three; Norm norm; Hermite hermite; Factor factor; Solve solve; BandFactor bandfactor; BandSolve bandsolve; MatrixNorm matrixnorm; Rcond rcond; } Calls;
static size_t matrix_offset(size_t id) { if (id == 17 || id == 18 || id == 21) { return 3; } return id == 23 ? 2U : 1U; }
static XLOPER12 snapshot(const XLOPER12 *v) { XLOPER12 empty = {0}; return v == NULL ? empty : *v; }
static XLOPER12 replay_hermite(Calls call, XLOPER12 *cells) {
    size_t dim = (size_t)cells[3].val.num;
    XLOPER12 *step = calloc(6 * dim + 1, sizeof *step); if (step == NULL) { return (XLOPER12){0}; }
    for (size_t i = 0; i < 6 * dim; ++i) { step[i].xltype = xltypeNum; step[i].val.num = i < 2 * dim ? cells[1 + i / dim].val.num : cells[4 + i - 2 * dim].val.num; }
    XLOPER12 a = make_range(step, 6 * dim); a.val.array.rows = 6; a.val.array.columns = (int32_t)dim;
    XLOPER12 b = make_range(step, dim); XLOPER12 v = snapshot(call.hermite(&a, cells[0].val.num, &b)); free(step); return v;
}
static XLOPER12 replay_norm(Calls call, XLOPER12 *cells) {
    size_t dim = (size_t)cells[2].val.num;
    XLOPER12 a = make_range(cells + 3, dim); XLOPER12 p = make_range(cells + 3 + dim, dim); XLOPER12 b = make_range(cells + 3 + 2 * dim, dim);
    return snapshot(call.norm(&a, &p, &b, cells[0].val.num, cells[1].val.num));
}
static XLOPER12 replay_matrix(Calls call, size_t id, XLOPER12 *cells, size_t count) {
    double n = cells[0].val.num; size_t dim = n >= 0 && n <= 16777216 ? (size_t)n : 0;
    size_t offset = matrix_offset(id); size_t len = dim * dim;
    if (offset == 3 && rm_ode_band_len(dim, (size_t)cells[1].val.num, (size_t)cells[2].val.num, &len, NULL) != 0) { return (XLOPER12){0}; }
    if (offset + len > count) { return (XLOPER12){0}; }
    XLOPER12 a = make_range(cells + offset, len); XLOPER12 p = make_range(cells + offset + len, id == 22 ? 0 : dim);
    XLOPER12 b = make_range(cells + offset + len + p.val.array.columns, dim);
    switch (id) {
    case 14: case 19: return snapshot(call.factor(&a, n, &p));
    case 15: case 20: return snapshot(call.solve(&a, n, &p, &b));
    case 17: case 21: return snapshot(call.bandfactor(&a, n, cells[1].val.num, cells[2].val.num, &p));
    case 18: return snapshot(call.bandsolve(&a, n, cells[1].val.num, cells[2].val.num, &p, &b));
    case 22: return snapshot(call.matrixnorm(&a, n));
    default: break;
    }
    XLOPER12 *work = calloc(2 * dim + 1, sizeof *work); if (work == NULL) { return (XLOPER12){0}; }
    for (size_t i = 0; i < 2 * dim; ++i) { work[i].xltype = xltypeNum; }
    b = make_range(work, 2 * dim); XLOPER12 v = snapshot(call.rcond(&a, n, &p, cells[1].val.num, &b)); free(work); return v;
}
/* Native vectors put dimensions first; Excel takes explicit ranges. */
static XLOPER12 invoke(HMODULE dll, size_t id, XLOPER12 *cells, size_t count) {
    char symbol[80]; (void)snprintf(symbol, sizeof symbol, "xll_%s", functions[id]);
    Calls call = {.address = GetProcAddress(dll, symbol)}; if (call.address == NULL) { return (XLOPER12){0}; }
    switch (id) {
    case 4: case 12: return snapshot(call.length(cells[0].val.num, cells[1].val.num));
    case 24: case 28: return snapshot(call.one(cells[0].val.num));
    case 16: return snapshot(call.three(cells[0].val.num, cells[1].val.num, cells[2].val.num));
    case 0: return replay_norm(call, cells);
    case 2: return replay_hermite(call, cells);
    default: return replay_matrix(call, id, cells, count);
    }
}
static int equal_bits(double a, double b) { uint64_t x = 0; uint64_t y = 0; memcpy(&x, &a, sizeof x); memcpy(&y, &b, sizeof y); return x == y; }
static int same(XLOPER12 v, const XLOPER12 *expected, size_t n, int32_t status) {

    if (status != 0) { int32_t kind = rm_ode_error_kind(status); return v.xltype == xltypeErr && v.val.err == (kind == RM_ODE_INVALID_INPUT || kind == RM_ODE_NON_FINITE_VALUE ? xlerrNum : xlerrValue); }
    if (v.xltype == xltypeMulti) {
        if (v.val.array.rows != 1 || v.val.array.columns < 0 || (size_t)v.val.array.columns != n) { return 0; }
        for (size_t i = 0; i < n; ++i) { if (v.val.array.lparray[i].xltype != xltypeNum || !equal_bits(v.val.array.lparray[i].val.num, expected[i].val.num)) { return 0; } }
        return 1;
    }
    return n == 1 && v.xltype == xltypeNum && equal_bits(v.val.num, expected[0].val.num);
}
static size_t decode(char *text, XLOPER12 *cells, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *end = text;
    while (*text != '\0' && n < capacity) {
        uint64_t bits = strtoull(text, &end, 16); if (end == text || (size_t)(end - text) != 16) { return capacity; }
        cells[n].xltype = xltypeNum; memcpy(&cells[n].val.num, &bits, sizeof bits); ++n;
        if (*end != ',') { return *end == '\0' ? n : capacity; }
        text = end + 1;
    }
    return capacity;
}
static XLOPER12 *replay_storage(size_t capacity) {
    if (capacity < 16 || capacity > SIZE_MAX / sizeof(XLOPER12)) { return NULL; }
    return calloc(capacity, sizeof(XLOPER12));
}
static int replay_row(HMODULE dll, char **f) {
    size_t id = (size_t)strtoul(f[2], NULL, 10); size_t input_len = strlen(f[4]); size_t expected_len = strlen(f[5]);
    /* Each field must fit the replay reader's one-MiB record buffer. */
    if (input_len > 1048576 || expected_len > 1048576) { return 0; }
    size_t capacity = input_len + expected_len + 16;
    XLOPER12 *cells = replay_storage(capacity); if (cells == NULL) { return 0; }
    for (size_t i = 0; i < capacity; ++i) { cells[i].xltype = xltypeNum; }
    size_t n = decode(f[4], cells, capacity / 2); size_t m = decode(f[5], cells + capacity / 2, capacity / 2);
    int ok = n < capacity / 2 && m < capacity / 2 && same(invoke(dll, id, cells, n), cells + capacity / 2, m, (int32_t)strtol(f[6], NULL, 10));
    free(cells); return ok;
}
static int fields(char *line, char **f) {
    char *cursor = line;
    for (size_t i = 0; i < 8; ++i) { f[i] = cursor; cursor = strchr(cursor, i == 7 ? '\n' : '\t'); if (cursor == NULL) { return 0; } *cursor = '\0'; ++cursor; } return 1;
}
static void difference(size_t diffs, size_t id, char **f) { if (diffs < 10) { fprintf(stderr, "XLL replay difference: %s %s status %s\n", functions[id], f[3], f[6]); } }
static int replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "rb"); if (file == NULL) { fprintf(stderr, "XLL replay: missing results file %s\n", path); return 1; }
    char *line = malloc(1048576); if (line == NULL) { (void)fclose(file); return 1; }
    size_t rows = 0; size_t replayed = 0; size_t skipped = 0; size_t diffs = 0; size_t end = SIZE_MAX;
    while (fgets(line, 1048576, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (size_t)strtoull(line + 4, NULL, 10); }
        if (strncmp(line, "R\t", 2) != 0) { continue; }
        ++rows; char *f[8]; if (!fields(line, f)) { ++diffs; continue; }
        size_t id = (size_t)strtoul(f[2], NULL, 10);
        if (id >= sizeof functions / sizeof functions[0]) { ++diffs; continue; }
        if (strcmp(f[1], "f64") != 0 || !registered(id)) { ++skipped; continue; }
        ++replayed;
        if (!replay_row(dll, f)) { difference(diffs, id, f); ++diffs; }
    }
    int bad = ferror(file) != 0 || end != rows || replayed == 0 || diffs != 0;
    free(line); (void)fclose(file);
    printf("XLL replay: %llu rows, %llu replayed, %llu unregistered/f32, %llu differences\n", (unsigned long long)rows, (unsigned long long)replayed, (unsigned long long)skipped, (unsigned long long)diffs); return bad;
}
static void test_new(HMODULE dll) {
    XLOPER12 cells[16] = {0}; for (size_t i = 0; i < 16; ++i) { cells[i].xltype = xltypeNum; }
    for (size_t id = 14; id <= 28; ++id) {
        if (!registered(id)) { continue; }
        cells[0].val.num = 1; cells[1].val.num = 0; cells[2].val.num = 0;
        size_t offset = matrix_offset(id);
        cells[offset].val.num = 2; cells[offset + 1].val.num = 0; cells[offset + 2].val.num = 4;
        double a = 2; double b = 4; double value = 0; double work[2] = {0}; size_t pivot = 0; size_t len = 0; int32_t status = 0;
        switch (id) {
        case 14: status = rm_ode_lu_factor(&a, 1, 1, &pivot, 1, NULL); break;
        case 15: status = rm_ode_lu_solve(&a, 1, 1, &pivot, 1, &b, 1, NULL); break;
        case 16: cells[1].val.num = 0; cells[2].val.num = 0; status = rm_ode_band_len(1, 0, 0, &len, NULL); value = (double)len; break;
        case 17: status = rm_ode_band_lu_factor(&a, 1, 1, 0, 0, &pivot, 1, NULL); break;
        case 18: status = rm_ode_band_lu_solve(&a, 1, 1, 0, 0, &pivot, 1, &b, 1, NULL); break;
        case 19: status = rm_ode_lu_det(&a, 1, 1, &pivot, 1, &value, NULL); break;
        case 20: status = rm_ode_lu_solve_transpose(&a, 1, 1, &pivot, 1, &b, 1, NULL); break;
        case 21: status = rm_ode_band_lu_det(&a, 1, 1, 0, 0, &pivot, 1, &value, NULL); break;
        case 22: status = rm_ode_matrix_norm1(&a, 1, 1, &value, NULL); break;
        case 23: cells[1].val.num = 2; status = rm_ode_lu_rcond1(&a, 1, 1, &pivot, 1, 2, work, 2, &value, NULL); break;
        case 24: status = rm_ode_rosenbrock23_work_len(1, &len, NULL); value = (double)len; break;
        case 28: status = rm_ode_rosenbrock23_fd_work_len(1, &len, NULL); value = (double)len; break;
        default: break;
        }
        XLOPER12 expected[2] = {{.val.num = value, .xltype = xltypeNum}, {.val.num = (double)pivot, .xltype = xltypeNum}}; size_t n = 1;
        if (id == 14 || id == 17) { expected[0].val.num = a; n = 2; }
        if (id == 15 || id == 18 || id == 20) { expected[0].val.num = b; }
        int ok = status == 0 && same(invoke(dll, id, cells, 16), expected, n, 0);
        if (!ok) { fprintf(stderr, "XLL missing or incorrect export: rm_ode_%s\n", functions[id]); } check(ok);
    }
}

typedef XLOPER12 * (WINAPI *BdfInterp)(double, double, XLOPER12 *, double);
typedef XLOPER12 * (WINAPI *RadauInterp)(double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 * (WINAPI *DenseEval)(double, double, XLOPER12 *, XLOPER12 *, double);
static void vector_equals(const XLOPER12 *v, const double *expected, size_t n) {
    check(v != NULL && v->xltype == xltypeMulti); if (v == NULL || v->xltype != xltypeMulti) { return; }
    check(v->val.array.rows == 1 && v->val.array.columns >= 0 && (size_t)v->val.array.columns == n);
    if (v->val.array.rows == 1 && v->val.array.columns >= 0 && (size_t)v->val.array.columns == n) { for (size_t i = 0; i < n; ++i) { number(&v->val.array.lparray[i], expected[i]); } }
}
/* The interpolation UDFs must give the bits of the C library and report invalid input as #NUM!. */
static void test_interp(HMODULE dll) {
    double values[21]; XLOPER12 cells[21] = {0};
    for (size_t i = 0; i < 21; ++i) { values[i] = 0.5 + 0.25 * (double)i; cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    XLOPER12 d = {.val.array = {cells, 3, 2}, .xltype = xltypeMulti};
    XLOPER12 y0 = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 z = {.val.array = {cells + 2, 3, 2}, .xltype = xltypeMulti};
    XLOPER12 rc = {.val.array = {cells, 7, 2}, .xltype = xltypeMulti};
    double expected[2] = {0};
    RESOLVE(BdfInterp, bdf, "xll_bdf_interp"); check(bdf != NULL);
    if (bdf != NULL) {
        check(rm_ode_bdf_interp(-0.5, 2, values, 6, expected, 2, NULL) == 0); vector_equals(bdf(-0.5, 2, &d, 2), expected, 2);
        invalid(bdf(-0.5, 0, &d, 2)); invalid(bdf(-0.5, 2, &d, 3)); invalid(bdf(-0.5, 2, &d, 0)); invalid(bdf(__builtin_nan(""), 2, &d, 2));
    }
    RESOLVE(RadauInterp, radau, "xll_radau5_interp"); check(radau != NULL);
    if (radau != NULL) {
        check(rm_ode_radau5_interp(0.5, values, 2, values + 2, 6, expected, 2, NULL) == 0); vector_equals(radau(0.5, &y0, &z), expected, 2);
        z.val.array.rows = 2; invalid(radau(0.5, &y0, &z)); z.val.array.rows = 3; invalid(radau(__builtin_nan(""), &y0, &z));
    }
    RESOLVE(DenseEval, dense, "xll_dop853_dense_eval"); check(dense != NULL);
    if (dense != NULL) {
        check(rm_ode_dop853_dense_eval(0, 0.5, values, 2, values, 14, 0.25, expected, 2, NULL) == 0); vector_equals(dense(0, 0.5, &y0, &rc, 0.25), expected, 2);
        rc.val.array.rows = 6; invalid(dense(0, 0.5, &y0, &rc, 0.25)); rc.val.array.rows = 7; invalid(dense(0, 0.0, &y0, &rc, 0.25));
    }
}
/* Names of C functions that the XLL does not export, each with the reason (the reason table is below). */
typedef struct { const char *name; const char *reason; } Exception;
static const Exception exceptions[] = {
    {"bdf", "callback"},
    {"bdf_band", "callback"},
    {"bdf_fd", "callback"},
    {"bdf_fixed", "callback"},
    {"bdf_observe", "callback"},
    {"dae", "callback"},
    {"dae_band", "callback"},
    {"dae_consistent_start", "callback"},
    {"dae_consistent_start_fd", "callback"},
    {"dae_differential", "callback"},
    {"dae_fd", "callback"},
    {"dae_observe", "callback"},
    {"dop853_dense_prepare", "callback"},
    {"dop853_solve", "callback"},
    {"dop853_solve_dense", "callback"},
    {"dop853_solve_event", "callback"},
    {"dop853_step", "callback"},
    {"fd_jacobian", "callback"},
    {"initial_step", "callback"},
    {"radau5", "callback"},
    {"radau5_fd", "callback"},
    {"radau5_mass", "callback"},
    {"radau5_mass_fd", "callback"},
    {"radau5_observe", "callback"},
    {"rosenbrock23", "callback"},
    {"rosenbrock23_fd", "callback"},
    {"rosenbrock23_step", "callback"},
    {"solve", "callback"},
    {"solve_dense", "callback"},
    {"solve_event", "callback"},
    {"solve_event_dir", "callback"},
    {"solve_fixed", "callback"},
    {"solve_fixed_richardson", "callback"},
    {"solve_integral", "callback"},
    {"solve_with", "callback"},
    {"step", "callback"},
    {"default_options", "infinity"},
    {"error_kind", "text"},
    {"error_kind_name", "text"},
};
static const char *const reasons[][2] = {
    {"infinity", "the default max_step is infinite, which is not an Excel numeric value"},
    {"callback", "takes a function pointer, and a worksheet cell cannot pass one"},
    {"workcb", "gives the work length of a solver that takes a function pointer, so it has no use in a worksheet"},
    {"struct", "takes or gives a C structure, and a worksheet cell cannot hold one"},
    {"text", "gives a C text or an error code that the XLL reports as a worksheet error"}
};
static int excused(const char *name) {
    for (size_t i = 0; i < sizeof exceptions / sizeof exceptions[0]; ++i) {
        if (strcmp(exceptions[i].name, name) != 0) { continue; }
        for (size_t j = 0; j < sizeof reasons / sizeof reasons[0]; ++j) { if (strcmp(reasons[j][0], exceptions[i].reason) == 0) { return 1; } }
    }
    return 0;
}
/* Coverage: each double-precision function of the C header is an export "xll_<name>", or is excused with a reason. */
/* One call-name candidate: the text after "rm_ode_" in a header line. Returns 1 when it is a name, 0 otherwise. */
static size_t header_name(const char *line, const char *at, char name[64]) {
    char window[64] = {0};
    (void)strncpy(window, at + 7, sizeof window - 1);
    size_t len = strspn(window, "abcdefghijklmnopqrstuvwxyz0123456789_");
    if (len == 0 || len > 60 || window[len] != '(' || (at > line && at[-1] == '*')) { return 0; }
    if (len >= 4 && strncmp(window + len - 4, "_f32", 4) == 0) { return 0; }
    memcpy(name, window, len); name[len] = '\0'; return len;
}
static int coverage_check(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "XLL coverage: cannot open %s\n", path); return 0; }
    char line[8192]; int ok = 1; size_t seen_names = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        for (const char *at = strstr(line, "rm_ode_"); at != NULL; at = strstr(at + 1, "rm_ode_")) {
            char name[64];
            if (header_name(line, at, name) == 0) { continue; }
            ++seen_names;
            char symbol[80]; (void)snprintf(symbol, sizeof symbol, "xll_%s", name);
            if (GetProcAddress(dll, symbol) == NULL && !excused(name)) { fprintf(stderr, "XLL coverage: missing function %s\n", name); ok = 0; }
        }
    }
    (void)fclose(file);
    if (seen_names < 50) { fprintf(stderr, "XLL coverage: the header gave only %llu names\n", (unsigned long long)seen_names); ok = 0; }
    return ok;
}
#include "docs.h"
#include "language_gaps.h"
#include "language_gaps_2.h"
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }

    XCHAR path[32768]; if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path); if (dll == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    RESOLVE(Lifecycle, open, "xlAutoOpen"); RESOLVE(Lifecycle, close, "xlAutoClose");
    check(open != NULL && close != NULL); if (open == NULL || close == NULL) { return 1; }

    check(open() == 1); check(registrations == 35); for (size_t i = 0; i < 35; ++i) { check(seen[i] == 1); }

    check(gap2_replay(dll)); gap2_methods(dll); gap2_options(dll); gap2_version(dll);
    check(gap_replay(dll)); test_lengths(dll); test_ranges(dll); test_new(dll); test_interp(dll); check(coverage_check(dll, "capi/include/ricemath_ode.h"));
    int docs_only = argc >= 3 && strcmp(argv[2], "--docs-only") == 0;
    check(docs_check(dll, docs_only && argc >= 4 ? argv[3] : "docs/excel-xll.md"));
    if (!docs_only) { check(argc >= 3 && replay(dll, argv[2]) == 0); }
    check(released > 0); check(close() == 1); check(FreeLibrary(dll) != 0);
    printf("XLL: %d registrations, %d failures\n", registrations, failures); return failures == 0 ? 0 : 1; }

