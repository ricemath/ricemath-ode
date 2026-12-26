/* .Call wrappers over the C library of capi/ (header ricemath_ode.h). */
#define R_NO_REMAP_RMATH
#include <stdint.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_ode.h"

/* The R functions of one call. A callback never jumps through the library: an R error is
 * caught here, the flag is set, and R/ raises the error after the library has returned. */
typedef struct { SEXP f, g, jac, observe; int failed; size_t jac_len; } ctx;

static SEXP eval_cb(ctx *c, SEXP fn, SEXP x, SEXP y) {
  if (c->failed) return R_NilValue;
  SEXP call = PROTECT(y == NULL ? lang2(fn, x) : lang3(fn, x, y));
  int error = 0;
  SEXP out = R_tryEvalSilent(call, R_GlobalEnv, &error);
  UNPROTECT(1);
  if (error) {
    c->failed = 1;
    return R_NilValue;
  }
  return out;
}

/* The callbacks of the implicit solvers: fn(t, y, yp) or, when c_value is not NULL, fn(t, y, yp, c). */
static SEXP eval_dae(ctx *c, SEXP fn, SEXP t, SEXP y, SEXP yp, SEXP c_value) {
  if (c->failed) return R_NilValue;
  SEXP call = PROTECT(c_value == NULL ? lang4(fn, t, y, yp) : lang5(fn, t, y, yp, c_value));
  int error = 0;
  SEXP out = R_tryEvalSilent(call, R_GlobalEnv, &error);
  UNPROTECT(1);
  if (error) {
    c->failed = 1;
    return R_NilValue;
  }
  return out;
}

static size_t size_of(double v) { return v >= 0 && v <= 9e15 ? (size_t)v : SIZE_MAX; }
static size_t count(SEXP x) { return size_of(asReal(x)); }

/* A failed call returns this list; R/ turns it into a condition. */
static SEXP failure(const rm_ode_error_detail *d) {
  const char *names[] = {"rm_failure", "code", "kind", "field", "reason", ""};
  SEXP out = PROTECT(mkNamed(VECSXP, names));
  SET_VECTOR_ELT(out, 0, ScalarLogical(1));
  SET_VECTOR_ELT(out, 1, ScalarInteger(d->code));
  SET_VECTOR_ELT(out, 2, mkString(rm_ode_error_kind_name(d->code)));
  SET_VECTOR_ELT(out, 3, mkString(d->field));
  SET_VECTOR_ELT(out, 4, mkString(d->reason));
  UNPROTECT(1);
  return out;
}

static SEXP solved(SEXP y, const rm_ode_stats *s, const char *name, SEXP extra) {
  PROTECT(y);
  const char *names[] = {"y", "stats", name == NULL ? "" : name, ""};
  SEXP out = PROTECT(mkNamed(VECSXP, names));
  const char *fields[] = {"steps", "accepted", "rejected", "evaluations", "jacobians", ""};
  SEXP stats = PROTECT(mkNamed(REALSXP, fields));
  REAL(stats)[0] = s->steps;
  REAL(stats)[1] = s->accepted;
  REAL(stats)[2] = s->rejected;
  REAL(stats)[3] = s->evaluations;
  REAL(stats)[4] = s->jacobians;
  SET_VECTOR_ELT(out, 0, y);
  SET_VECTOR_ELT(out, 1, stats);
  if (name != NULL) SET_VECTOR_ELT(out, 2, extra);
  UNPROTECT(3);
  return out;
}

#define T double
#define F(x) x
#define rm_ode_rosenbrock23_work_len_any rm_ode_rosenbrock23_work_len
#include "impl.h"
#undef T
#undef F
#define T float
#define F(x) x##_f32
#define rm_ode_rosenbrock23_work_len_any_f32 rm_ode_rosenbrock23_work_len_f32
#include "impl.h"
#undef T
#undef F

static SEXP rm_call(SEXP what, SEXP single, SEXP args) {
  const char *name = CHAR(STRING_ELT(what, 0));
  ctx c = {R_NilValue, R_NilValue, R_NilValue, R_NilValue, 0, 0};
  SEXP out = PROTECT(asLogical(single) == 1 ? call_f32(name, args, &c) : call(name, args, &c));
  const char *names[] = {"value", "callback_failed", ""};
  SEXP r = PROTECT(mkNamed(VECSXP, names));
  SET_VECTOR_ELT(r, 0, out);
  SET_VECTOR_ELT(r, 1, ScalarLogical(c.failed));
  UNPROTECT(2);
  return r;
}

/* The functions without a precision: stages, work lengths, error kinds, version. */
static SEXP rm_fixed(SEXP what, SEXP x, SEXP z) {
  const char *name = CHAR(STRING_ELT(what, 0));
  rm_ode_error_detail d;
  memset(&d, 0, sizeof d);
  size_t out = 0;
  int32_t code = 0;
  if (strcmp(name, "version") == 0) return mkString(rm_ode_version());
  if (strcmp(name, "error_kind") == 0) return ScalarInteger(rm_ode_error_kind(asInteger(x)));
  if (strcmp(name, "error_kind_name") == 0)
    return mkString(rm_ode_error_kind_name(asInteger(x)));
  if (strcmp(name, "method_stages") == 0) code = rm_ode_method_stages(asInteger(x), &out, &d);
  else if (strcmp(name, "work_len") == 0) code = rm_ode_work_len(count(x), count(z), &out, &d);
  else code = rm_ode_richardson_work_len(count(x), count(z), &out, &d);
  return code != 0 ? failure(&d) : ScalarReal((double)out);
}

static const R_CallMethodDef methods[] = {
    {"rm_call", (DL_FUNC)&rm_call, 3}, {"rm_fixed", (DL_FUNC)&rm_fixed, 3}, {NULL, NULL, 0}};

void R_init_ricemathode(DllInfo *dll) {
  R_registerRoutines(dll, NULL, methods, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
