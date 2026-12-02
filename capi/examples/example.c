/* Build and run as described in docs/c-api.md. */
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_ode.h"

static void oscillator(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = y[1]; dy[1] = -y[0]; }
static void oscillator_f32(float t, const float *y, float *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = y[1]; dy[1] = -y[0]; }
static void decay(double t, const double *y, double *dy, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; dy[0] = -y[0]; }
static double half(double t, const double *y, size_t n, void *ctx)
{ (void)t; (void)n; (void)ctx; return y[0] - 0.5; }

int main(void)
{
    rm_ode_options options;
    rm_ode_options_f32 options_f32;
    rm_ode_stats stats;
    rm_ode_event event;
    rm_ode_error_detail detail;
    size_t stages = 0;
    size_t len = 0;
    double y[2] = {1, 0};
    double work[20];
    const double times[3] = {1, 2, 3};
    double samples[6];
    float y_f32[2] = {1, 0};
    float work_f32[18];
    int32_t code;
    if (rm_ode_default_options(&options, NULL) != 0 ||
        rm_ode_default_options_f32(&options_f32, NULL) != 0 ||
        rm_ode_method_stages(RM_ODE_METHOD_DOPRI5, &stages, NULL) != 0 ||
        rm_ode_work_len(stages, 2, &len, NULL) != 0 || len > 18) { return 1; }
    options.rtol = 1e-8; options.atol = 1e-10;
    if (rm_ode_solve(RM_ODE_METHOD_DOPRI5, oscillator, NULL, 0, 10,
        y, 2, &options, work, len, &stats, NULL) != 0) { return 1; }
    printf("solve: %.15g %.15g steps=%" PRIu32 " accepted=%" PRIu32
           " rejected=%" PRIu32 " evaluations=%" PRIu32 " jacobians=%" PRIu32 "\n",
           y[0], y[1], stats.steps, stats.accepted, stats.rejected, stats.evaluations, stats.jacobians);
    y[0] = 1; y[1] = 0;
    if (rm_ode_solve_dense(RM_ODE_METHOD_BS23, oscillator, NULL, 0,
        y, 2, times, 3, samples, 6, &options, work, len, &stats, NULL) != 0) { return 1; }
    printf("dense: %.15g %.15g %.15g %.15g %.15g %.15g\n",
           samples[0], samples[1], samples[2], samples[3], samples[4], samples[5]);
    y[0] = 1;
    if (rm_ode_solve_event(RM_ODE_METHOD_DOPRI5, decay, half, NULL, 0, 2,
        y, 1, &options, work, len + 1, &event, NULL) != 0) { return 1; }
    printf("event: found=%" PRId32 " t=%.15g\n", event.found, event.t);
    options_f32.rtol = 1e-5f; options_f32.atol = 1e-7f;
    if (rm_ode_solve_f32(RM_ODE_METHOD_DOPRI5, oscillator_f32, NULL, 0, 10,
        y_f32, 2, &options_f32, work_f32, len, &stats, NULL) != 0) { return 1; }
    printf("solve_f32: %.6g %.6g\n", (double)y_f32[0], (double)y_f32[1]);
    code = rm_ode_solve(RM_ODE_METHOD_RK4, oscillator, NULL, 0, 10,
                       y, 2, &options, work, len, &stats, &detail);
    printf("rk4: code=%" PRId32 " kind=%" PRId32 " name=%s argument=%" PRId32 " field=%s reason=%s\n",
           code, rm_ode_error_kind(code), rm_ode_error_kind_name(code), code / 256 - 1,
           detail.field, detail.reason);
    return 0;
}
