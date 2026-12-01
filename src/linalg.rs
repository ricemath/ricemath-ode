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
//!
//! The banded forms [`band_len`], [`band_lu_factor`] and [`band_lu_solve`] are described in
//! `spec/band_lu.yaml`; validation is in `tests/band_lu.rs`.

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
/// # Errors
///
/// Returns [`Error::InvalidInput`] for zero `n` (`"n"`), an unrepresentable matrix size
/// or short matrix (`"a"`), or fewer than `n` pivot entries (`"pivots"`), in that order.
/// Returns [`Error::SingularMatrix`] with the column of a zero pivot.
///
/// # Example
///
/// ```
/// use ricemath_ode::linalg::lu_factor;
/// let mut a = [0.0_f64, 1.0, 2.0, 3.0];
/// let mut pivots = [0; 2];
/// lu_factor(&mut a, 2, &mut pivots).unwrap();
/// assert_eq!(pivots, [1, 1]);
/// ```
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
/// # Errors
///
/// Returns [`Error::InvalidInput`] for zero `n` (`"n"`), an unrepresentable matrix size
/// or short factors (`"a"`), short pivots (`"pivots"`), or short right-hand side (`"b"`).
/// A pivot outside `0..n` also gives `"pivots"`. Supply factors from a successful
/// [`lu_factor`] call, with nonzero diagonal entries.
///
/// # Example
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

/// The length of the band storage of an `n` by `n` matrix: `(2 kl + ku + 1) n`.
///
/// `kl` is the number of subdiagonals and `ku` the number of superdiagonals. The result
/// saturates at `usize::MAX`.
///
/// # Example
///
/// ```
/// use ricemath_ode::linalg::band_len;
/// assert_eq!(band_len(5, 2, 1), 30);
/// ```
#[must_use]
pub const fn band_len(n: usize, kl: usize, ku: usize) -> usize {
    kl.saturating_mul(2)
        .saturating_add(ku)
        .saturating_add(1)
        .saturating_mul(n)
}

/// Checks `n` and the band storage, and returns its length and the length of one column.
fn band_shape<T: Float>(
    ab: &[T],
    n: usize,
    kl: usize,
    ku: usize,
) -> Result<(usize, usize), Error<T>> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    // A saturated length is longer than any slice of floats, so this also rejects overflow.
    let size = band_len(n, kl, ku);
    check_len("ab", ab, size)?;
    Ok((size, size / n))
}

/// Factors a banded `n` by `n` matrix in place with partial pivoting.
///
/// `ab` uses the LAPACK band layout: with `w = 2 kl + ku + 1`, the element `A[i][j]` of the
/// band (`j - ku <= i <= j + kl`) is at `ab[(kl + ku + i - j) + j * w]`. The first `kl`
/// entries of each column are room for the fill of the row swaps; their input values are
/// ignored. On return `ab` holds U (with up to `kl + ku` superdiagonals) and the
/// multipliers of L. `pivots[j]` is the row that was swapped with row `j`: the first row
/// with the largest absolute value in column `j`. A swap does not move the multipliers of
/// earlier columns. Only the first [`band_len`] entries and `n` pivot entries are used.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for zero `n` (`"n"`), a short or unrepresentable band
/// storage (`"ab"`), or fewer than `n` pivot entries (`"pivots"`), in that order.
/// Returns [`Error::SingularMatrix`] with the column of a zero pivot.
///
/// # Examples
///
/// ```
/// use ricemath_ode::linalg::{band_len, band_lu_factor};
/// // The matrix [[0, 1], [2, 3]] with kl = ku = 1: four entries for each column.
/// let mut ab = [0.0_f64, 0.0, 0.0, 2.0, 0.0, 1.0, 3.0, 0.0];
/// assert_eq!(ab.len(), band_len(2, 1, 1));
/// let mut pivots = [0; 2];
/// band_lu_factor(&mut ab, 2, 1, 1, &mut pivots).unwrap();
/// assert_eq!(pivots, [1, 1]);
/// ```
pub fn band_lu_factor<T: Float>(
    ab: &mut [T],
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &mut [usize],
) -> Result<(), Error<T>> {
    let (size, width) = band_shape(ab, n, kl, ku)?;
    check_len("pivots", pivots, n)?;
    let (ab, _) = ab.split_at_mut(size);
    for column in ab.chunks_exact_mut(width) {
        for fill in column.iter_mut().take(kl) {
            *fill = T::ZERO;
        }
    }
    let diagonal = kl + ku;
    for (j, pivot) in pivots.iter_mut().take(n).enumerate() {
        let below = kl.min(n - 1 - j);
        let (done, rest) = ab.split_at_mut((j + 1) * width);
        let Some(column) = done.chunks_exact_mut(width).next_back() else {
            continue;
        };
        let (_, column) = column.split_at_mut(diagonal);
        let mut largest = T::ZERO;
        let mut offset = 0;
        for (r, value) in column.iter().take(below + 1).enumerate() {
            if value.abs() > largest {
                largest = value.abs();
                offset = r;
            }
        }
        *pivot = j + offset;
        if largest == T::ZERO {
            return Err(Error::SingularMatrix { column: j });
        }
        column.swap(0, offset);
        let Some((head, tail)) = column.split_first_mut() else {
            continue;
        };
        for value in tail.iter_mut().take(below) {
            *value = *value / *head;
        }
        // The columns to the right that rows j and the pivot row can reach.
        for (shift, other) in (1..=diagonal).zip(rest.chunks_exact_mut(width)) {
            let (_, other) = other.split_at_mut(diagonal - shift);
            other.swap(0, offset);
            if let Some((upper, lower)) = other.split_first_mut() {
                for (value, l) in lower.iter_mut().zip(tail.iter().take(below)) {
                    *value = *value - *l * *upper;
                }
            }
        }
    }
    Ok(())
}

/// Solves `A x = b` using the factors and swaps produced by [`band_lu_factor`].
///
/// `n`, `kl` and `ku` are those of the factor call. The first `n` entries of `b` become `x`.
/// The factors must come from a successful call, with nonzero diagonal entries.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for zero `n` (`"n"`), a short or unrepresentable band
/// storage (`"ab"`), short pivots or a pivot `pivots[j]` outside
/// `j ..= min(n - 1, j + kl)` (`"pivots"`), or a short right-hand side (`"b"`). `b` is not
/// changed on an error.
///
/// # Examples
///
/// ```
/// use ricemath_ode::linalg::{band_lu_factor, band_lu_solve};
/// // The matrix [[0, 1], [2, 3]] with kl = ku = 1.
/// let mut ab = [0.0_f64, 0.0, 0.0, 2.0, 0.0, 1.0, 3.0, 0.0];
/// let mut pivots = [0; 2];
/// let mut b = [1.0, 5.0];
/// band_lu_factor(&mut ab, 2, 1, 1, &mut pivots).unwrap();
/// band_lu_solve(&ab, 2, 1, 1, &pivots, &mut b).unwrap();
/// assert!(b.iter().all(|x| (*x - 1.0).abs() < 1e-14));
/// ```
pub fn band_lu_solve<T: Float>(
    ab: &[T],
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &[usize],
    b: &mut [T],
) -> Result<(), Error<T>> {
    let (size, width) = band_shape(ab, n, kl, ku)?;
    check_len("pivots", pivots, n)?;
    let (pivots, _) = pivots.split_at(n);
    if pivots
        .iter()
        .enumerate()
        .any(|(j, p)| *p < j || *p >= n || *p - j > kl)
    {
        return Err(invalid("pivots", "each pivot must be in its column band"));
    }
    check_len("b", b, n)?;
    let (ab, _) = ab.split_at(size);
    let (b, _) = b.split_at_mut(n);
    let diagonal = kl + ku;
    for (j, (column, p)) in ab.chunks_exact(width).zip(pivots).enumerate() {
        b.swap(j, *p);
        let (done, rest) = b.split_at_mut(j + 1);
        if let Some(x) = done.last() {
            for (value, l) in rest
                .iter_mut()
                .zip(column.iter().skip(diagonal + 1).take(kl))
            {
                *value = *value - *l * *x;
            }
        }
    }
    for i in (0..n).rev() {
        let (_, rest) = b.split_at_mut(i);
        let mut columns = ab.chunks_exact(width).skip(i);
        if let (Some((value, after)), Some(own)) = (rest.split_first_mut(), columns.next()) {
            let mut s = *value;
            for (shift, (column, x)) in (1..=diagonal).zip(columns.zip(after)) {
                if let Some(u) = column.get(diagonal - shift) {
                    s = s - *u * *x;
                }
            }
            if let Some(d) = own.get(diagonal) {
                *value = s / *d;
            }
        }
    }
    Ok(())
}
