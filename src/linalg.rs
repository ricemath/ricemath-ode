//! The LU factorization with partial pivoting of a square matrix, and the solve with it.
//!
//! Design point D10 of `PLAN.md`; validation is in `tests/linalg.rs` and `spec/linalg.yaml`.
//!
//! Public signatures (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn lu_factor<T: Float>(a: &mut [T], n: usize, pivots: &mut [usize]) -> Result<(), Error<T>>
//! pub fn lu_solve<T: Float>(a: &[T], n: usize, pivots: &[usize], b: &mut [T]) -> Result<(), Error<T>>
//! ```
//!
//! `a` holds the matrix row by row (`a[i * n + j]`). Inputs: `n == 0` gives `InvalidInput`
//! `"n"`; `a.len() < n * n` gives `"a"`; `pivots.len() < n` gives `"pivots"`; `b.len() < n`
//! gives `"b"` (use `crate::error::check_len`). Write the loops without slice indexing (the
//! lint `indexing_slicing` is an error in `src/`): use `chunks_exact_mut(n)`, `split_at_mut`,
//! `swap` and iterators.
//!
//! `lu_factor` (Doolittle, in place, this operation order):
//!
//! ```text
//! for col in 0 .. n:
//!     p = the first row r >= col with the largest |a[r][col]|
//!     pivots[col] = p
//!     a[p][col] == 0: return Err(Error::SingularMatrix { column: col })
//!     swap the whole rows p and col (when p != col)
//!     for r in col + 1 .. n:
//!         l = a[r][col] / a[col][col];  a[r][col] = l
//!         for c in col + 1 .. n: a[r][c] = a[r][c] - l * a[col][c]
//! ```
//!
//! `lu_solve`: for `i` in `0 .. n` swap `b[i]` and `b[pivots[i]]`; forward: for `i` in
//! `0 .. n`, `s = b[i]`, for `j < i`: `s = s - a[i][j] * b[j]`, `b[i] = s`; back: for `i`
//! from `n - 1` down to 0, `s = b[i]`, for `j > i` (rising): `s = s - a[i][j] * b[j]`,
//! `b[i] = s / a[i][i]`.
//!
//! Fixture rows: `lu_solve` (`extra` = `n;a row by row;b`, `index` = component of `x`), with
//! the error rows `SingularMatrix` and `InvalidInput:a`.

use crate::error::{Error, check_len, invalid};
use crate::float::Float;

/// Checks the matrix dimensions before any arithmetic or slice splitting.
fn matrix_len<T: Float>(a: &[T], n: usize) -> Result<usize, Error<T>> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    let size = n
        .checked_mul(n)
        .ok_or_else(|| invalid("a", "matrix size overflows usize"))?;
    check_len("a", a, size)?;
    Ok(size)
}

/// Factors a row-major `n` by `n` matrix in place using Doolittle elimination.
///
/// Each column selects the first row with the largest absolute pivot, swaps whole rows,
/// then updates each lower row from left to right. The result stores the strict lower
/// triangle of unit-diagonal L and the upper triangle of U. `pivots` records the swaps.
/// Only the first `n * n` matrix entries and `n` pivot entries are used.
///
/// # Usage
///
/// Use it before [`lu_solve`], once per matrix; solve many right-hand sides with one
/// factorization. `a` is row-major `n` by `n` and is replaced by the factors; `pivots` holds at
/// least `n` entries. Partial pivoting is used, with no scaling. Matrices with very different row
/// sizes may lose accuracy, more in `f32` than in `f64`; use `f64` when the matrix is
/// ill-conditioned. A common mistake is to pass a column-major matrix or to reuse `a` after the call.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for zero `n` (`"n"`), an unrepresentable matrix size
/// or short matrix (`"a"`), or fewer than `n` pivot entries (`"pivots"`), in that order.
/// Returns [`Error::SingularMatrix`] with the column of a zero pivot.
///
/// # Examples
///
/// ```
/// use ricemath_ode::linalg::lu_factor;
/// let mut a = [0.0_f64, 1.0, 2.0, 3.0];
/// let mut pivots = [0; 2];
/// lu_factor(&mut a, 2, &mut pivots).unwrap();
/// assert_eq!(pivots, [1, 1]);
/// ```
///
/// # See also
///
/// - [`lu_solve`]: use the factors to solve `A x = b`
/// - [`rosenbrock23`](crate::rosenbrock23()): a solver that factors a matrix each step
pub fn lu_factor<T: Float>(a: &mut [T], n: usize, pivots: &mut [usize]) -> Result<(), Error<T>> {
    let size = matrix_len(a, n)?;
    check_len("pivots", pivots, n)?;
    let (a, _) = a.split_at_mut(size);
    for (col, pivot) in pivots.iter_mut().take(n).enumerate() {
        let mut largest = T::ZERO;
        let mut p = col;
        for (r, row) in a.chunks_exact(n).enumerate().skip(col) {
            if let Some(value) = row.get(col) {
                if value.abs() > largest {
                    largest = value.abs();
                    p = r;
                }
            }
        }
        *pivot = p;
        if largest == T::ZERO {
            return Err(Error::SingularMatrix { column: col });
        }
        if p != col {
            for c in 0..n {
                a.swap(col * n + c, p * n + c);
            }
        }
        let (done, rest) = a.split_at_mut((col + 1) * n);
        if let Some(upper) = done.chunks_exact(n).next_back() {
            let (_, upper) = upper.split_at(col);
            if let Some((diagonal, upper)) = upper.split_first() {
                for row in rest.chunks_exact_mut(n) {
                    let (_, tail) = row.split_at_mut(col);
                    if let Some((lower, tail)) = tail.split_first_mut() {
                        *lower = *lower / *diagonal;
                        for (value, u) in tail.iter_mut().zip(upper) {
                            *value = *value - *lower * *u;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// Solves `A x = b` using the factors and swaps produced by [`lu_factor`].
///
/// Applies the swaps in increasing column order, then performs forward substitution
/// through unit-diagonal L and backward substitution through U. Each row subtracts
/// products in increasing column order. The first `n` entries of `b` become `x`.
/// `a` holds at least `n * n` factor entries and `pivots` at least `n` swap entries.
///
/// # Usage
///
/// Use it after a successful [`lu_factor`], with the same `n`, and with `a` and `pivots`
/// unchanged. `b` holds the right-hand side and becomes `x`. It can be called again with new
/// `b` without a new factorization. A common mistake is to call it on the matrix before
/// [`lu_factor`], or with `pivots` of a different matrix.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for zero `n` (`"n"`), an unrepresentable matrix size
/// or short factors (`"a"`), short pivots (`"pivots"`), or short right-hand side (`"b"`).
/// A pivot outside `0..n` also gives `"pivots"`. Supply factors from a successful
/// [`lu_factor`] call, with nonzero diagonal entries.
///
/// # Examples
///
/// ```
/// use ricemath_ode::linalg::{lu_factor, lu_solve};
/// let mut a = [0.0_f64, 1.0, 2.0, 3.0];
/// let mut pivots = [0; 2];
/// let mut b = [1.0, 5.0];
/// lu_factor(&mut a, 2, &mut pivots).unwrap();
/// lu_solve(&a, 2, &pivots, &mut b).unwrap();
/// assert!(b.iter().all(|x| (*x - 1.0).abs() < 1e-14));
/// ```
///
/// # See also
///
/// - [`lu_factor`]: makes the factors this function needs
/// - [`rosenbrock23_step`](crate::rosenbrock23_step): uses both for its linear systems
pub fn lu_solve<T: Float>(
    a: &[T],
    n: usize,
    pivots: &[usize],
    b: &mut [T],
) -> Result<(), Error<T>> {
    let size = matrix_len(a, n)?;
    check_len("pivots", pivots, n)?;
    let (pivots, _) = pivots.split_at(n);
    if pivots.iter().any(|p| *p >= n) {
        return Err(invalid("pivots", "each pivot must be less than n"));
    }
    check_len("b", b, n)?;
    let (a, _) = a.split_at(size);
    let (b, _) = b.split_at_mut(n);
    for (i, p) in pivots.iter().enumerate() {
        b.swap(i, *p);
    }
    for (i, row) in a.chunks_exact(n).enumerate() {
        let (done, rest) = b.split_at_mut(i);
        if let Some(value) = rest.first_mut() {
            let mut s = *value;
            for (coefficient, x) in row.iter().zip(done) {
                s = s - *coefficient * *x;
            }
            *value = s;
        }
    }
    for (i, row) in a.chunks_exact(n).enumerate().rev() {
        let (_, rest) = b.split_at_mut(i);
        let (_, upper) = row.split_at(i);
        if let (Some((value, done)), Some((diagonal, upper))) =
            (rest.split_first_mut(), upper.split_first())
        {
            let mut s = *value;
            for (coefficient, x) in upper.iter().zip(done) {
                s = s - *coefficient * *x;
            }
            *value = s / *diagonal;
        }
    }
    Ok(())
}
