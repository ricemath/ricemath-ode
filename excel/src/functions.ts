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
