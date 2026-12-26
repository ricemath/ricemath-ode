import { OdeError, STATUS } from "../../wasm/js/ode.js";
import { call, engine } from "./engine.ts";

type Range = number[][];
function invalid(input: string): never {
  throw new OdeError(STATUS.INVALID_INPUT, "invalid_input", input, "invalid range or value");
}
function integer(value: number, input: string): number {
  if (!Number.isInteger(value) || value < 0 || value > 16777216) invalid(input);
  return value;
}

/**
 * Compute the dimensionless RMS scaled error of a step.
 * @customfunction ERROR_NORM
 * @param err Error estimates, state units, range read row by row; may be empty.
 * @param y0 Initial state, state units, at least as many values as err.
 * @param y1 Final state, state units, at least as many values as err.
 * @param atol Absolute tolerance, state units, nonnegative; scale must be nonzero.
 * @param rtol Relative tolerance, dimensionless, nonnegative.
 * @returns Dimensionless error norm; accept a step when at most 1.
 */
export function error_norm(err: Range, y0: Range, y1: Range, atol: number, rtol: number): number {
  return call(() => {
    const errors = err.flat();
    if (y0.flat().length < errors.length) invalid("y0");
    if (y1.flat().length < errors.length) invalid("y1");
    return engine().f64.errorNorm(
      atol,
      rtol,
      errors.length,
      errors,
      y0.flat().slice(0, errors.length),
      y1.flat().slice(0, errors.length),
    );
  });
}

/**
 * Evaluate the cubic Hermite form of an accepted step.
 * @customfunction HERMITE
 * @param step Six rows: t0, t1 (one time each), y0, y1 (state units), f0, f1 (state/time).
 * @param t Time, preferably within the step; outside extrapolates.
 * @param out Output range, state units; its cell count selects the returned component count.
 * @returns State values as a column, in state units; equal endpoint times can give NaN or infinity.
 */
export function hermite(step: Range, t: number, out: Range): Range {
  return call(() => {
    const [start, end, y0, y1, f0, f1] = step;
    const t0 = start?.[0];
    const t1 = end?.[0];
    if (step.length !== 6 || t0 === undefined || t1 === undefined || !y0 || !y1 || !f0 || !f1)
      invalid("step");
    const n = Math.min(out.flat().length, y0.length);
    if ([y1, f0, f1].some((row) => row.length < n)) invalid("step");
    return engine()
      .f64.hermite(t, t0, t1, n, y0.slice(0, n), y1.slice(0, n), f0.slice(0, n), f1.slice(0, n))
      .map((value) => [value]);
  });
}

/**
 * Return the adaptive solver work length, saturating on overflow.
 * @customfunction WORK_LEN
 * @param stages Tableau stage count, dimensionless integer, 0 to 16777216.
 * @param n State dimension, dimensionless integer, 0 to 16777216.
 * @returns Number of work values, dimensionless.
 */
export function work_len(stages: number, n: number): number {
  return call(() => engine().f64.workLen(integer(stages, "stages"), integer(n, "n")));
}

/**
 * Return the Richardson fixed solver work length, saturating on overflow.
 * @customfunction RICHARDSON_WORK_LEN
 * @param stages Tableau stage count, dimensionless integer, 0 to 16777216.
 * @param n State dimension, dimensionless integer, 0 to 16777216.
 * @returns Number of work values, dimensionless.
 */
export function richardson_work_len(stages: number, n: number): number {
  return call(() => engine().f64.richardsonWorkLen(integer(stages, "stages"), integer(n, "n")));
}

function values(range: Range, count: number, input: string): number[] {
  const flat = range.flat();
  if (flat.length < count) invalid(input);
  return flat.slice(0, count);
}
const swaps = (pivots: Range, n: number): number[] =>
  values(pivots, n, "pivots").map((p) => integer(p, "pivots"));
const column = (values: readonly number[]): Range => values.map((value) => [value]);
/** Factor a square matrix with partial pivoting.
 * @customfunction LU_FACTOR
 * @param a Row-major matrix, matrix units, at least n*n values.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @param pivots Swap output storage, dimensionless, at least n values.
 * @returns One row: LU entries in matrix units, then n dimensionless swaps. */
export function lu_factor(a: Range, n: number, pivots: Range): Range {
  return call(() => {
    n = integer(n, "n");
    values(pivots, n, "pivots");
    const result = engine().f64.luFactor(n, values(a, n * n, "a"));
    return [[...result.a, ...result.p]];
  });
}
/** Solve a factored square system.
 * @customfunction LU_SOLVE
 * @param a LU factors, matrix units, at least n*n values.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @param pivots Swaps, dimensionless integers in 0 to n-1, at least n values.
 * @param b Right-hand side, RHS units, at least n values.
 * @returns Solution column, RHS/matrix units. */
export function lu_solve(a: Range, n: number, pivots: Range, b: Range): Range {
  return call(() => {
    n = integer(n, "n");
    return column(
      engine().f64.luSolve(n, values(a, n * n, "a"), swaps(pivots, n), values(b, n, "b")),
    );
  });
}
/** Return the band storage length, saturating on overflow.
 * @customfunction BAND_LEN
 * @param n Matrix dimension, integer, 0 to 16777216.
 * @param kl Subdiagonals, integer, 0 to 16777216.
 * @param ku Superdiagonals, integer, 0 to 16777216.
 * @returns Number of storage values, dimensionless. */
export function band_len(n: number, kl: number, ku: number): number {
  return call(() => engine().f64.bandLen(integer(n, "n"), integer(kl, "kl"), integer(ku, "ku")));
}
/** Factor a matrix in column-major band storage.
 * @customfunction BAND_LU_FACTOR
 * @param ab Band storage, matrix units; (2*kl+ku+1)*n values, fill rows first.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @param kl Subdiagonals, integer, 0 to 16777216.
 * @param ku Superdiagonals, integer, 0 to 16777216.
 * @param pivots Swap output storage, dimensionless, at least n values.
 * @returns One row: band factors in matrix units, then n dimensionless swaps. */
export function band_lu_factor(ab: Range, n: number, kl: number, ku: number, pivots: Range): Range {
  return call(() => {
    [n, kl, ku] = [integer(n, "n"), integer(kl, "kl"), integer(ku, "ku")];
    values(pivots, n, "pivots");
    const result = engine().f64.bandLuFactor(n, kl, ku, values(ab, band_len(n, kl, ku), "ab"));
    return [[...result.ab, ...result.p]];
  });
}
/** Solve a factored band system.
 * @customfunction BAND_LU_SOLVE
 * @param ab Band factors, matrix units, at least band_len(n,kl,ku) values.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @param kl Subdiagonals, integer, 0 to 16777216.
 * @param ku Superdiagonals, integer, 0 to 16777216.
 * @param pivots Swaps, integers j to min(n-1,j+kl), at least n values.
 * @param b Right-hand side, RHS units, at least n values.
 * @returns Solution column, RHS/matrix units. */
export function band_lu_solve(
  ab: Range,
  n: number,
  kl: number,
  ku: number,
  pivots: Range,
  b: Range,
): Range {
  return call(() => {
    [n, kl, ku] = [integer(n, "n"), integer(kl, "kl"), integer(ku, "ku")];
    const a = values(ab, band_len(n, kl, ku), "ab");
    return column(engine().f64.bandLuSolve(n, kl, ku, a, swaps(pivots, n), values(b, n, "b")));
  });
}
/** Compute a determinant from square LU factors.
 * @customfunction LU_DET
 * @param a LU factors, matrix units, at least n*n values.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @param pivots Swaps, dimensionless integers in 0 to n-1, at least n values.
 * @returns Determinant, matrix units raised to n. */
export function lu_det(a: Range, n: number, pivots: Range): number {
  return call(() => {
    n = integer(n, "n");
    return engine().f64.luDet(n, values(a, n * n, "a"), swaps(pivots, n));
  });
}
/** Solve the transpose system from square LU factors.
 * @customfunction LU_SOLVE_TRANSPOSE
 * @param a LU factors, matrix units, at least n*n values.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @param pivots Swaps, dimensionless integers in 0 to n-1, at least n values.
 * @param b Right-hand side, RHS units, at least n values.
 * @returns Solution column, RHS/matrix units. */
export function lu_solve_transpose(a: Range, n: number, pivots: Range, b: Range): Range {
  return call(() => {
    n = integer(n, "n");
    return column(
      engine().f64.luSolveTranspose(n, values(a, n * n, "a"), swaps(pivots, n), values(b, n, "b")),
    );
  });
}
/** Compute a determinant from band LU factors.
 * @customfunction BAND_LU_DET
 * @param ab Band factors, matrix units, at least band_len(n,kl,ku) values.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @param kl Subdiagonals, integer, 0 to 16777216.
 * @param ku Superdiagonals, integer, 0 to 16777216.
 * @param pivots Swaps, integers j to min(n-1,j+kl), at least n values.
 * @returns Determinant, matrix units raised to n. */
export function band_lu_det(ab: Range, n: number, kl: number, ku: number, pivots: Range): number {
  return call(() => {
    [n, kl, ku] = [integer(n, "n"), integer(kl, "kl"), integer(ku, "ku")];
    const a = values(ab, band_len(n, kl, ku), "ab");
    return engine().f64.bandLuDet(n, kl, ku, a, swaps(pivots, n));
  });
}
/** Return the largest absolute column sum.
 * @customfunction MATRIX_NORM1
 * @param a Row-major original matrix, matrix units, at least n*n values.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @returns Matrix 1-norm, matrix units. */
export function matrix_norm1(a: Range, n: number): number {
  return call(() => {
    n = integer(n, "n");
    return engine().f64.matrixNorm1(n, values(a, n * n, "a"));
  });
}
/** Estimate the reciprocal matrix 1-norm condition number.
 * @customfunction LU_RCOND1
 * @param a LU factors, matrix units, at least n*n values.
 * @param n Matrix dimension, integer, 1 to 16777216.
 * @param pivots Swaps, dimensionless integers in 0 to n-1, at least n values.
 * @param anorm Original matrix 1-norm, matrix units, finite and nonnegative.
 * @param work Scratch storage, dimensionless, at least 2*n values.
 * @returns Reciprocal condition estimate, dimensionless; may overflow internally. */
export function lu_rcond1(a: Range, n: number, pivots: Range, anorm: number, work: Range): number {
  return call(() => {
    n = integer(n, "n");
    values(work, 2 * n, "work");
    return engine().f64.luRcond1(n, anorm, values(a, n * n, "a"), swaps(pivots, n));
  });
}
/** Return Rosenbrock work length n*n+9*n, saturating on overflow.
 * @customfunction ROSENBROCK23_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function rosenbrock23_work_len(n: number): number {
  return call(() => engine().f64.rosenbrock23WorkLen(integer(n, "n")));
}
/** Return finite-difference Rosenbrock work length, saturating on overflow.
 * @customfunction ROSENBROCK23_FD_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function rosenbrock23_fd_work_len(n: number): number {
  return call(() => engine().f64.rosenbrock23FdWorkLen(integer(n, "n")));
}
/** Return DOP853 work length 26*n, saturating on overflow.
 * @customfunction DOP853_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function dop853_work_len(n: number): number {
  return call(() => engine().f64.dop853WorkLen(integer(n, "n")));
}
/** Compute the dimensionless error norm of a DOP853 step.
 * @customfunction DOP853_ERROR_NORM
 * @param err5 Order 5 error estimates, state units, range read row by row; may be empty.
 * @param err3 Order 3 error estimates, state units, at least as many values as err5.
 * @param y0 Initial state, state units, at least as many values as err5.
 * @param y1 Final state, state units, at least as many values as err5.
 * @param atol Absolute tolerance, state units, nonnegative; scale must be nonzero.
 * @param rtol Relative tolerance, dimensionless, nonnegative.
 * @returns Dimensionless error norm; accept a step when at most 1. */
export function dop853_error_norm(
  err5: Range,
  err3: Range,
  y0: Range,
  y1: Range,
  atol: number,
  rtol: number,
): number {
  return call(() => {
    const e5 = err5.flat();
    const n = e5.length;
    const rest = [err3, y0, y1].map((range) => range.flat());
    if (rest.some((values) => values.length < n)) invalid("err3, y0 or y1");
    const [e3, a, b] = rest.map((values) => values.slice(0, n));
    return engine().f64.dop853ErrorNorm(atol, rtol, n, e5, e3 ?? [], a ?? [], b ?? []);
  });
}
/** Evaluate the dense output of a DOP853 step at one time.
 * @customfunction DOP853_DENSE_EVAL
 * @param t0 Time at the start of the step, finite.
 * @param h Step size, time units, not zero.
 * @param t Time wanted, preferably within the step; outside extrapolates.
 * @param y0 State at the start of the step, state units, one or more values.
 * @param rc Dense vectors from the library, at least 7 times as many values as y0.
 * @returns State values as a column, in state units. */
export function dop853_dense_eval(t0: number, h: number, t: number, y0: Range, rc: Range): Range {
  return call(() => {
    const state = y0.flat();
    const n = state.length;
    const dense = rc.flat();
    if (n === 0 || dense.length < 7 * n) invalid("rc");
    return engine()
      .f64.dop853DenseEval(t0, h, t, n, state, dense.slice(0, 7 * n))
      .map((value) => [value]);
  });
}
/** Return Radau IIA work length 6*n*n+16*n, saturating on overflow.
 * @customfunction RADAU5_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function radau5_work_len(n: number): number {
  return call(() => engine().f64.radau5WorkLen(integer(n, "n")));
}
/** Return finite-difference Radau IIA work length, saturating on overflow.
 * @customfunction RADAU5_FD_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function radau5_fd_work_len(n: number): number {
  return call(() => engine().f64.radau5FdWorkLen(integer(n, "n")));
}
/** Return BDF work length 2*n*n+23*n, saturating on overflow.
 * @customfunction BDF_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function bdf_work_len(n: number): number {
  return call(() => engine().f64.bdfWorkLen(integer(n, "n")));
}
/** Return finite-difference BDF work length, saturating on overflow.
 * @customfunction BDF_FD_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function bdf_fd_work_len(n: number): number {
  return call(() => engine().f64.bdfFdWorkLen(integer(n, "n")));
}
/** Return banded BDF work length, saturating on overflow.
 * @customfunction BDF_BAND_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @param kl Lower band width, integer, 0 to 16777216.
 * @param ku Upper band width, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function bdf_band_work_len(n: number, kl: number, ku: number): number {
  return call(() =>
    engine().f64.bdfBandWorkLen(integer(n, "n"), integer(kl, "kl"), integer(ku, "ku")),
  );
}
/** Return DAE work length n*n+24*n, saturating on overflow.
 * @customfunction DAE_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function dae_work_len(n: number): number {
  return call(() => engine().f64.daeWorkLen(integer(n, "n")));
}
/** Return finite-difference DAE work length, saturating on overflow.
 * @customfunction DAE_FD_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function dae_fd_work_len(n: number): number {
  return call(() => engine().f64.daeFdWorkLen(integer(n, "n")));
}
/** Return banded DAE work length, saturating on overflow.
 * @customfunction DAE_BAND_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @param kl Lower band width, integer, 0 to 16777216.
 * @param ku Upper band width, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function dae_band_work_len(n: number, kl: number, ku: number): number {
  return call(() =>
    engine().f64.daeBandWorkLen(integer(n, "n"), integer(kl, "kl"), integer(ku, "ku")),
  );
}
/** Return work length of the DAE start repair, saturating on overflow.
 * @customfunction DAE_CONSISTENT_START_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function dae_consistent_start_work_len(n: number): number {
  return call(() => engine().f64.daeConsistentStartWorkLen(integer(n, "n")));
}
/** Return finite-difference work length of the DAE start repair, saturating on overflow.
 * @customfunction DAE_CONSISTENT_START_FD_WORK_LEN
 * @param n State dimension, integer, 0 to 16777216.
 * @returns Number of work values, dimensionless. */
export function dae_consistent_start_fd_work_len(n: number): number {
  return call(() => engine().f64.daeConsistentStartFdWorkLen(integer(n, "n")));
}
/** Evaluate the Radau IIA collocation polynomial inside a step.
 * @customfunction RADAU5_INTERP
 * @param theta Position in the step, dimensionless, 0 at the start and 1 at the end.
 * @param y0 State at the start of the step, state units, one or more values.
 * @param z Stage increments from the library, state units, at least 3 times as many values as y0.
 * @returns State values as a column, in state units. */
export function radau5_interp(theta: number, y0: Range, z: Range): Range {
  return call(() => {
    const state = y0.flat();
    const n = state.length;
    const stages = z.flat();
    if (n === 0 || stages.length < 3 * n) invalid("z");
    return engine()
      .f64.radau5Interp(theta, n, state, stages.slice(0, 3 * n))
      .map((value) => [value]);
  });
}
/** Evaluate the BDF history polynomial inside a step.
 * @customfunction BDF_INTERP
 * @param s Position, dimensionless, 0 at the last accepted time.
 * @param order Order of the method, integer, 1 to 5.
 * @param n State dimension, integer, 1 to 16777216.
 * @param d Differences from the library, state units, at least (order+1)*n values.
 * @returns State values as a column, in state units. */
export function bdf_interp(s: number, order: number, n: number, d: Range): Range {
  return call(() => {
    n = integer(n, "n");
    order = integer(order, "order");
    if (n === 0 || order < 1 || order > 5) invalid("order or n");
    return engine()
      .f64.bdfInterp(s, order, n, values(d, (order + 1) * n, "d"))
      .map((value) => [value]);
  });
}
