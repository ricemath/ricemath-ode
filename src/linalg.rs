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
//! Banded forms ([`band_lu_factor`]): `spec/band_lu.yaml` and `tests/band_lu.rs`.

use crate::error::{Error, check_all_finite, check_len, check_no_nan, invalid};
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
    check_all_finite("a", a.split_at(size).0)?;
    Ok(size)
}

/// Splits a square table of numbers (a matrix) in two triangular parts, so that you can solve
/// linear equations with it fast. Use it before `lu_solve`.
///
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
/// # Units and citation
///
/// The entries of `a` have the caller's units (the units of `a` and of its factors agree; the
/// pivot test compares entries of one column only). The method is named in the book by Golub and
/// Van Loan (Gaussian elimination with partial pivoting); the source was not read here. The
/// citation state is `read: none` in `spec/linalg.yaml`, and no locator is given.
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
/// # How it fits
///
/// Call [`lu_solve`](crate::lu_solve()) or [`lu_solve_transpose`](crate::lu_solve_transpose())
/// next. [`lu_det`](crate::lu_det()) and [`lu_rcond1`](crate::lu_rcond1()) also read the factors.
/// [`band_lu_factor`](crate::band_lu_factor()) does the same for a [band
/// matrix](https://en.wikipedia.org/wiki/Band_matrix). [`rosenbrock23`](crate::rosenbrock23())
/// factors a matrix in each step. The method is [LU
/// factorisation](https://en.wikipedia.org/wiki/LU_decomposition) by [Gaussian
/// elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) with partial pivoting.
///
/// # See also
///
/// - [`lu_solve`]: use the factors to solve `A x = b`
/// - [`rosenbrock23`](crate::rosenbrock23()): a solver that factors a matrix each step
///
/// # References
///
/// - Method: `docs/methods/linalg.md#lu_factor`.
/// - Golub, G. H.; Van Loan, C. F. (no year). Matrix Computations. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `golub_matrix`.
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

/// Finds the unknown values `x` of the equations `A x = b`. Use it after `lu_factor`.
///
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
/// A pivot outside `0..n` also gives `"pivots"`. A zero U diagonal gives
/// [`Error::SingularMatrix`] with the first such column, after those checks.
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
/// # How it fits
///
/// Call [`lu_factor`](crate::lu_factor()) first.
/// [`lu_solve_transpose`](crate::lu_solve_transpose()) solves with `A^T` instead.
/// [`band_lu_solve`](crate::band_lu_solve()) is the version for a [band
/// matrix](https://en.wikipedia.org/wiki/Band_matrix). The method is forward and back substitution
/// after [LU factorisation](https://en.wikipedia.org/wiki/LU_decomposition).
///
/// # See also
///
/// - [`lu_factor`]: makes the factors this function needs
/// - [`rosenbrock23_step`](crate::rosenbrock23_step): uses both for its linear systems
///
/// # References
///
/// - Method: `docs/methods/linalg.md#lu_solve`.
/// - Golub, G. H.; Van Loan, C. F. (no year). Matrix Computations. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `golub_matrix`.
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
    check_all_finite("b", b.split_at(n).0)?;
    let (a, _) = a.split_at(size);
    if let Some(column) = a
        .chunks_exact(n)
        .enumerate()
        .position(|(i, row)| row.get(i).is_some_and(|d| *d == T::ZERO))
    {
        return Err(Error::SingularMatrix { column });
    }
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
    check_no_nan("b", b)
}

/// Tells you how much storage a band matrix needs. A band matrix has numbers only near the main
/// diagonal.
///
/// Band storage length `(2 kl + ku + 1) n` (`kl` sub-, `ku` superdiagonals), saturating.
///
/// # Usage
///
/// Use it to size the `ab` storage of [`band_lu_factor`] and [`band_lu_solve`]. A saturated
/// result means that no slice can hold the matrix.
///
/// # Examples
///
/// ```
/// use ricemath_ode::linalg::band_len;
/// assert_eq!(band_len(2, 1, 1), 8);
/// ```
///
/// # How it fits
///
/// Size the `ab` slice of [`band_lu_factor`](crate::band_lu_factor()) and
/// [`band_lu_solve`](crate::band_lu_solve()) with it. [`lu_factor`](crate::lu_factor()) is the
/// version for a full matrix.
///
/// # See also
///
/// - [`band_lu_factor`]: factors a matrix held in this storage
/// - [`band_lu_solve`]: solves with those factors
///
/// # References
///
/// - Method: `docs/methods/linalg.md#band_len`.
/// - Defined or derived in the method section; no outside source.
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
    // No slice is as long as a saturated length, so this also rejects overflow.
    let size = band_len(n, kl, ku);
    check_len("ab", ab, size)?;
    Ok((size, size / n))
}

/// Splits a band matrix in two parts, so that you can solve equations with it fast and with little
/// storage.
///
/// Factors a banded `n` by `n` matrix in place with partial pivoting.
///
/// LAPACK band layout: with `w = 2 kl + ku + 1`, `A[i][j]` is at
/// `ab[(kl + ku + i - j) + j * w]`. The first `kl` entries of each column are room for fill
/// (input ignored). `pivots[j]` is the first row with the largest absolute value in column
/// `j`; a swap does not move the multipliers of earlier columns.
///
/// # Usage
///
/// Use it before [`band_lu_solve`], once per matrix, when the nonzero entries lie near the
/// diagonal. Size `ab` with [`band_len`]; it is replaced by the factors. `pivots` holds at
/// least `n` entries. A common mistake is to pass a row-major full matrix.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `n` (`"n"`), a short band storage (`"ab"`) or short
/// `pivots`; [`Error::SingularMatrix`] with the column of a zero pivot.
///
/// # Examples
///
/// ```
/// use ricemath_ode::linalg::band_lu_factor;
/// // [[0, 1], [2, 3]] with kl = ku = 1
/// let mut ab = [0.0_f64, 0.0, 0.0, 2.0, 0.0, 1.0, 3.0, 0.0];
/// let mut pivots = [0; 2];
/// band_lu_factor(&mut ab, 2, 1, 1, &mut pivots).unwrap();
/// assert_eq!(pivots, [1, 1]);
/// ```
///
/// # How it fits
///
/// Size `ab` with [`band_len`](crate::band_len()). Call [`band_lu_solve`](crate::band_lu_solve())
/// or [`band_lu_det`](crate::band_lu_det()) next. [`lu_factor`](crate::lu_factor()) is the version
/// for a full matrix. The method is [Gaussian
/// elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) with row swaps, inside the
/// [band matrix](https://en.wikipedia.org/wiki/Band_matrix).
///
/// # See also
///
/// - [`band_lu_solve`]: use the factors to solve `A x = b`
/// - [`band_len`]: the length of the band storage
/// - [`lu_factor`]: the same factorization for a full matrix
///
/// # References
///
/// - Method: `docs/methods/linalg.md#band_lu_factor`.
/// - Golub, G. H.; Van Loan, C. F. (no year). Matrix Computations. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `golub_matrix`.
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
    // Only the entries of the band count: the fill room and the corners may hold anything.
    for (j, column) in ab.chunks_exact(width).enumerate() {
        let (first, last) = (j.saturating_sub(ku), n.min(j.saturating_add(kl) + 1));
        let band = column.get(kl + ku + first - j..kl + ku + last - j).unwrap_or(&[]);
        check_all_finite("ab", band)?;
    }
    ab.chunks_exact_mut(width)
        .for_each(|column| column.split_at_mut(kl).0.fill(T::ZERO));
    let diagonal = kl + ku;
    for (j, pivot) in pivots.iter_mut().take(n).enumerate() {
        let below = kl.min(n - 1 - j);
        let (done, rest) = ab.split_at_mut((j + 1) * width);
        let (_, column) = done.split_at_mut(j * width + diagonal);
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

/// Finds the unknown values `x` of `A x = b` for a band matrix. Use it after `band_lu_factor`.
///
/// Solves `A x = b` using the factors and swaps produced by [`band_lu_factor`].
///
/// The first `n` entries of `b` become `x`; use the sizes and factors of a successful call.
///
/// # Usage
///
/// Use it after a successful [`band_lu_factor`], with the same `n`, `kl` and `ku`, and with
/// `ab` and `pivots` unchanged. It can be called again with a new `b` without a new
/// factorization. A common mistake is to solve with [`lu_solve`], which expects full storage.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `n` (`"n"`), a short band storage (`"ab"`), short
/// pivots or a `pivots[j]` outside `j ..= min(n - 1, j + kl)` (`"pivots"`), or a short
/// right-hand side (`"b"`); [`Error::SingularMatrix`] with the first column whose U diagonal
/// is zero. `b` is not changed on an error.
///
/// # Examples
///
/// ```
/// use ricemath_ode::linalg::{band_lu_factor, band_lu_solve};
/// let mut ab = [0.0_f64, 0.0, 0.0, 2.0, 0.0, 1.0, 3.0, 0.0];
/// let mut pivots = [0; 2];
/// let mut b = [1.0, 5.0];
/// band_lu_factor(&mut ab, 2, 1, 1, &mut pivots).unwrap();
/// band_lu_solve(&ab, 2, 1, 1, &pivots, &mut b).unwrap();
/// assert!(b.iter().all(|x| (*x - 1.0).abs() < 1e-14));
/// ```
///
/// # How it fits
///
/// Call [`band_lu_factor`](crate::band_lu_factor()) first. [`lu_solve`](crate::lu_solve()) is the
/// version for a full matrix, with a different storage layout. The method is forward and back
/// substitution on a [band matrix](https://en.wikipedia.org/wiki/Band_matrix).
///
/// # See also
///
/// - [`band_lu_factor`]: makes the factors this function needs
/// - [`band_len`]: the length of the band storage
/// - [`lu_solve`]: the same solve for a full matrix
///
/// # References
///
/// - Method: `docs/methods/linalg.md#band_lu_solve`.
/// - Golub, G. H.; Van Loan, C. F. (no year). Matrix Computations. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: `golub_matrix`.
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
    check_all_finite("b", b.split_at(n).0)?;
    let (ab, _) = ab.split_at(size);
    let (b, _) = b.split_at_mut(n);
    let diagonal = kl + ku;
    if let Some(column) = ab
        .chunks_exact(width)
        .position(|c| c.get(diagonal).is_some_and(|d| *d == T::ZERO))
    {
        return Err(Error::SingularMatrix { column });
    }
    for (j, (column, p)) in ab.chunks_exact(width).zip(pivots).enumerate() {
        b.swap(j, *p);
        let (done, rest) = b.split_at_mut(j + 1);
        let x = done.last().copied().unwrap_or(T::ZERO);
        for (value, l) in rest
            .iter_mut()
            .zip(column.iter().skip(diagonal + 1).take(kl))
        {
            *value = *value - *l * x;
        }
    }
    for i in (0..n).rev() {
        let (_, rest) = b.split_at_mut(i);
        let mut columns = ab.chunks_exact(width).skip(i);
        if let (Some((value, after)), Some(own)) = (rest.split_first_mut(), columns.next()) {
            let mut s = *value;
            for (shift, (column, x)) in (1..=diagonal).zip(columns.zip(after)) {
                s = column.get(diagonal - shift).map_or(s, |u| s - *u * *x);
            }
            *value = own.get(diagonal).map_or(s, |d| s / *d);
        }
    }
    check_no_nan("b", b)
}

fn check_factors<T: Float>(a: &[T], n: usize, pivots: &[usize]) -> Result<usize, Error<T>> {
    let size = matrix_len(a, n)?;
    check_len("pivots", pivots, n)?;
    if pivots.iter().take(n).any(|p| *p >= n) {
        return Err(invalid("pivots", "each pivot must be less than n"));
    }
    Ok(size)
}
/// Gives the determinant of a matrix, a number that is 0 only when the matrix cannot be inverted.
/// Use it after `lu_factor`.
///
/// Returns the determinant from [`lu_factor`], multiplying U's diagonal and swap signs.
/// # Usage
/// Pass factors and swaps from a successful factorization; overflow follows scalar arithmetic.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid dimensions, short storage, or pivots outside `0..n`.
/// # Examples
/// ```
/// assert_eq!(ricemath_ode::linalg::lu_det(&[2.0_f64], 1, &[0]).unwrap(), 2.0);
/// ```
/// # How it fits
/// Call [`lu_factor`](crate::lu_factor()) first. [`band_lu_det`](crate::band_lu_det()) is the
/// version for a [band matrix](https://en.wikipedia.org/wiki/Band_matrix).
/// [`lu_rcond1`](crate::lu_rcond1()) tells you if the matrix is close to singular. The
/// [determinant](https://en.wikipedia.org/wiki/Determinant) comes from [LU
/// factorisation](https://en.wikipedia.org/wiki/LU_decomposition).
/// # See also
/// [`band_lu_det`], [`lu_solve_transpose`].
///
/// # References
///
/// - Method: `docs/methods/linalg.md#lu_det`.
/// - Defined or derived in the method section; no outside source.
pub fn lu_det<T: Float>(a: &[T], n: usize, pivots: &[usize]) -> Result<T, Error<T>> {
    let size = check_factors(a, n, pivots)?;
    let a = a.split_at(size).0;
    let mut det = T::ONE;
    for (i, (row, p)) in a.chunks_exact(n).zip(pivots).enumerate() {
        det = det * row.get(i).copied().unwrap_or(T::ZERO);
        det = if *p == i { det } else { -det };
    }
    Ok(det)
}
/// Finds the unknown values `x` of the equations `A^T x = b`, where `A^T` is the matrix turned on
/// its diagonal. Use it with the factors of `lu_factor`.
///
/// Solves `A^T x = b` from [`lu_factor`]: U transpose, L transpose, then reversed swaps.
/// # Usage
/// Pass factors and swaps from a successful factorization; only the first `n` entries of `b` change.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid dimensions, short factors, invalid pivots,
/// or short `b`, in that order; [`Error::SingularMatrix`] for a zero U diagonal.
/// # Examples
/// ```
/// let mut b = [4.0_f64];
/// ricemath_ode::linalg::lu_solve_transpose(&[2.0], 1, &[0], &mut b).unwrap();
/// assert_eq!(b, [2.0]);
/// ```
/// # How it fits
/// It uses the same factors as [`lu_solve`](crate::lu_solve()). [`lu_rcond1`](crate::lu_rcond1())
/// needs such solves inside it. The method is back and forward substitution after [LU
/// factorisation](https://en.wikipedia.org/wiki/LU_decomposition).
/// # See also
/// [`lu_solve`], [`lu_det`].
///
/// # References
///
/// - Method: `docs/methods/linalg.md#lu_solve_transpose`.
/// - Defined or derived in the method section; no outside source.
pub fn lu_solve_transpose<T: Float>(
    a: &[T],
    n: usize,
    pivots: &[usize],
    b: &mut [T],
) -> Result<(), Error<T>> {
    let size = check_factors(a, n, pivots)?;
    let a = a.split_at(size).0;
    check_len("b", b, n)?;
    check_all_finite("b", b.split_at(n).0)?;
    let (b, _) = b.split_at_mut(n);
    for (i, row) in a.chunks_exact(n).enumerate() {
        let (_, rest) = b.split_at_mut(i);
        if let Some((value, after)) = rest.split_first_mut() {
            let diagonal = row.get(i).copied().unwrap_or(T::ZERO);
            if diagonal == T::ZERO {
                return Err(Error::SingularMatrix { column: i });
            }
            *value = *value / diagonal;
            for (x, u) in after.iter_mut().zip(row.iter().skip(i + 1)) {
                *x = *x - *u * *value;
            }
        }
    }
    for (i, row) in a.chunks_exact(n).enumerate().rev() {
        let (before, rest) = b.split_at_mut(i);
        if let Some(value) = rest.first() {
            for (x, l) in before.iter_mut().zip(row) {
                *x = *x - *l * *value;
            }
        }
    }
    for (i, p) in pivots.iter().take(n).enumerate().rev() {
        b.swap(i, *p);
    }
    check_no_nan("b", b)
}
/// Gives the determinant of a band matrix. Use it after `band_lu_factor`.
///
/// Returns the determinant from [`band_lu_factor`] using U's diagonal and the swap signs.
/// # Usage
/// Pass factors from a successful band factorization with the same bandwidths; trailing entries are ignored.
/// # Errors
/// Returns [`Error::InvalidInput`] for zero `n`, short or overflowing storage, short pivots, or pivots outside their band, in that order.
/// # Examples
/// ```
/// assert_eq!(ricemath_ode::linalg::band_lu_det(&[2.0_f64], 1, 0, 0, &[0]).unwrap(), 2.0);
/// ```
/// # How it fits
/// Call [`band_lu_factor`](crate::band_lu_factor()) first. [`lu_det`](crate::lu_det()) is the
/// version for a full matrix. The [determinant](https://en.wikipedia.org/wiki/Determinant) comes
/// from the factors of a [band matrix](https://en.wikipedia.org/wiki/Band_matrix).
/// # See also
/// [`lu_det`], [`band_lu_solve`].
///
/// # References
///
/// - Method: `docs/methods/linalg.md#band_lu_det`.
/// - Defined or derived in the method section; no outside source.
pub fn band_lu_det<T: Float>(
    ab: &[T],
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &[usize],
) -> Result<T, Error<T>> {
    let (size, width) = band_shape(ab, n, kl, ku)?;
    check_len("pivots", pivots, n)?;
    let valid = |(j, p): (usize, &usize)| *p >= j && *p < n && *p - j <= kl;
    if !pivots.iter().take(n).enumerate().all(valid) {
        return Err(invalid("pivots", "each pivot must be in its column band"));
    }
    let ab = ab.split_at(size).0;
    let mut det = T::ONE;
    for (i, (column, p)) in ab.chunks_exact(width).zip(pivots).enumerate() {
        det = det * column.get(kl + ku).copied().unwrap_or(T::ZERO);
        det = if *p == i { det } else { -det };
    }
    check_no_nan("ab", &[det])?;
    Ok(det)
}

/// Gives the size of a matrix as the largest sum of the absolute values in one column. Use it
/// before `lu_rcond1`.
///
/// Returns the largest absolute column sum, summing each column in row order.
/// # Usage
/// Pass the original row-major matrix before factorization; trailing entries are ignored.
/// # Errors
/// Returns [`Error::InvalidInput`] for zero `n` or short or overflowing matrix storage.
/// # Examples
/// ```
/// assert_eq!(ricemath_ode::linalg::matrix_norm1(&[1.0_f64, -2.0, 3.0, 4.0], 2).unwrap(), 6.0);
/// ```
/// # How it fits
/// Call it on the matrix before [`lu_factor`](crate::lu_factor()). Then pass the result to
/// [`lu_rcond1`](crate::lu_rcond1()). The result is the [matrix
/// 1-norm](https://en.wikipedia.org/wiki/Matrix_norm).
/// # See also
/// [`lu_rcond1`], [`lu_factor`].
///
/// # References
///
/// - Method: `docs/methods/linalg.md#matrix_norm1`.
/// - Defined or derived in the method section; no outside source.
pub fn matrix_norm1<T: Float>(a: &[T], n: usize) -> Result<T, Error<T>> {
    let size = matrix_len(a, n)?;
    let a = a.split_at(size).0;
    let mut norm = T::ZERO;
    for j in 0..n {
        let sum = a
            .iter()
            .skip(j)
            .step_by(n)
            .fold(T::ZERO, |s, v| s + v.abs());
        norm = norm.max(sum);
    }
    Ok(norm)
}

/// Tells you how safe it is to solve with a matrix. A value near 0 means that small errors in the
/// data can give large errors in the answer.
///
/// Estimates the reciprocal 1-norm condition number using five Hager rounds at most.
/// # Usage
/// Pass successful LU factors and the original matrix's [`matrix_norm1`] as `anorm`.
/// Supply at least `2 * n` work entries; trailing work and inputs are untouched.
/// This reciprocal is an upper estimate; unscaled arithmetic can overflow.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid factors as in [`lu_det`], nonfinite or
/// negative `anorm`, or short `work`, in that order; [`Error::SingularMatrix`] for a zero U diagonal.
/// # Examples
/// ```
/// let r = ricemath_ode::linalg::lu_rcond1(&[2.0_f64], 1, &[0], 2.0, &mut [0.0; 2]);
/// assert_eq!(r.unwrap(), 1.0);
/// ```
/// # How it fits
/// Compute `anorm` with [`matrix_norm1`](crate::matrix_norm1()) before
/// [`lu_factor`](crate::lu_factor()). Then pass the factors and `anorm` here. Use
/// [`lu_det`](crate::lu_det()) for the determinant. It measures the [condition
/// number](https://en.wikipedia.org/wiki/Condition_number).
/// # See also
/// [`lu_solve`], [`lu_solve_transpose`].
///
/// # References
///
/// - Method: `docs/methods/linalg.md#lu_rcond1`.
/// - Hager, W. W. (1984). Condition Estimates. SIAM Journal on Scientific and Statistical Computing, 5, 2, 311-316. doi:10.1137/0905023. Locator: missing. Role: algorithm. Read: none, no one has read it for this library yet.
/// - Gap: source not read: hager1984.
pub fn lu_rcond1<T: Float>(
    a: &[T],
    n: usize,
    pivots: &[usize],
    anorm: T,
    work: &mut [T],
) -> Result<T, Error<T>> {
    check_factors(a, n, pivots)?;
    if !anorm.is_finite() || anorm < T::ZERO {
        return Err(invalid("anorm", "must be finite and nonnegative"));
    }
    check_len("work", work, n.saturating_mul(2))?;
    if anorm == T::ZERO {
        return Ok(T::ZERO);
    }
    let (y, rest) = work.split_at_mut(n);
    let z = rest.split_at_mut(n).0;
    let mut previous = n;
    let mut est = T::ZERO;
    for round in 0..5 {
        y.fill(if previous == n {
            T::ONE / crate::float::from_len(n)
        } else {
            T::ZERO
        });
        if let Some(value) = y.get_mut(previous) {
            *value = T::ONE;
        }
        lu_solve(a, n, pivots, y)?;
        est = y.iter().fold(T::ZERO, |s, v| s + v.abs());
        for (s, v) in z.iter_mut().zip(y.iter()) {
            *s = if *v >= T::ZERO { T::ONE } else { -T::ONE };
        }
        lu_solve_transpose(a, n, pivots, z)?;
        let (mut j, mut largest) = (0, T::ZERO);
        for (i, value) in z.iter().enumerate() {
            if value.abs() > largest {
                j = i;
                largest = value.abs();
            }
        }
        if round > 0 && largest <= z.get(previous).copied().unwrap_or(T::ZERO) {
            break;
        }
        previous = j;
    }
    Ok(if est == T::ZERO {
        T::ZERO
    } else {
        T::ONE / (anorm * est)
    })
}
