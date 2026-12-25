# Methods: `fixed`

Generated sections are written by hand from the code of `src/fixed.rs`; the form is in `docs/bibliography/README.md`.

## richardson_work_len

**What it calculates.** The length of the `work` slice of `solve_fixed_richardson`.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
richardson_work_len(stages, n) = work_len(stages, n) + 2 * n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error.

## solve_fixed

**What it calculates.** `y(t1)` with exactly `steps` equal steps of an explicit Runge-Kutta tableau.

**Equation.** `h = (t1 - t0) / steps`, `t = t0 + i h`, `y_new = y + h * sum_j b_j k_j`, the stage sum in tableau order.

**Steps in the code.** Every step evaluates all `S` stages, also the first for a first-same-as-last tableau; the error weights are not used. Counters: `steps = accepted`, `rejected = jacobians = 0`, `evaluations = steps * S`. A negative `h` runs backward; equal endpoints still make all steps.

**Range and errors.** `InvalidInput` for a wrong input or short `work`.

## solve_fixed_richardson

**What it calculates.** `y(t1)` with step doubling and an estimate of the error.

**Equation.** `p` the order of the tableau, `d = 2^p - 1`, `y1` the result of `steps` steps, `y2` of `2 steps`: `err = (y2 - y1) / d`, `y = y2 + err`.

**Steps in the code.** Two runs of `solve_fixed`; the counters are added; `err` estimates the global error of `y2` and `y` has one order more.

**Range and errors.** `work` needs `richardson_work_len(S, n)` values; the errors of `solve_fixed`.
