# Methods: `linalg`

Generated sections are written by hand from the code of `src/linalg.rs`; the form is in `docs/bibliography/README.md`.

## band_len

**What it calculates.** The storage length of a band matrix in the LAPACK-style band layout.

**Definition** (symbols: `n` the number of state values; lengths count values of the float type).
```text
band_len(n, kl, ku) = (2 kl + ku + 1) n
```

**Steps in the code.** One expression with saturating multiplication and addition, so an overflow gives `usize::MAX` and not a wrap.

**Range and errors.** No error. `kl` is the number of subdiagonals and `ku` of superdiagonals; the `kl` extra rows hold the fill of the pivoting.

## lu_factor

**What it calculates.** The LU factorization with partial pivoting of a row-major `n` by `n` matrix, in place: `P A = L U`.

**Equation.** `P A = L U`, `L` unit lower triangular (its diagonal of ones is not stored), `U` upper triangular; `x = U^-1 L^-1 P b` (see `lu_solve`).

**Steps in the code.** For each column `j` in increasing order: choose the first row `p >= j` with the largest `|a[p][j]|`; record `pivots[j] = p`; a zero pivot gives `SingularMatrix { column: j }`; swap the whole rows `j` and `p`; for each lower row divide by the pivot to get the multiplier and update the row from left to right (Doolittle order). Only the first `n * n` matrix values and `n` pivot values are used.

**Range and errors.** `n >= 1`; `InvalidInput` for short storage; `SingularMatrix { column }` for a zero pivot.

## lu_solve

**What it calculates.** The solution of `A x = b` from the factors of `lu_factor`.

**Equation.** `x = U^-1 L^-1 P b`.

**Steps in the code.** Apply the recorded swaps to `b` in increasing column order; forward substitution through the unit lower triangle `L`; backward substitution through `U` (a zero diagonal gives `SingularMatrix { column }`). Each row subtracts products in increasing column order. The first `n` values of `b` become `x`.

**Range and errors.** `InvalidInput` for short `a`, `pivots` or `b`; `SingularMatrix`.

## band_lu_factor

**What it calculates.** The LU factorization with partial pivoting of a banded matrix in place, in the band layout of LAPACK.

**Equation.** With `w = 2 kl + ku + 1`, `A[i][j]` is stored at `ab[(kl + ku + i - j) + j * w]`; the first `kl` entries of each column are room for fill (the input there is ignored).

**Steps in the code.** For each column `j`: `pivots[j]` is the first row, among the `kl` rows below the diagonal and the diagonal, with the largest absolute value; a zero pivot gives `SingularMatrix`; the swap does not move the multipliers of earlier columns; the multipliers and the update of the columns inside the band follow in increasing order.

**Range and errors.** `InvalidInput` for a wrong shape or short storage; `SingularMatrix { column }`.

## band_lu_solve

**What it calculates.** The solution of `A x = b` for a band matrix from the factors of `band_lu_factor`.

**Equation.** `x = U^-1 L^-1 P b` with the band storage of `band_lu_factor`.

**Steps in the code.** Apply the swaps and the multipliers of each column in increasing order, then the backward substitution through `U` inside the band. The first `n` values of `b` become `x`.

**Range and errors.** `InvalidInput` for a wrong shape, short storage or invalid pivots; `SingularMatrix` for a zero diagonal of `U`.

## lu_det

**What it calculates.** The determinant of `A` from the factors of `lu_factor`.

**Equation.** `det A = (-1)^s * prod_i u_ii`, `s` the number of columns `j` with `pivots[j] != j`.

**Steps in the code.** `det` starts at 1. For `i` in increasing order it multiplies by `u_ii`, then changes the sign when `pivots[i] != i`.

**Derivation.** `P A = L U`, where `P` is the product of the swaps recorded in `pivots`. A swap of two different rows has determinant -1 and the identity (`pivots[j] == j`) has 1, so `det P = (-1)^s`. `L` is triangular with a diagonal of ones, so `det L = 1`. `U` is triangular, so `det U = prod u_ii`. Then `det P det A = det L det U` gives `det A = (-1)^s prod u_ii` because `det P = +-1`.

**Range and errors.** `InvalidInput` for invalid dimensions, short storage or pivots outside `0..n`. Overflow follows the float arithmetic.

## band_lu_det

**What it calculates.** The determinant of a band matrix from the factors of `band_lu_factor`.

**Equation.** `det A = (-1)^s * prod_j u_jj`, `s` the number of columns `j` with `pivots[j] != j`; `u_jj` is stored at `ab[kl + ku + j * w]`.

**Steps in the code.** `det` starts at 1. For each column `j` it multiplies by the stored diagonal `u_jj`, then changes the sign when `pivots[j] != j`.

**Derivation.** The factorization is `P A = L U` with the same structure as in `lu_det`: `L` has a diagonal of ones (its multipliers are not stored on the diagonal), `U` is upper triangular with the diagonal at row `kl + ku` of each stored column, and `P` is the product of the recorded swaps with `det P = (-1)^s`. So `det A = (-1)^s prod u_jj` as in `lu_det`.

**Range and errors.** `InvalidInput` for a wrong band shape, short `pivots`, or a pivot `p` with `p < j`, `p >= n` or `p - j > kl`.

## lu_solve_transpose

**What it calculates.** The solution of `A^T x = b` from the factors of `lu_factor`.

**Equation.** `A^T x = b` is solved by `U^T w = b`, `L^T v = w`, `x = P^T v`.

**Steps in the code.** Forward substitution through `U^T` (for `i` increasing: divide `b[i]` by `u_ii`, a zero gives `SingularMatrix { column: i }`, then subtract `u_ij * b[i]` from `b[j]`, `j > i`); backward substitution through `L^T` (unit diagonal; for `i` decreasing subtract `l_ik * b[i]` from `b[k]`, `k < i`); the recorded swaps applied in reverse order. The first `n` values of `b` become `x`.

**Derivation.** From `P A = L U` and `P^T P = I`: `A = P^T L U`, so `A^T = U^T L^T P`. Then `A^T x = b` means `U^T L^T P x = b`. Put `w = L^T P x`, `v = P x`: solve `U^T w = b` for `w`, `L^T v = w` for `v`, and then `x = P^T v`. `U^T` is lower triangular (forward substitution) and `L^T` is upper triangular with a unit diagonal (backward substitution). `P^T` undoes the swaps: apply them in the opposite order.

**Range and errors.** `InvalidInput` for invalid dimensions, short storage or `b`; `SingularMatrix`.

## matrix_norm1

**What it calculates.** The 1-norm of a matrix, the largest absolute column sum.

**Definition.** `||A||_1 = max_j sum_i |a_ij|` for a row-major `n` by `n` matrix.

**Steps in the code.** For each column `j` it sums `|a_ij|` in row order, starting from 0, and keeps the maximum.

**Range and errors.** `InvalidInput` when `a` is shorter than `n * n` or `n` is invalid.

## lu_rcond1

**What it calculates.** An estimate of the reciprocal 1-norm condition number `1 / (||A||_1 ||A^-1||_1)` from the LU factors and `anorm = ||A||_1`.

**Steps in the code.** It estimates `||A^-1||_1` by at most 5 rounds of a one-norm estimator that uses `lu_solve` and `lu_solve_transpose`: `y` starts at `1/n` in every entry (later at a unit vector at the position of the largest entry of the last transposed solve), `y = A^-1 y`, the estimate is `sum |y_i|`, the signs of `y` go to `z`, `z = A^-T z`, and the index of the largest `|z_j|` picks the next unit vector. From the second round on, the loop stops when `max |z_j| <= z[previous]`. The result is `1 / (anorm * est)`, and 0 when `est` is 0; `anorm = 0` returns 0 at once.

**Range and errors.** `InvalidInput` when `anorm` is not finite or is negative, or `work` is shorter than `2 n`; errors of the solves.

**Source.** The estimator is the one of Hager (1984); no text of it was read, so the details are those of the code.
