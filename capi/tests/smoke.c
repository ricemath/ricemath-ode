/* Smoke test: the generated header and the Rust library agree, with real C callbacks. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_ode.h"

static int checks = 0;
static int fails = 0;
static void check(const char *tag, const char *text, int ok)
{
    checks++;
    if (ok == 0) { fails++; printf("FAIL %s: %s\n", tag, text); }
}
#define CHECK(tag, cond) check(tag, #cond, (cond))
#define NEAR(x, y, tol) (fabs((double)(x) - (double)(y)) <= (double)(tol))

/* One macro writes the callbacks and the checks of both types. */
#define SUITE(T, SFX, TAG, TOL, OS, OO, ES, EO, AS, AO) \
typedef T real##SFX; \
static void decay##SFX(real##SFX t, const real##SFX *y, real##SFX *dy, size_t n, void *ctx) \
{ (void)t; (void)n; dy[0] = -y[0]; if (ctx != NULL) { *(int *)ctx += 1; } } \
static void grow##SFX(real##SFX t, const real##SFX *y, real##SFX *dy, size_t n, void *ctx) \
{ (void)t; (void)n; (void)ctx; dy[0] = y[0]; } \
static real##SFX cross##SFX(real##SFX t, const real##SFX *y, size_t n, void *ctx) \
{ (void)t; (void)n; (void)ctx; return y[0] - (real##SFX)2; } \
static void stiff##SFX(real##SFX t, const real##SFX *y, real##SFX *dy, size_t n, void *ctx) \
{ (void)t; (void)n; (void)ctx; dy[0] = (real##SFX)-50 * y[0]; } \
static void jac##SFX(real##SFX t, const real##SFX *y, real##SFX *dfdy, real##SFX *dfdt, size_t n, void *ctx) \
{ (void)t; (void)y; (void)n; (void)ctx; dfdy[0] = (real##SFX)-50; dfdt[0] = (real##SFX)0; } \
static int32_t watch##SFX(const rm_ode_accepted##SFX *step, void *ctx) \
{ (void)step; *(int *)ctx += 1; return 0; } \
static void suite##SFX(void) \
{ \
    rm_ode_options##SFX o; \
    rm_ode_stats st; \
    rm_ode_event##SFX ev; \
    size_t piv[2] = {0, 0}; \
    real##SFX y[2] = {1, 0}; \
    real##SFX w[64]; \
    real##SFX a[4] = {0, 1, 2, 3}; \
    real##SFX b[2] = {1, 5}; \
    real##SFX h = 0; \
    real##SFX nrm = 0; \
    real##SFX out[4]; \
    int count = 0; \
    int m; \
    CHECK(TAG, sizeof(o) == (OS) && offsetof(rm_ode_options##SFX, max_steps) == (OO)); \
    CHECK(TAG, sizeof(ev) == (ES) && offsetof(rm_ode_event##SFX, found) == sizeof(real##SFX) && offsetof(rm_ode_event##SFX, stats) == (EO)); \
    if (sizeof(void *) == 8) { \
        CHECK(TAG, sizeof(rm_ode_accepted##SFX) == (AS) && offsetof(rm_ode_accepted##SFX, y0) == (AO)); \
        CHECK(TAG, offsetof(rm_ode_accepted##SFX, f1) == (AO) + 24 && offsetof(rm_ode_accepted##SFX, n) == (AO) + 32); \
    } \
    CHECK(TAG, rm_ode_default_options##SFX(&o, NULL) == 0 && NEAR(o.rtol, 1e-3, 1e-6) && o.max_steps == 100000u); \
    CHECK(TAG, rm_ode_validate_options##SFX(&o, NULL) == 0); \
    o.rtol = (real##SFX)1e-8; o.atol = (real##SFX)1e-10; \
    if (sizeof(real##SFX) == 4) { o.rtol = (real##SFX)1e-5; o.atol = (real##SFX)1e-7; } \
    for (m = 0; m < 4; m++) { \
        count = 0; y[0] = 1; \
        CHECK(TAG, rm_ode_solve##SFX(m, decay##SFX, &count, 0, 1, y, 1, &o, w, 64, &st, NULL) == 0); \
        CHECK(TAG, NEAR(y[0], exp(-1.0), TOL) && st.steps == st.accepted + st.rejected); \
        CHECK(TAG, st.evaluations == (uint32_t)count); \
    } \
    y[0] = 1; \
    CHECK(TAG, rm_ode_solve_integral##SFX(1, decay##SFX, NULL, 0, 1, y, 1, out, 1, &o, w, 64, &st, NULL) == 0); \
    CHECK(TAG, NEAR(out[0], 1 - exp(-1.0), TOL)); \
    y[0] = 1; \
    CHECK(TAG, rm_ode_solve_event_dir##SFX(1, grow##SFX, cross##SFX, NULL, 0, 5, y, 1, &o, 1, w, 64, &ev, NULL) == 0 && ev.found == 1); \
    y[0] = 1; \
    CHECK(TAG, rm_ode_solve_fixed_richardson##SFX(4, decay##SFX, NULL, 0, 1, 20, y, 1, out, 1, w, 64, &st, NULL) == 0); \
    { size_t len = 0; CHECK(TAG, rm_ode_richardson_work_len(4, 1, &len, NULL) == 0 && len == 8); } \
    y[0] = 1; count = 0; \
    CHECK(TAG, rm_ode_solve_with##SFX(1, decay##SFX, watch##SFX, &count, 0, 1, y, 1, &o, w, 64, &st, NULL) == 0 && count > 0); \
    y[0] = 1; \
    CHECK(TAG, rm_ode_solve_fixed##SFX(RM_ODE_METHOD_RK4, decay##SFX, NULL, 0, 1, 100, y, 1, w, 64, &st, NULL) == 0); \
    CHECK(TAG, NEAR(y[0], exp(-1.0), sizeof(real##SFX) == 4 ? 1e-3 : 1e-9)); \
    { real##SFX tout[2] = {(real##SFX)0.5, 1}; real##SFX yout[2] = {0, 0}; y[0] = 1; \
      CHECK(TAG, rm_ode_solve_dense##SFX(1, decay##SFX, NULL, 0, y, 1, tout, 2, yout, 2, &o, w, 64, &st, NULL) == 0); \
      CHECK(TAG, NEAR(yout[0], exp(-0.5), TOL)); } \
    y[0] = 1; \
    CHECK(TAG, rm_ode_solve_event##SFX(1, grow##SFX, cross##SFX, NULL, 0, 5, y, 1, &o, w, 64, &ev, NULL) == 0); \
    CHECK(TAG, ev.found == 1 && NEAR(ev.t, log(2.0), sizeof(real##SFX) == 4 ? 1e-3 : 1e-6)); \
    y[0] = 1; \
    CHECK(TAG, rm_ode_rosenbrock23##SFX(stiff##SFX, jac##SFX, NULL, 0, 1, y, 1, &o, w, 64, piv, 2, &st, NULL) == 0 && st.jacobians > 0); \
    y[0] = 1; \
    CHECK(TAG, rm_ode_rosenbrock23_step##SFX(stiff##SFX, jac##SFX, NULL, 0, (real##SFX)0.01, y, 1, out, 2, w, 64, piv, 2, NULL) == 0); \
    CHECK(TAG, rm_ode_lu_factor##SFX(a, 4, 2, piv, 2, NULL) == 0 && rm_ode_lu_solve##SFX(a, 4, 2, piv, 2, b, 2, NULL) == 0); \
    CHECK(TAG, NEAR(b[0], 1, TOL) && NEAR(b[1], 1, TOL)); \
    { size_t len; real##SFX v[1] = {2}; real##SFX b1[1] = {4}; real##SFX f0[1] = {-1}; \
      CHECK(TAG, rm_ode_band_len##SFX(1, 0, 0, &len, NULL) == 0); \
      CHECK(TAG, rm_ode_rosenbrock23_fd_work_len##SFX(1, &len, NULL) == 0); \
      CHECK(TAG, rm_ode_band_lu_factor##SFX(v, 1, 1, 0, 0, piv, 1, NULL) == 0); \
      CHECK(TAG, rm_ode_band_lu_solve##SFX(v, 1, 1, 0, 0, piv, 1, b1, 1, NULL) == 0); \
      CHECK(TAG, rm_ode_band_lu_det##SFX(v, 1, 1, 0, 0, piv, 1, &h, NULL) == 0); \
      CHECK(TAG, rm_ode_lu_det##SFX(v, 1, 1, piv, 1, &h, NULL) == 0); \
      CHECK(TAG, rm_ode_lu_solve_transpose##SFX(v, 1, 1, piv, 1, b1, 1, NULL) == 0); \
      CHECK(TAG, rm_ode_matrix_norm1##SFX(v, 1, 1, &h, NULL) == 0); \
      CHECK(TAG, rm_ode_lu_rcond1##SFX(v, 1, 1, piv, 1, 2, w, 64, &h, NULL) == 0); \
      y[0] = 1; \
      CHECK(TAG, rm_ode_fd_jacobian##SFX(decay##SFX, NULL, 0, y, 1, f0, 1, out, 1, out + 1, 1, w, 64, NULL) == 0); \
      CHECK(TAG, rm_ode_rosenbrock23_fd##SFX(decay##SFX, NULL, 0, 1, y, 1, &o, w, 64, piv, 1, &st, NULL) == 0); } \
    y[0] = 1; w[0] = -1; \
    CHECK(TAG, rm_ode_step##SFX(1, decay##SFX, NULL, 0, (real##SFX)0.1, y, 1, w, 16, out, out + 1, NULL) == 0); \
    CHECK(TAG, rm_ode_initial_step##SFX(decay##SFX, NULL, 0, 1, y, w, 1, 5, &o, w + 16, 8, &h, NULL) == 0 && h > 0); \
    { real##SFX e[1] = {(real##SFX)1e-7}; real##SFX y1[1] = {(real##SFX)0.9}; real##SFX f0[1] = {-1}; real##SFX f1[1] = {(real##SFX)-0.9}; \
      rm_ode_accepted##SFX s; \
      s.t0 = 0; s.t1 = 1; s.y0 = y; s.y1 = y1; s.f0 = f0; s.f1 = f1; s.n = 1; \
      CHECK(TAG, rm_ode_error_norm##SFX(e, y, y1, 1, (real##SFX)1e-6, (real##SFX)1e-3, &nrm, NULL) == 0); \
      CHECK(TAG, rm_ode_hermite##SFX(&s, (real##SFX)0.5, out, 1, NULL) == 0); } \
    CHECK(TAG, rm_ode_solve##SFX(4, decay##SFX, NULL, 0, 1, y, 1, &o, w, 64, &st, NULL) == 257); \
}

SUITE(double, , "f64", 1e-7, 40, 32, 32, 12, 56, 16)
SUITE(float, _f32, "f32", 1e-3, 20, 16, 28, 8, 48, 8)

static void error_details(void)
{
    rm_ode_error_detail detail;
    const unsigned char *bytes = (const unsigned char *)&detail;
    rm_ode_options options;
    double a[4] = {1, 2, 2, 4};
    size_t pivots[2];
    size_t i;
    CHECK("detail", sizeof(rm_ode_error_detail) == 208);
    CHECK("detail", offsetof(rm_ode_error_detail, code) == 0);
    CHECK("detail", offsetof(rm_ode_error_detail, set) == 4);
    CHECK("detail", offsetof(rm_ode_error_detail, expected) == 8);
    CHECK("detail", offsetof(rm_ode_error_detail, found) == 16);
    CHECK("detail", offsetof(rm_ode_error_detail, index) == 24);
    CHECK("detail", offsetof(rm_ode_error_detail, expected_value) == 32);
    CHECK("detail", offsetof(rm_ode_error_detail, found_value) == 40);
    CHECK("detail", offsetof(rm_ode_error_detail, field) == 48);
    CHECK("detail", offsetof(rm_ode_error_detail, reason) == 80);
    CHECK("detail", rm_ode_default_options(&options, NULL) == 0);
    options.rtol = -1;
    CHECK("detail", rm_ode_validate_options(&options, &detail) == 257);
    CHECK("detail", detail.code == 257 && detail.set == 0);
    CHECK("detail", strcmp(detail.field, "rtol") == 0);
    CHECK("detail", strcmp(detail.reason, "must be finite and at least 0") == 0);
    CHECK("detail", rm_ode_lu_factor(a, 4, 2, pivots, 2, &detail) == 5);
    CHECK("detail", detail.code == 5 && detail.index == 1 && detail.set == RM_ODE_DETAIL_INDEX);
    CHECK("detail", rm_ode_default_options(&options, &detail) == 0);
    for (i = 0; i < sizeof(detail); i++) { CHECK("detail zero", bytes[i] == 0); }
}

/* f32 exports run by DOP_SUITE(_f32): rm_ode_dop853_step_f32, rm_ode_dop853_error_norm_f32, rm_ode_dop853_dense_prepare_f32,
   rm_ode_dop853_dense_eval_f32, rm_ode_dop853_solve_f32, rm_ode_dop853_solve_dense_f32, rm_ode_dop853_solve_event_f32 */
/* Exports run by DOP_SUITE: rm_ode_dop853_step, rm_ode_dop853_error_norm, rm_ode_dop853_dense_prepare,
   rm_ode_dop853_dense_eval, rm_ode_dop853_solve, rm_ode_dop853_solve_dense, rm_ode_dop853_solve_event
   and the same names with the suffix _f32. */
#define DOP_SUITE(SFX, REAL, TAG) \
static REAL dop_event##SFX(REAL t, const REAL *y, size_t n, void *ctx) { (void)ctx; (void)n; (void)t; return y[0] - (REAL)0.5; } \
static void dop_suite##SFX(void) \
{ \
    size_t len = 0; \
    REAL y[1] = {1}; \
    REAL ynew[1]; \
    REAL k[16] = {0}; \
    REAL e5[1]; \
    REAL e3[1]; \
    REAL rc[7]; \
    REAL out[2]; \
    REAL norm = 0; \
    const REAL tout[2] = {(REAL)0.5, (REAL)1}; \
    REAL yout[2]; \
    REAL w[64]; \
    rm_ode_options##SFX o; \
    rm_ode_event##SFX ev; \
    rm_ode_stats st; \
    CHECK(TAG, rm_ode_default_options##SFX(&o, NULL) == 0); \
    CHECK(TAG, rm_ode_dop853_work_len(1, &len, NULL) == 0 && len > 0); \
    k[0] = -y[0]; \
    CHECK(TAG, rm_ode_dop853_step##SFX(decay##SFX, NULL, 0, (REAL)0.1, y, 1, k, 16, ynew, e5, e3, NULL) == 0); \
    CHECK(TAG, rm_ode_dop853_error_norm##SFX(e5, e3, y, ynew, 1, (REAL)1e-6, (REAL)1e-6, &norm, NULL) == 0 && norm >= 0); \
    CHECK(TAG, rm_ode_dop853_dense_prepare##SFX(decay##SFX, NULL, 0, (REAL)0.1, y, 1, ynew, k, 16, rc, 7, NULL) == 0); \
    CHECK(TAG, rm_ode_dop853_dense_eval##SFX(0, (REAL)0.1, y, 1, rc, 7, (REAL)0.05, out, 1, NULL) == 0 && out[0] < 1 && out[0] > (REAL)0.9); \
    CHECK(TAG, rm_ode_dop853_solve##SFX(decay##SFX, NULL, 0, 1, y, 1, &o, w, 64, &st, NULL) == 0 && y[0] > (REAL)0.36 && y[0] < (REAL)0.37); \
    y[0] = 1; \
    CHECK(TAG, rm_ode_dop853_solve_dense##SFX(decay##SFX, NULL, 0, y, 1, tout, 2, yout, 2, &o, w, 64, &st, NULL) == 0); \
    y[0] = 1; \
    CHECK(TAG, rm_ode_dop853_solve_event##SFX(decay##SFX, dop_event##SFX, NULL, 0, 2, y, 1, &o, w, 64, &ev, NULL) == 0 && ev.found); \
    y[0] = 1; \
    CHECK(TAG, rm_ode_dop853_solve##SFX(decay##SFX, NULL, 0, 1, y, 1, &o, w, 1, &st, NULL) != 0); \
}
DOP_SUITE(, double, "dop853")
DOP_SUITE(_f32, float, "dop853 f32")

int main(void)
{
    size_t len = 0;
    size_t stages = 0;
    rm_ode_stats st;
    rm_ode_options o;
    double y[1] = {1};
    double w[64];
    int code;
    int i;
    error_details();
    suite();
    suite_f32();
    dop_suite();
    dop_suite_f32();
    CHECK("misc", rm_ode_rosenbrock23_work_len_f32(2, &len, NULL) == 0 && len == 22);
    CHECK("misc", rm_ode_method_stages(1, &stages, NULL) == 0 && stages == 7);
    CHECK("misc", rm_ode_work_len(4, 3, &len, NULL) == 0 && rm_ode_rosenbrock23_work_len(2, &len, NULL) == 0 && len == 22);
    (void)rm_ode_default_options(&o, NULL);
    st.steps = 77;
    CHECK("err", rm_ode_solve(4, decay, NULL, 0, 1, y, 1, &o, w, 64, &st, NULL) == 257);
    CHECK("err", st.steps == 77);
    code = rm_ode_solve(1, decay, NULL, 0, 1, y, 1, &o, w, 64, NULL, NULL);
    CHECK("err", code == 2822);
    CHECK("err", rm_ode_error_kind(2049) == RM_ODE_INVALID_INPUT);
    for (i = 0; i <= 8; i++) { CHECK("kind", strlen(rm_ode_error_kind_name(i)) > 1); }
    CHECK("kind", strcmp(rm_ode_error_kind_name(99), "unknown") == 0 && strlen(rm_ode_version()) > 0);
    printf("checks: %d\n", checks);
    return fails == 0 ? 0 : 1;
}
