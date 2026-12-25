# Methods: `bdf`

Generated sections are written by hand from the code of `src/bdf.rs`; the form is in `docs/bibliography/README.md`.

## bdf_work_len

**What it calculates.** The length of `work` for `bdf`, `bdf_observe` and `bdf_fixed`.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
bdf_work_len(n) = 2 n^2 + 23 n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error. The pivots slice needs `n` values.

## bdf_fd_work_len

**What it calculates.** The length of `work` for `bdf_fd`.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
bdf_fd_work_len(n) = bdf_work_len(n) + 3 n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error. The pivots slice needs `n` values.

## bdf_band_work_len

**What it calculates.** The length of `work` for `bdf_band`.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
bdf_band_work_len(n, kl, ku) = 2 band_len(n, kl, ku) + 23 n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error here; `bdf_band` needs `kl` and `ku` below `n`.

## bdf_interp

**What it calculates.** The dense output of one accepted BDF step at the time `t`.

**Equation** (`s = (t - t1) / h`, `h = t1 - t0`, `nabla^j y` the backward differences at `t1`).
```text
y(t1 + s h) = sum_{j=0..order} nabla^j y * s (s + 1) ... (s + j - 1) / j!
```

**Steps in the code.** `d` holds `order + 1` rows of `n` differences; the code sums the rows with the factor `s (s + 1) ... (s + j - 1) / j!` built row by row.

**Derivation.** The Newton backward-difference form of the interpolating polynomial through the last `order + 1` points `t1, t1 - h, ...` with equal spacing `h` is `p(t1 + s h) = sum_j (-1)^j C(-s, j) nabla^j y`. Since `(-1)^j C(-s, j) = s (s + 1) ... (s + j - 1) / j!`, this is the formula above. The error inside the step is of order `order + 1`.

**Range and errors.** `InvalidInput` for an order outside the supported range or short slices.

## bdf

**What it calculates.** `y(t1)` for a stiff `y' = f(t, y)` with BDF of variable order 1 to 5 and a Jacobian given by the caller.

**Steps in the code.** Variable step and order; a simplified Newton iteration on the corrector; the error estimates of the orders `k - 1`, `k` and `k + 1`; the step factor `0.9 err^(-1 / (q + 1))` of the best order `q`. `jac(t, y, j)` writes `df/dy` row-major. The Jacobian and the LU factors are reused while the step changes by less than 25 percent and Newton converges. A Newton failure with an old Jacobian renews it; with a new one it halves the step. The order changes only after `k + 1` steps of equal size. `work` needs `bdf_work_len(n)` values, `pivots` `n`.

**Range and errors.** `InvalidInput`, `SingularMatrix`, `TooManySteps`, `StepSizeTooSmall` and the other solver errors.

**Source.** The method is named in the module docs; no source text was read for it.

## bdf_observe

**What it calculates.** The same as `bdf`, and `obs(t0, t1, order, d)` is called for each accepted step with the `order + 1` rows of `n` backward differences at `t1`; use `bdf_interp` for dense output.

**Steps in the code.** The steps of `bdf`, plus the call of `obs` after each accepted step.

**Range and errors.** The errors of `bdf`.

## bdf_fd

**What it calculates.** The same as `bdf` with a forward-difference Jacobian from `fd_jacobian`.

**Steps in the code.** The steps of `bdf`; each Jacobian costs `n + 1` calls of `f`. `work` needs `bdf_fd_work_len(n)` values.

**Range and errors.** The errors of `bdf`.

## bdf_band

**What it calculates.** The same as `bdf` for a banded Jacobian with `kl` lower and `ku` upper diagonals.

**Steps in the code.** The steps of `bdf`; `jac(t, y, ab)` writes the band layout of `band_lu_factor`, and the Newton matrix is factored with `band_lu_factor`. `work` needs `bdf_band_work_len(n, kl, ku)` values.

**Range and errors.** `kl` and `ku` must be below `n`; the errors of `bdf`.

## bdf_fixed

**What it calculates.** `steps` steps of fixed size `h` and fixed order, for tests of the order.

**Steps in the code.** `plan = (order, steps)`, `time = (t0, h)`; `hist` holds the `order + 1` states at `t0, t0 + h, ...`. Each step solves the corrector to rounding with at most 20 Newton iterations and a new Jacobian for each iteration. The result at `t0 + (order + steps) h` goes to `y`.

**Range and errors.** `h` finite and not 0; the errors of `bdf`.
