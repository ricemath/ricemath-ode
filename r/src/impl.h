/* Included twice by wrap.c: T is double or float, F(x) adds the suffix of the C library. */

static T *F(vec)(SEXP x, size_t len) {
  size_t have = (size_t)XLENGTH(x);
  T *out = (T *)R_alloc(len + 1, sizeof(T));
  for (size_t i = 0; i < len; i++) out[i] = i < have ? (T)REAL(x)[i] : (T)0;
  return out;
}

static SEXP F(num)(const T *v, size_t n) {
  SEXP out = allocVector(REALSXP, (R_xlen_t)n);
  for (size_t i = 0; i < n; i++) REAL(out)[i] = (double)v[i];
  return out;
}

static void F(rhs)(T t, const T *y, T *dy, size_t n, void *p) {
  ctx *c = (ctx *)p;
  SEXP ts = PROTECT(ScalarReal((double)t));
  SEXP ys = PROTECT(F(num)(y, n));
  SEXP v = PROTECT(eval_cb(c, c->f, ts, ys));
  int ok = !c->failed && isReal(v) && (size_t)XLENGTH(v) == n;
  if (!ok) c->failed = 1;
  for (size_t i = 0; i < n; i++) dy[i] = ok ? (T)REAL(v)[i] : (T)R_NaN;
  UNPROTECT(3);
}

static T F(event)(T t, const T *y, size_t n, void *p) {
  ctx *c = (ctx *)p;
  SEXP ts = PROTECT(ScalarReal((double)t));
  SEXP ys = PROTECT(F(num)(y, n));
  SEXP v = PROTECT(eval_cb(c, c->g, ts, ys));
  int ok = !c->failed && isReal(v) && XLENGTH(v) == 1;
  if (!ok) c->failed = 1;
  T out = ok ? (T)REAL(v)[0] : (T)R_NaN;
  UNPROTECT(3);
  return out;
}

/* The R function returns list(dfdy, dfdt). A matrix is column-major; a vector is row-major. */
static void F(jacobian)(T t, const T *y, T *dfdy, T *dfdt, size_t n, void *p) {
  ctx *c = (ctx *)p;
  SEXP ts = PROTECT(ScalarReal((double)t));
  SEXP ys = PROTECT(F(num)(y, n));
  SEXP v = PROTECT(eval_cb(c, c->jac, ts, ys));
  int ok = !c->failed && isNewList(v) && XLENGTH(v) == 2 && isReal(VECTOR_ELT(v, 0)) &&
           isReal(VECTOR_ELT(v, 1)) && (size_t)XLENGTH(VECTOR_ELT(v, 0)) == n * n &&
           (size_t)XLENGTH(VECTOR_ELT(v, 1)) == n;
  if (!ok) c->failed = 1;
  int matrix = ok && isMatrix(VECTOR_ELT(v, 0));
  for (size_t i = 0; i < n; i++) {
    for (size_t j = 0; j < n; j++) {
      size_t from = matrix ? i + j * n : i * n + j;
      dfdy[i * n + j] = ok ? (T)REAL(VECTOR_ELT(v, 0))[from] : (T)R_NaN;
    }
    dfdt[i] = ok ? (T)REAL(VECTOR_ELT(v, 1))[i] : (T)R_NaN;
  }
  UNPROTECT(3);
}

static int32_t F(observer)(const F(rm_ode_accepted) *s, void *p) {
  ctx *c = (ctx *)p;
  const char *names[] = {"t0", "t1", "y0", "y1", "f0", "f1", ""};
  SEXP step = PROTECT(mkNamed(VECSXP, names));
  SET_VECTOR_ELT(step, 0, ScalarReal((double)s->t0));
  SET_VECTOR_ELT(step, 1, ScalarReal((double)s->t1));
  SET_VECTOR_ELT(step, 2, F(num)(s->y0, s->n));
  SET_VECTOR_ELT(step, 3, F(num)(s->y1, s->n));
  SET_VECTOR_ELT(step, 4, F(num)(s->f0, s->n));
  SET_VECTOR_ELT(step, 5, F(num)(s->f1, s->n));
  SEXP v = PROTECT(eval_cb(c, c->observe, step, NULL));
  int stop = c->failed || asLogical(v) == 1;
  UNPROTECT(2);
  return stop;
}

/* The R function of the stiff solvers returns the n by n Jacobian: a matrix is column-major, a
 * vector is row-major. */
static void F(jac1)(T t, const T *y, T *dfdy, size_t n, void *p) {
  ctx *c = (ctx *)p;
  SEXP ts = PROTECT(ScalarReal((double)t));
  SEXP ys = PROTECT(F(num)(y, n));
  SEXP v = PROTECT(eval_cb(c, c->jac, ts, ys));
  int ok = !c->failed && isReal(v) && (size_t)XLENGTH(v) == n * n;
  if (!ok) c->failed = 1;
  int matrix = ok && isMatrix(v);
  for (size_t i = 0; i < n; i++)
    for (size_t j = 0; j < n; j++)
      dfdy[i * n + j] = ok ? (T)REAL(v)[matrix ? i + j * n : i * n + j] : (T)R_NaN;
  UNPROTECT(3);
}

/* The residual of the implicit solvers: the R function returns n values of F(t, y, yp). */
static void F(residual)(T t, const T *y, const T *yp, T *out, size_t n, void *p) {
  ctx *c = (ctx *)p;
  SEXP ts = PROTECT(ScalarReal((double)t));
  SEXP ys = PROTECT(F(num)(y, n));
  SEXP yps = PROTECT(F(num)(yp, n));
  SEXP v = PROTECT(eval_dae(c, c->f, ts, ys, yps, NULL));
  int ok = !c->failed && isReal(v) && (size_t)XLENGTH(v) == n;
  if (!ok) c->failed = 1;
  for (size_t i = 0; i < n; i++) out[i] = ok ? (T)REAL(v)[i] : (T)R_NaN;
  UNPROTECT(4);
}

/* The R function returns dF/dy + c dF/dyp: n * n values, or the band layout when jac_len is set. */
static void F(dae_jacobian)(T t, const T *y, const T *yp, T cc, T *out, size_t n, void *p) {
  ctx *c = (ctx *)p;
  size_t count_out = c->jac_len != 0 ? c->jac_len : n * n;
  SEXP ts = PROTECT(ScalarReal((double)t));
  SEXP ys = PROTECT(F(num)(y, n));
  SEXP yps = PROTECT(F(num)(yp, n));
  SEXP cs = PROTECT(ScalarReal((double)cc));
  SEXP v = PROTECT(eval_dae(c, c->jac, ts, ys, yps, cs));
  int ok = !c->failed && isReal(v) && (size_t)XLENGTH(v) == count_out;
  if (!ok) c->failed = 1;
  for (size_t i = 0; i < count_out; i++) out[i] = ok ? (T)REAL(v)[i] : (T)R_NaN;
  UNPROTECT(5);
}

static SEXP F(stiff)(const char *what, SEXP a, ctx *c, rm_ode_error_detail *d);
static SEXP F(dae_call)(const char *what, SEXP a, ctx *c, rm_ode_error_detail *d);

static F(rm_ode_options) F(options)(SEXP x) {
  F(rm_ode_options) o;
  o.rtol = (T)REAL(x)[0];
  o.atol = (T)REAL(x)[1];
  o.first_step = (T)REAL(x)[2];
  o.max_step = (T)REAL(x)[3];
  o.max_steps = (uint32_t)REAL(x)[4];
  return o;
}

/* a is the list of arguments that R/ builds; the order is fixed by each caller. */
static SEXP F(call)(const char *what, SEXP a, ctx *c) {
  rm_ode_error_detail d;
  memset(&d, 0, sizeof d);
#define A(i) VECTOR_ELT(a, i)
#define IS(s) (strcmp(what, s) == 0)
#define LEN(i) ((size_t)XLENGTH(A(i)))
#define TRY(e) do { if ((e) != 0) return failure(&d); } while (0)
  if (IS("default_options")) {
    F(rm_ode_options) o;
    TRY(F(rm_ode_default_options)(&o, &d));
    const T v[] = {o.rtol, o.atol, o.first_step, o.max_step};
    SEXP out = PROTECT(F(num)(v, 4));
    out = PROTECT(lengthgets(out, 5));
    REAL(out)[4] = (double)o.max_steps;
    UNPROTECT(2);
    return out;
  }
  if (IS("validate_options")) {
    F(rm_ode_options) o = F(options)(A(0));
    TRY(F(rm_ode_validate_options)(&o, &d));
    return R_NilValue;
  }
  if (IS("error_norm")) { /* err, y0, y1, atol, rtol */
    size_t n = LEN(0);
    T out;
    TRY(F(rm_ode_error_norm)(F(vec)(A(0), n), F(vec)(A(1), n), F(vec)(A(2), n), n,
                             (T)asReal(A(3)), (T)asReal(A(4)), &out, &d));
    return ScalarReal((double)out);
  }
  if (IS("hermite")) { /* t0, t1, y0, y1, f0, f1, t */
    size_t n = LEN(2);
    F(rm_ode_accepted) s = {(T)asReal(A(0)), (T)asReal(A(1)), F(vec)(A(2), n), F(vec)(A(3), n),
                            F(vec)(A(4), n), F(vec)(A(5), n), n};
    T *out = F(vec)(A(2), n);
    TRY(F(rm_ode_hermite)(&s, (T)asReal(A(6)), out, n, &d));
    return F(num)(out, n);
  }
  if (IS("lu_factor") || IS("band_lu_factor")) { /* a, n, kl, ku */
    size_t len = LEN(0), n = count(A(1));
    size_t np = n < len ? n : len;
    T *m = F(vec)(A(0), len);
    size_t *piv = (size_t *)R_alloc(np + 1, sizeof(size_t));
    if (IS("lu_factor")) TRY(F(rm_ode_lu_factor)(m, len, n, piv, np, &d));
    else TRY(F(rm_ode_band_lu_factor)(m, len, n, count(A(2)), count(A(3)), piv, np, &d));
    const char *names[] = {"a", "pivots", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, F(num)(m, len));
    SEXP p = allocVector(REALSXP, (R_xlen_t)np);
    SET_VECTOR_ELT(out, 1, p);
    for (size_t i = 0; i < np; i++) REAL(p)[i] = (double)piv[i] + 1;
    UNPROTECT(1);
    return out;
  }
  if (IS("lu_solve") || IS("lu_solve_transpose") || IS("band_lu_solve") || IS("lu_det") ||
      IS("band_lu_det") || IS("lu_rcond1")) { /* a, n, kl, ku, pivots, b or anorm */
    size_t len = LEN(0), n = count(A(1)), kl = count(A(2)), ku = count(A(3)), np = LEN(4);
    T *m = F(vec)(A(0), len);
    size_t *piv = (size_t *)R_alloc(np + 1, sizeof(size_t));
    for (size_t i = 0; i < np; i++) piv[i] = size_of(REAL(A(4))[i] - 1);
    T out = 0;
    if (IS("lu_det")) TRY(F(rm_ode_lu_det)(m, len, n, piv, np, &out, &d));
    else if (IS("band_lu_det")) TRY(F(rm_ode_band_lu_det)(m, len, n, kl, ku, piv, np, &out, &d));
    else if (IS("lu_rcond1")) {
      size_t nw = n <= len ? 2 * n : 0;
      T *work = (T *)R_alloc(nw + 1, sizeof(T));
      TRY(F(rm_ode_lu_rcond1)(m, len, n, piv, np, (T)asReal(A(5)), work, nw, &out, &d));
    } else {
      size_t nb = LEN(5);
      T *b = F(vec)(A(5), nb);
      if (IS("lu_solve")) TRY(F(rm_ode_lu_solve)(m, len, n, piv, np, b, nb, &d));
      else if (IS("lu_solve_transpose"))
        TRY(F(rm_ode_lu_solve_transpose)(m, len, n, piv, np, b, nb, &d));
      else TRY(F(rm_ode_band_lu_solve)(m, len, n, kl, ku, piv, np, b, nb, &d));
      return F(num)(b, nb);
    }
    return ScalarReal((double)out);
  }
  if (IS("matrix_norm1")) { /* a, n */
    T out;
    TRY(F(rm_ode_matrix_norm1)(F(vec)(A(0), LEN(0)), LEN(0), count(A(1)), &out, &d));
    return ScalarReal((double)out);
  }
  if (IS("band_len")) {
    size_t out;
    TRY(F(rm_ode_band_len)(count(A(0)), count(A(1)), count(A(2)), &out, &d));
    return ScalarReal((double)out);
  }
  if (IS("rosenbrock23_work_len") || IS("rosenbrock23_fd_work_len")) {
    size_t out;
    if (IS("rosenbrock23_work_len")) TRY(F(rm_ode_rosenbrock23_work_len_any)(count(A(0)), &out, &d));
    else TRY(F(rm_ode_rosenbrock23_fd_work_len)(count(A(0)), &out, &d));
    return ScalarReal((double)out);
  }
  if (IS("step")) { /* method, f, t, h, y, k */
    size_t n = LEN(4), nk = LEN(5);
    T *k = F(vec)(A(5), nk), *y_new = F(vec)(A(4), n), *err = F(vec)(A(4), n);
    c->f = A(1);
    TRY(F(rm_ode_step)(asInteger(A(0)), F(rhs), c, (T)asReal(A(2)), (T)asReal(A(3)),
                       F(vec)(A(4), n), n, k, nk, y_new, err, &d));
    const char *names[] = {"y", "err", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, F(num)(y_new, n));
    SET_VECTOR_ELT(out, 1, F(num)(err, n));
    UNPROTECT(1);
    return out;
  }
  if (IS("initial_step")) { /* f, t0, t1, y, f0, q, options */
    size_t n = LEN(3);
    F(rm_ode_options) o = F(options)(A(6));
    T *work = (T *)R_alloc(2 * n + 1, sizeof(T));
    T out;
    c->f = A(0);
    TRY(F(rm_ode_initial_step)(F(rhs), c, (T)asReal(A(1)), (T)asReal(A(2)), F(vec)(A(3), n),
                               F(vec)(A(4), n), n, (uint32_t)asReal(A(5)), &o, work, 2 * n, &out,
                               &d));
    return ScalarReal((double)out);
  }
  if (IS("fd_jacobian")) { /* f, t, y, f0 */
    size_t n = LEN(2), nf = LEN(3);
    T *jy = (T *)R_alloc(n * n + 1, sizeof(T)), *jt = (T *)R_alloc(n + 1, sizeof(T));
    T *work = (T *)R_alloc(2 * n + 1, sizeof(T));
    c->f = A(0);
    TRY(F(rm_ode_fd_jacobian)(F(rhs), c, (T)asReal(A(1)), F(vec)(A(2), n), n, F(vec)(A(3), nf), nf,
                              jy, n * n, jt, n, work, 2 * n, &d));
    const char *names[] = {"dfdy", "dfdt", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SEXP m = allocMatrix(REALSXP, (int)n, (int)n);
    SET_VECTOR_ELT(out, 0, m);
    for (size_t i = 0; i < n; i++)
      for (size_t j = 0; j < n; j++) REAL(m)[i + j * n] = (double)jy[i * n + j];
    SET_VECTOR_ELT(out, 1, F(num)(jt, n));
    UNPROTECT(1);
    return out;
  }
  if (IS("rosenbrock23_step")) { /* f, jac, t, h, y */
    size_t n = LEN(4), nw = n * n + 12 * n;
    T *out = (T *)R_alloc(2 * n + 1, sizeof(T)), *work = (T *)R_alloc(nw + 1, sizeof(T));
    size_t *piv = (size_t *)R_alloc(n + 1, sizeof(size_t));
    c->f = A(0);
    c->jac = A(1);
    TRY(F(rm_ode_rosenbrock23_step)(F(rhs), F(jacobian), c, (T)asReal(A(2)), (T)asReal(A(3)),
                                    F(vec)(A(4), n), n, out, 2 * n, work, nw, piv, n, &d));
    const char *names[] = {"y", "err", ""};
    SEXP r = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(r, 0, F(num)(out, n));
    SET_VECTOR_ELT(r, 1, F(num)(out + n, n));
    UNPROTECT(1);
    return r;
  }
  if (strncmp(what, "dop853_", 7) == 0) {
    size_t n = 0;
    if (!IS("dop853_error_norm") && !IS("dop853_dense_eval")) c->f = A(1);
    if (IS("dop853_step")) { /* 0, f, t, h, y: k starts with f(t, y) */
      n = LEN(4);
      T *k = (T *)R_alloc(13 * n + 1, sizeof(T)), *yn = (T *)R_alloc(n + 1, sizeof(T));
      T *e5 = (T *)R_alloc(n + 1, sizeof(T)), *e3 = (T *)R_alloc(n + 1, sizeof(T));
      memset(k, 0, (13 * n + 1) * sizeof(T));
      F(rhs)((T)asReal(A(2)), F(vec)(A(4), n), k, n, c);
      TRY(F(rm_ode_dop853_step)(F(rhs), c, (T)asReal(A(2)), (T)asReal(A(3)), F(vec)(A(4), n), n, k,
                                13 * n, yn, e5, e3, &d));
      const char *names[] = {"y", "err5", "err3", "k", ""};
      SEXP r = PROTECT(mkNamed(VECSXP, names));
      SET_VECTOR_ELT(r, 0, F(num)(yn, n));
      SET_VECTOR_ELT(r, 1, F(num)(e5, n));
      SET_VECTOR_ELT(r, 2, F(num)(e3, n));
      SET_VECTOR_ELT(r, 3, F(num)(k, 13 * n));
      UNPROTECT(1);
      return r;
    }
    if (IS("dop853_error_norm")) { /* err5, err3, y0, y1, atol, rtol */
      n = LEN(2);
      T out;
      TRY(F(rm_ode_dop853_error_norm)(F(vec)(A(2), n), F(vec)(A(3), n), F(vec)(A(4), n),
                                      F(vec)(A(5), n), n, (T)asReal(A(0)), (T)asReal(A(1)), &out,
                                      &d));
      return ScalarReal((double)out);
    }
    if (IS("dop853_dense_prepare")) { /* 0, f, t, h, y, y_new, k (from dop853_step) */
      n = LEN(4);
      size_t nk = LEN(6) / (n ? n : 1) >= 13 ? 13 * n : LEN(6);
      T *k = (T *)R_alloc(16 * n + 1, sizeof(T)), *rc = (T *)R_alloc(7 * n + 1, sizeof(T));
      memset(k, 0, (16 * n + 1) * sizeof(T));
      for (size_t i = 0; i < nk && i < 16 * n; i++) k[i] = (T)REAL(A(6))[i];
      TRY(F(rm_ode_dop853_dense_prepare)(F(rhs), c, (T)asReal(A(2)), (T)asReal(A(3)),
                                         F(vec)(A(4), n), n, F(vec)(A(5), n), k, 16 * n, rc, 7 * n,
                                         &d));
      return F(num)(rc, 7 * n);
    }
    if (IS("dop853_dense_eval")) { /* t0, h, y0, rc, t */
      n = LEN(2);
      T *out = (T *)R_alloc(n + 1, sizeof(T));
      TRY(F(rm_ode_dop853_dense_eval)((T)asReal(A(0)), (T)asReal(A(1)), F(vec)(A(2), n), n,
                                      F(vec)(A(3), 7 * n), LEN(3), (T)asReal(A(4)), out, n, &d));
      return F(num)(out, n);
    }
    /* The solvers: 0, f, t0, t1, y, options, then g or the output times. */
    n = LEN(4);
    T t0 = (T)asReal(A(2)), t1 = (T)asReal(A(3));
    T *y = F(vec)(A(4), n);
    F(rm_ode_options) o = F(options)(A(5));
    size_t nw = 26 * (n + 1); /* dop853_work_len(n + 1): the event keeps one more state */
    T *work = (T *)R_alloc(nw + 1, sizeof(T));
    rm_ode_stats stats;
    memset(&stats, 0, sizeof stats);
    if (IS("dop853_solve")) {
      TRY(F(rm_ode_dop853_solve)(F(rhs), c, t0, t1, y, n, &o, work, nw, &stats, &d));
      return solved(F(num)(y, n), &stats, NULL, R_NilValue);
    }
    if (IS("dop853_solve_dense")) { /* t1 is not used */
      size_t m = LEN(6), no = n * m;
      T *y_out = (T *)R_alloc(no + 1, sizeof(T));
      TRY(F(rm_ode_dop853_solve_dense)(F(rhs), c, t0, y, n, F(vec)(A(6), m), m, y_out, no, &o, work,
                                       nw, &stats, &d));
      SEXP table = PROTECT(allocMatrix(REALSXP, (int)m, (int)n));
      for (size_t i = 0; i < m; i++)
        for (size_t j = 0; j < n; j++) REAL(table)[i + j * m] = (double)y_out[i * n + j];
      SEXP r = solved(F(num)(y, n), &stats, "y_out", table);
      UNPROTECT(1);
      return r;
    }
    F(rm_ode_event) ev; /* dop853_solve_event */
    memset(&ev, 0, sizeof ev);
    c->g = A(6);
    TRY(F(rm_ode_dop853_solve_event)(F(rhs), F(event), c, t0, t1, y, n, &o, work, nw, &ev, &d));
    const char *names[] = {"found", "t", ""};
    SEXP v = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(v, 0, ScalarLogical(ev.found != 0));
    SET_VECTOR_ELT(v, 1, ScalarReal((double)ev.t));
    SEXP r = solved(F(num)(y, n), &ev.stats, "event", v);
    UNPROTECT(1);
    return r;
  }
  if (strncmp(what, "radau5", 6) == 0 || strncmp(what, "bdf", 3) == 0)
    return F(stiff)(what, a, c, &d);
  if (strncmp(what, "dae", 3) == 0) return F(dae_call)(what, a, c, &d);
  /* The solvers: method, f, t0, t1, y, options or steps, then one extra value. */
  size_t n = LEN(4);
  int method = asInteger(A(0));
  T t0 = (T)asReal(A(2)), t1 = (T)asReal(A(3));
  T *y = F(vec)(A(4), n);
  size_t nw = (strncmp(what, "rosenbrock", 10) == 0 ? n * n : 0) + 16 * n;
  T *work = (T *)R_alloc(nw + 1, sizeof(T));
  rm_ode_stats stats;
  memset(&stats, 0, sizeof stats);
  c->f = A(1);
  if (IS("solve_fixed") || IS("solve_fixed_richardson")) {
    uint32_t steps = (uint32_t)asReal(A(5));
    if (IS("solve_fixed")) {
      TRY(F(rm_ode_solve_fixed)(method, F(rhs), c, t0, t1, steps, y, n, work, nw, &stats, &d));
      return solved(F(num)(y, n), &stats, NULL, R_NilValue);
    }
    T *err = (T *)R_alloc(n + 1, sizeof(T));
    TRY(F(rm_ode_solve_fixed_richardson)(method, F(rhs), c, t0, t1, steps, y, n, err, n, work, nw,
                                         &stats, &d));
    SEXP e = PROTECT(F(num)(err, n));
    SEXP r = solved(F(num)(y, n), &stats, "err", e);
    UNPROTECT(1);
    return r;
  }
  F(rm_ode_options) o = F(options)(A(5));
  if (IS("solve")) {
    TRY(F(rm_ode_solve)(method, F(rhs), c, t0, t1, y, n, &o, work, nw, &stats, &d));
  } else if (IS("solve_with")) { /* extra: observe */
    c->observe = A(6);
    TRY(F(rm_ode_solve_with)(method, F(rhs), F(observer), c, t0, t1, y, n, &o, work, nw, &stats,
                             &d));
  } else if (IS("solve_dense")) { /* extra: the output times; t1 is not used */
    size_t m = LEN(6), no = n * m;
    T *y_out = (T *)R_alloc(no + 1, sizeof(T));
    TRY(F(rm_ode_solve_dense)(method, F(rhs), c, t0, y, n, F(vec)(A(6), m), m, y_out, no, &o, work,
                              nw, &stats, &d));
    SEXP table = PROTECT(allocMatrix(REALSXP, (int)m, (int)n));
    for (size_t i = 0; i < m; i++)
      for (size_t j = 0; j < n; j++) REAL(table)[i + j * m] = (double)y_out[i * n + j];
    SEXP r = solved(F(num)(y, n), &stats, "y_out", table);
    UNPROTECT(1);
    return r;
  } else if (IS("solve_integral")) {
    T *area = (T *)R_alloc(n + 1, sizeof(T));
    TRY(F(rm_ode_solve_integral)(method, F(rhs), c, t0, t1, y, n, area, n, &o, work, nw, &stats,
                                 &d));
    SEXP v = PROTECT(F(num)(area, n));
    SEXP r = solved(F(num)(y, n), &stats, "integral", v);
    UNPROTECT(1);
    return r;
  } else if (IS("solve_event") || IS("solve_event_dir")) { /* extra: g, direction */
    F(rm_ode_event) ev;
    memset(&ev, 0, sizeof ev);
    c->g = A(6);
    if (IS("solve_event"))
      TRY(F(rm_ode_solve_event)(method, F(rhs), F(event), c, t0, t1, y, n, &o, work, nw, &ev, &d));
    else
      TRY(F(rm_ode_solve_event_dir)(method, F(rhs), F(event), c, t0, t1, y, n, &o,
                                    asInteger(A(7)), work, nw, &ev, &d));
    const char *names[] = {"found", "t", ""};
    SEXP v = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(v, 0, ScalarLogical(ev.found != 0));
    SET_VECTOR_ELT(v, 1, ScalarReal((double)ev.t));
    SEXP r = solved(F(num)(y, n), &ev.stats, "event", v);
    UNPROTECT(1);
    return r;
  } else { /* rosenbrock23 (extra: jac) and rosenbrock23_fd */
    size_t *piv = (size_t *)R_alloc(n + 1, sizeof(size_t));
    if (IS("rosenbrock23")) {
      c->jac = A(6);
      TRY(F(rm_ode_rosenbrock23)(F(rhs), F(jacobian), c, t0, t1, y, n, &o, work, nw, piv, n, &stats,
                                 &d));
    } else {
      TRY(F(rm_ode_rosenbrock23_fd)(F(rhs), c, t0, t1, y, n, &o, work, nw, piv, n, &stats, &d));
    }
  }
  return solved(F(num)(y, n), &stats, NULL, R_NilValue);
#undef A
#undef IS
#undef LEN
#undef TRY
}

/* The Radau IIA and BDF functions. The argument lists are fixed by R/ode.R. */
static SEXP F(stiff)(const char *what, SEXP a, ctx *c, rm_ode_error_detail *d) {
#define A(i) VECTOR_ELT(a, i)
#define IS(s) (strcmp(what, s) == 0)
#define LEN(i) ((size_t)XLENGTH(A(i)))
#define TRY(e) do { if ((e) != 0) return failure(d); } while (0)
  size_t out_len = 0;
  if (IS("radau5_work_len") || IS("radau5_fd_work_len") || IS("bdf_work_len") ||
      IS("bdf_fd_work_len") || IS("bdf_band_work_len")) {
    if (IS("radau5_work_len")) TRY(F(rm_ode_radau5_work_len)(count(A(0)), &out_len, d));
    else if (IS("radau5_fd_work_len")) TRY(F(rm_ode_radau5_fd_work_len)(count(A(0)), &out_len, d));
    else if (IS("bdf_work_len")) TRY(F(rm_ode_bdf_work_len)(count(A(0)), &out_len, d));
    else if (IS("bdf_fd_work_len")) TRY(F(rm_ode_bdf_fd_work_len)(count(A(0)), &out_len, d));
    else TRY(F(rm_ode_bdf_band_work_len)(count(A(0)), count(A(1)), count(A(2)), &out_len, d));
    return ScalarReal((double)out_len);
  }
  if (IS("radau5_interp")) { /* theta, y0, z */
    size_t n = LEN(1), nz = LEN(2);
    T *o = (T *)R_alloc(n + 1, sizeof(T));
    TRY(F(rm_ode_radau5_interp)((T)asReal(A(0)), F(vec)(A(1), n), n, F(vec)(A(2), nz), nz, o, n, d));
    return F(num)(o, n);
  }
  if (IS("bdf_interp")) { /* s, order, d, n */
    size_t nd = LEN(2), n = count(A(3));
    T *o = (T *)R_alloc(n + 1, sizeof(T));
    TRY(F(rm_ode_bdf_interp)((T)asReal(A(0)), count(A(1)), F(vec)(A(2), nd), nd, o, n, d));
    return F(num)(o, n);
  }
  if (IS("bdf_fixed")) { /* order, steps, f, jac, t0, h, hist, y */
    size_t n = LEN(7), nh = LEN(6), nw = 0, np = n;
    TRY(F(rm_ode_bdf_work_len)(n, &nw, d));
    T *work = (T *)R_alloc(nw + 1, sizeof(T)), *y = F(vec)(A(7), n);
    size_t *piv = (size_t *)R_alloc(np + 1, sizeof(size_t));
    c->f = A(2);
    c->jac = A(3);
    TRY(F(rm_ode_bdf_fixed)(count(A(0)), (uint32_t)asReal(A(1)), F(rhs), F(jac1), c,
                            (T)asReal(A(4)), (T)asReal(A(5)), F(vec)(A(6), nh), nh, y, n, work, nw,
                            piv, np, d));
    return F(num)(y, n);
  }
  /* The solvers: f, jac, t0, t1, y, options, then kl and ku or the mass matrix. */
  size_t n = LEN(4), nw = 0, np = n;
  int radau = strncmp(what, "radau5", 6) == 0;
  c->f = A(0);
  c->jac = A(1);
  if (radau) {
    TRY(F(rm_ode_radau5_fd_work_len)(n, &nw, d));
    np = n * 3;
  } else if (IS("bdf_band")) {
    TRY(F(rm_ode_bdf_band_work_len)(n, count(A(6)), count(A(7)), &nw, d));
  } else {
    TRY(F(rm_ode_bdf_fd_work_len)(n, &nw, d));
  }
  T *work = (T *)R_alloc(nw + 1, sizeof(T)), *y = F(vec)(A(4), n);
  size_t *piv = (size_t *)R_alloc(np + 1, sizeof(size_t));
  F(rm_ode_options) o = F(options)(A(5));
  T t0 = (T)asReal(A(2)), t1 = (T)asReal(A(3));
  rm_ode_stats stats;
  memset(&stats, 0, sizeof stats);
  if (IS("radau5")) {
    TRY(F(rm_ode_radau5)(F(rhs), F(jac1), c, t0, t1, y, n, &o, work, nw, piv, np, &stats, d));
  } else if (IS("radau5_fd")) {
    TRY(F(rm_ode_radau5_fd)(F(rhs), c, t0, t1, y, n, &o, work, nw, piv, np, &stats, d));
  } else if (IS("radau5_mass") || IS("radau5_mass_fd")) {
    size_t nm = LEN(6);
    T *mass = F(vec)(A(6), nm);
    if (IS("radau5_mass"))
      TRY(F(rm_ode_radau5_mass)(F(rhs), F(jac1), mass, nm, c, t0, t1, y, n, &o, work, nw, piv, np,
                                &stats, d));
    else
      TRY(F(rm_ode_radau5_mass_fd)(F(rhs), mass, nm, c, t0, t1, y, n, &o, work, nw, piv, np, &stats,
                                   d));
  } else if (IS("bdf")) {
    TRY(F(rm_ode_bdf)(F(rhs), F(jac1), c, t0, t1, y, n, &o, work, nw, piv, np, &stats, d));
  } else if (IS("bdf_fd")) {
    TRY(F(rm_ode_bdf_fd)(F(rhs), c, t0, t1, y, n, &o, work, nw, piv, np, &stats, d));
  } else {
    TRY(F(rm_ode_bdf_band)(F(rhs), F(jac1), c, count(A(6)), count(A(7)), t0, t1, y, n, &o, work, nw,
                           piv, np, &stats, d));
  }
  return solved(F(num)(y, n), &stats, NULL, R_NilValue);
#undef A
#undef IS
#undef LEN
#undef TRY
}

/* The implicit solvers. Arguments: f, jac, t0, t1, y, yp, options, then flags, or kl and ku; for
 * the consistent start: f, jac, t0, y, yp, options, flags. The flags are numbers, 0 or not 0. */
static SEXP F(dae_call)(const char *what, SEXP a, ctx *c, rm_ode_error_detail *d) {
#define A(i) VECTOR_ELT(a, i)
#define IS(s) (strcmp(what, s) == 0)
#define LEN(i) ((size_t)XLENGTH(A(i)))
#define TRY(e) do { if ((e) != 0) return failure(d); } while (0)
  size_t out_len = 0;
  if (IS("dae_work_len")) TRY(F(rm_ode_dae_work_len)(count(A(0)), &out_len, d));
  else if (IS("dae_fd_work_len")) TRY(F(rm_ode_dae_fd_work_len)(count(A(0)), &out_len, d));
  else if (IS("dae_band_work_len")) {
    TRY(F(rm_ode_dae_band_work_len)(count(A(0)), count(A(1)), count(A(2)), &out_len, d));
  } else if (IS("dae_consistent_start_work_len")) {
    TRY(F(rm_ode_dae_consistent_start_work_len)(count(A(0)), &out_len, d));
  } else if (IS("dae_consistent_start_fd_work_len")) {
    TRY(F(rm_ode_dae_consistent_start_fd_work_len)(count(A(0)), &out_len, d));
  } else out_len = SIZE_MAX;
  if (out_len != SIZE_MAX) return ScalarReal((double)out_len);
  int start = strncmp(what, "dae_consistent_start", 20) == 0;
  size_t n = LEN(start ? 3 : 4), nw = 0;
  size_t flags_at = start ? 6 : 7;
  T *y = F(vec)(A(start ? 3 : 4), n), *yp = F(vec)(A(start ? 4 : 5), n);
  F(rm_ode_options) o = F(options)(A(start ? 5 : 6));
  T t0 = (T)asReal(A(2)), t1 = start ? (T)0 : (T)asReal(A(3));
  uint8_t *flags = (uint8_t *)R_alloc(n + 1, sizeof(uint8_t));
  if (start || IS("dae_differential")) {
    size_t have = LEN(flags_at);
    for (size_t i = 0; i < n; i++) flags[i] = i < have && REAL(A(flags_at))[i] != 0 ? 1 : 0;
  }
  c->f = A(0);
  c->jac = A(1);
  c->jac_len = 0;
  if (IS("dae_band")) {
    TRY(F(rm_ode_band_len)(n, count(A(7)), count(A(8)), &c->jac_len, d));
    TRY(F(rm_ode_dae_band_work_len)(n, count(A(7)), count(A(8)), &nw, d));
  } else if (IS("dae_fd")) {
    TRY(F(rm_ode_dae_fd_work_len)(n, &nw, d));
  } else if (IS("dae_consistent_start")) {
    TRY(F(rm_ode_dae_consistent_start_work_len)(n, &nw, d));
  } else if (IS("dae_consistent_start_fd")) {
    TRY(F(rm_ode_dae_consistent_start_fd_work_len)(n, &nw, d));
  } else {
    TRY(F(rm_ode_dae_work_len)(n, &nw, d));
  }
  T *work = (T *)R_alloc(nw + 1, sizeof(T));
  size_t *piv = (size_t *)R_alloc(n + 1, sizeof(size_t));
  rm_ode_stats stats;
  memset(&stats, 0, sizeof stats);
  if (IS("dae")) {
    TRY(F(rm_ode_dae)(F(residual), F(dae_jacobian), c, t0, t1, y, yp, n, &o, work, nw, piv, n,
                      &stats, d));
  } else if (IS("dae_fd")) {
    TRY(F(rm_ode_dae_fd)(F(residual), c, t0, t1, y, yp, n, &o, work, nw, piv, n, &stats, d));
  } else if (IS("dae_band")) {
    TRY(F(rm_ode_dae_band)(F(residual), F(dae_jacobian), c, count(A(7)), count(A(8)), t0, t1, y, yp,
                           n, &o, work, nw, piv, n, &stats, d));
  } else if (IS("dae_differential")) {
    TRY(F(rm_ode_dae_differential)(F(residual), F(dae_jacobian), c, flags, n, t0, t1, y, yp, n, &o,
                                   work, nw, piv, n, &stats, d));
  } else if (IS("dae_consistent_start")) {
    TRY(F(rm_ode_dae_consistent_start)(F(residual), F(dae_jacobian), c, t0, y, yp, n, flags, n, &o,
                                       work, nw, piv, n, &stats, d));
  } else if (IS("dae_consistent_start_fd")) {
    TRY(F(rm_ode_dae_consistent_start_fd)(F(residual), c, t0, y, yp, n, flags, n, &o, work, nw, piv,
                                          n, &stats, d));
  } else {
    return failure(d);
  }
  SEXP ypv = PROTECT(F(num)(yp, n));
  SEXP r = solved(F(num)(y, n), &stats, "yp", ypv);
  UNPROTECT(1);
  return r;
#undef A
#undef IS
#undef LEN
#undef TRY
}
