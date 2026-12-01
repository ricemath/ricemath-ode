//! The LU factorization with partial pivoting of a square matrix, and the solve with it.
//!
//! Status: planned. Row `LU-SOLVE` writes this module and its test file `tests/linalg.rs`, and
//! sets `status: implemented` in `spec/linalg.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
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
