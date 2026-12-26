# Methods: `solve`

Generated sections are written by hand from the code of `src/solve.rs`; the form is in `docs/bibliography/README.md`.

## work_len

**What it calculates.** The length of the `work` slice of `solve` and `solve_with`.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
work_len(stages, n) = (stages + 2) * n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error. `stages` is the number of stages of the tableau.

## solve

**What it calculates.** The state `y(t1)` of `y' = f(t, y)` with `y(t0) = y0`, with an embedded Runge-Kutta pair and an adaptive step.

**Steps in the code.** It is `solve_with` with an observer that never stops the run (see `solve_with`).

**Range and errors.** The errors of `solve_with`.

## solve_with

**What it calculates.** The same as `solve`, and it shows each accepted step to an observer that can stop the run.

**Equation.** The step factor `fac = min(10, max(0.2, 0.9 * norm^(-1 / (q + 1))))`, `q` the step order of the tableau; the next step is `min(|h| * fac, max_step)`.

**Steps in the code.** `f0 = f(t0, y0)`. The first step is `options.first_step`, or `initial_step` with `q`; then at most `max_step`. Each attempt: `TooManySteps` when `max_steps` steps are made; `StepSizeTooSmall` when `h <= 16 * EPSILON * |t|`; the step ends at `t1` when `h >= |t1 - t|`, else at `t + h` (or `t - h` for `t1 < t0`); one `step`; `error_norm(err, y, y_new, atol, rtol)`. A step is accepted when the error norm is at most 1 and `y_new` is finite. Then `f1 = f(t_new, y_new)` (the last stage for a first-same-as-last tableau), `observe` sees the step, and the next size follows the formula (factor 10 for a norm of 0; at most 1 just after a rejection). A rejected step retries with `|h| * max(0.2, 0.9 * norm^(-1 / (q + 1)))`, 0.2 for a NaN or infinite norm. The run ends at `t1` or when `observe` returns true.

**Range and errors.** `InvalidInput` for a wrong input, `NonFiniteValue`, `TooManySteps`, `StepSizeTooSmall`.
