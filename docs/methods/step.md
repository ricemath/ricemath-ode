# Methods: `step`

Generated sections are written by hand from the code of `src/step.rs`; the form is in `docs/bibliography/README.md`.

## step

**What it calculates.** One explicit Runge-Kutta step of size `h` from `(t, y)`, with the new state and an error estimate.

**Equation.** Symbols: `S` the stage count, `a_ij`, `b_j`, `e_j`, `c_i` the tableau entries (no units), `h` a step in the unit of time, `n = y.len()`. With `k_0 = f(t, y)` given on entry:
```text
Y_i   = y + h * sum_{j<i} a_ij k_j          i = 1 .. S-1
k_i   = f(t + c_i h, Y_i)
y_new = y + h * sum_j b_j k_j
err   = h * sum_j e_j k_j
```

**Steps in the code.**
1. Check `t` and `h` are finite, `y` is not empty, `k` holds `S * n` values, `y_new` and `err` hold `n` values. The first failure is returned as `InvalidInput`.
2. For each stage `i` from 1: `combine` sums `a_ij k_j` over `j` from 0 into `y_new` (each `a_ij` converted with `from_f64`); then `y_new = y + h * y_new`; then `f(t + c_i h, y_new)` fills stage `i` of `k`. `f` is called `S - 1` times.
3. `combine` with `b` gives the sum; `y_new = y + h * sum`.
4. `combine` with `e` gives `err = h * sum`. A tableau with `e` all zero gives `err` all zero.

The sums run over all `S` stages in order, from `j = 0`. The method does not accept or reject a step.

**Range and errors.** `InvalidInput` for the names `t`, `h`, `y`, `k`, `y_new`, `err`, in this order. Sources: the method is the explicit Runge-Kutta method of the tableau; no source was read for this library, so the gap stays in `docs/missing-citations.txt`.
