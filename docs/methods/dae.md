# Methods: `dae`

Sections are written by hand from the code of `src/dae.rs`; the form is in `docs/bibliography/README.md`.

## dae_work_len

**What it calculates.** The length of `work` for `dae`, `dae_observe` and `dae_differential`.

**Definition** (symbols: `n` the number of state values; `kl`, `ku` the band widths).
```text
dae_work_len(n) = n^2 + 24 n
```

**Steps in the code.** Saturating arithmetic, so an overflow gives `usize::MAX`.

**Range and errors.** No error. The pivots slice needs `n` values.

## dae_fd_work_len

**What it calculates.** The length of `work` for `dae_fd`.

**Definition** (symbols: `n` the number of state values; `kl`, `ku` the band widths).
```text
dae_fd_work_len(n) = dae_work_len(n) + 4 n
```

**Steps in the code.** Saturating arithmetic, so an overflow gives `usize::MAX`.

**Range and errors.** No error. The pivots slice needs `n` values.

## dae_band_work_len

**What it calculates.** The length of `work` for `dae_band`.

**Definition** (symbols: `n` the number of state values; `kl`, `ku` the band widths).
```text
dae_band_work_len(n) = band_len(n, kl, ku) + 24 n
```

**Steps in the code.** Saturating arithmetic, so an overflow gives `usize::MAX`.

**Range and errors.** No error. The pivots slice needs `n` values.

## dae_consistent_start_work_len

**What it calculates.** The length of `work` for `dae_consistent_start`.

**Definition** (symbols: `n` the number of state values; `kl`, `ku` the band widths).
```text
dae_consistent_start_work_len(n) = 2 n^2 + 6 n
```

**Steps in the code.** Saturating arithmetic, so an overflow gives `usize::MAX`.

**Range and errors.** No error. The pivots slice needs `n` values.

## dae_consistent_start_fd_work_len

**What it calculates.** The length of `work` for `dae_consistent_start_fd`.

**Definition** (symbols: `n` the number of state values; `kl`, `ku` the band widths).
```text
dae_consistent_start_fd_work_len(n) = dae_consistent_start_work_len(n) + 4 n
```

**Steps in the code.** Saturating arithmetic, so an overflow gives `usize::MAX`.

**Range and errors.** No error. The pivots slice needs `n` values.

## dae

**What it calculates.** `y(t1)` and `y'(t1)` for `F(t, y, y') = 0` of index 1 with BDF of variable order 1 to 5 and a Jacobian `dF/dy + c dF/dy'` given by the caller.

**Steps in the code.** Newton on `F(t + h, y_pred + d, (psi + gamma_k d) / h) = 0` with `c = gamma_k / h`; the step, order and error rules of `bdf`; the start check of `F(t0, y, yp)` against the tolerance. `work` needs `dae_work_len(n)` values, `pivots` `n`.

**Range and errors.** `InvalidInput`, `SingularMatrix` and the other solver errors.

**Source.** The equations are derived in the module docs from the backward-difference rule; no source text was read for them.

## dae_observe

**What it calculates.** The same as `dae`, with `obs(t0, t1, order, d)` called after each accepted step.

**Steps in the code.** The steps of `dae`, plus the call of `obs`; use `bdf_interp` for dense output.

**Range and errors.** `InvalidInput`, `SingularMatrix` and the other solver errors.

**Source.** The equations are derived in the module docs from the backward-difference rule; no source text was read for them.

## dae_differential

**What it calculates.** The same as `dae`, and the algebraic variables (`differential[j]` false) take no part in the error test.

**Steps in the code.** The steps of `dae` with a weight of zero for the algebraic variables.

**Range and errors.** `InvalidInput`, `SingularMatrix` and the other solver errors.

**Source.** The equations are derived in the module docs from the backward-difference rule; no source text was read for them.

## dae_fd

**What it calculates.** The same as `dae` with the Jacobian by finite differences.

**Steps in the code.** One change of `y_j` by `e` and of `yp_j` by `c e` together gives column `j`. `work` needs `dae_fd_work_len(n)` values.

**Range and errors.** `InvalidInput`, `SingularMatrix` and the other solver errors.

**Source.** The equations are derived in the module docs from the backward-difference rule; no source text was read for them.

## dae_band

**What it calculates.** The same as `dae` with a banded Jacobian.

**Steps in the code.** The matrix is stored and factored in band form. `work` needs `dae_band_work_len(n, kl, ku)` values.

**Range and errors.** `InvalidInput`, `SingularMatrix` and the other solver errors.

**Source.** The equations are derived in the module docs from the backward-difference rule; no source text was read for them.

## dae_consistent_start

**What it calculates.** Start values that satisfy `F(t0, y, yp) = 0`.

**Steps in the code.** Keep `y_j` of each differential variable; Newton finds `yp_j` of each differential variable and `y_j` of each algebraic one. Column `j` is `dF/dy'_j` or `dF/dy_j`. The step is halved while the residual norm grows; at most 50 iterations. A singular matrix gives an error that says the index may be above 1.

**Range and errors.** `InvalidInput`, `SingularMatrix` and the other solver errors.

**Source.** The equations are derived in the module docs from the backward-difference rule; no source text was read for them.

## dae_consistent_start_fd

**What it calculates.** The same as `dae_consistent_start` with the matrix by finite differences.

**Steps in the code.** The columns come from one-sided differences of `residual`.

**Range and errors.** `InvalidInput`, `SingularMatrix` and the other solver errors.

**Source.** The equations are derived in the module docs from the backward-difference rule; no source text was read for them.
