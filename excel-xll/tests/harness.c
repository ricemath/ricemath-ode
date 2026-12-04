/* Windows host: registration and direct C results must agree with the XLL. */
#include "xll_abi.h"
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
static const char *const names[] = {"ODE.ERROR_NORM", "ODE.HERMITE", "ODE.WORK_LEN", "ODE.RICHARDSON_WORK_LEN"};
static const char *const types[] = {"QQQQBB$", "QQBQ$", "QBB$", "QBB$"};
static const int counts[] = {15, 13, 12, 12};
static unsigned seen[4];
static void check(int ok) { if (!ok) { ++failures; fprintf(stderr, "check failed at registration/call %d\n", registrations); } }
static int equal(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s); if (v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }

    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; }

}
    return 1; }

__declspec(dllexport) int WINAPI MdCallBack12(int fn, int n, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int n, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++released; return xlretSuccess; }
    if (fn == xlCoerce && n == 2 && args[0] != NULL && args[0]->xltype == xltypeMulti) { *out = *args[0]; return xlretSuccess; }
    if (fn == xlfRegister) {
        check(n >= 12 && n <= 15); int matched = 0;
        if (n >= 12 && n <= 15) { for (size_t i = 0; i < 4; ++i) { if (equal(args[3], names[i])) {
            ++seen[i]; matched = 1; check(n == counts[i]); check(equal(args[2], types[i])); check(equal(args[6], "ricemath ode"));
            check(args[10]->xltype == xltypeStr && args[10]->val.str[0] > 0);
        }
}
}
        check(matched); ++registrations; out->xltype = xltypeNum; out->val.num = registrations; return xlretSuccess;
    }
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
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }

    XCHAR path[32768]; if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path); if (dll == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    RESOLVE(Lifecycle, open, "xlAutoOpen"); RESOLVE(Lifecycle, close, "xlAutoClose");
    check(open != NULL && close != NULL); if (open == NULL || close == NULL) { return 1; }

    check(open() == 1); check(registrations == 4); for (size_t i = 0; i < 4; ++i) { check(seen[i] == 1); }

    test_lengths(dll); test_ranges(dll);
    check(released > 0); check(close() == 1); check(FreeLibrary(dll) != 0);
    printf("XLL: %d registrations, %d failures\n", registrations, failures); return failures == 0 ? 0 : 1; }

