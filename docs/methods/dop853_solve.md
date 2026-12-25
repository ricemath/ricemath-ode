# Methods: `dop853_solve`

Generated sections are written by hand from the code of `src/dop853_solve.rs`; the form is in `docs/bibliography/README.md`.

## dop853_solve

**What it calculates.** `y(t1)` with DOP853 and adaptive steps; `t1 < t0` runs backward.

**Steps in the code.** The step rule of `solve` (safety 0.9, factors 0.2 to 10) with the error norm of `dop853_error_norm` and the exponent `-1/8`; a step is accepted when the norm is at most 1. It never makes the dense output.

**Range and errors.** The errors of `solve_with`.

## dop853_solve_dense

**What it calculates.** The state at each time of `t_out` from the dense output of order 7.

**Steps in the code.** As `dop853_solve`; for each step that holds an output time it makes 3 more calls of `f` (the dense stages); a step with no output time makes none. Times equal to `t0` get `y` as on entry. The final state stays in `y`.

**Range and errors.** The errors of `dop853_solve`; `InvalidInput` for a bad `t_out`.

## dop853_solve_event

**What it calculates.** The first sign change of `g(t, y)` and its time, by bisection on the dense output.

**Steps in the code.** On each accepted step, when `g` at the start and at the end have opposite signs (or `g` is 0 at the end), the dense output is made (3 calls of `f`) and bisected. A zero of `g` at `t0` is not an event. On an event `y` holds the state there and the result is `Event { found: true, t, .. }`; else `y` is the state at `t1` and `found` is false.

**Range and errors.** The errors of `dop853_solve`.
