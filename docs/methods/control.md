# Methods: `control`

Generated sections are written by hand from the code of `src/control.rs`; the form is in `docs/bibliography/README.md`.

## error_norm

**What it calculates.** One number for the error estimate of a step. A value of 1 or less means that the step meets the tolerance.

**Definition** (`err_i` the error estimate, `y0_i` and `y1_i` the state before and after the step, `atol` in the unit of `y`, `rtol` without unit, `n = err.len()`).
```text
sc_i = atol + rtol * max(|y0_i|, |y1_i|)
error_norm = sqrt( sum_i (err_i / sc_i)^2 / n )
```

**Steps in the code.** An empty `err` returns 0. Otherwise one loop over `i` in increasing order adds `(err_i / sc_i)^2`, then the sum is divided by `n` and the square root is taken. The loop reads `min(err.len(), y0.len(), y1.len())` values (it stops at the shortest slice).

**Range and errors.** No error value. The sum has no scaling against overflow: a ratio above about `1e154` (f64) gives `+infinity`. A scale of 0 (`atol = 0` and zero state) gives infinity or NaN.

## initial_step

**What it calculates.** The size of the first step of a run (positive; the direction is the sign of `t1 - t0`).

**Equation** (`rms(v) = sqrt(sum_i (v_i / sc_i)^2 / n)`, `sc_i = atol + rtol * |y0_i|`, `s = sign(t1 - t0)`, `q` the order of the step rule).
```text
d0 = rms(y0); d1 = rms(f0)
h0 = (d0 < 1e-5 or d1 < 1e-5) ? 1e-6 : 0.01 * d0 / d1;   h0 = min(h0, |t1 - t0|)
y1 = y0 + s h0 f0;  f1 = f(t0 + s h0, y1)
d2 = rms(f1 - f0) / h0
h1 = max(d1, d2) <= 1e-15 ? max(1e-6, h0 * 1e-3) : (0.01 / max(d1, d2))^(1 / (q + 1))
h  = min(100 * h0, h1, |t1 - t0|)
```

**Steps in the code.** The steps are the lines above, in this order. `f` is called once. `work` holds `2 * y0.len()` values for the Euler state and `f1`.

**Range and errors.** `InvalidInput` for a non-finite `t0` or `t1`, `t1 == t0`, an invalid state `y0`, `f0` shorter than `y0`, invalid `Options` or `work` shorter than `2 * y0.len()`.

**Source.** The rule is the usual start step rule of embedded Runge-Kutta codes. The constants were not taken from a source that was read.
