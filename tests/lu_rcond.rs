//! Oracle and algebraic checks for the matrix norm and LU condition estimate.
mod common;
use ricemath_ode::linalg::{self as la, lu_rcond1, matrix_norm1};
use ricemath_ode::{Error, Float};

#[test]
fn identity_and_validation() {
    assert_eq!(matrix_norm1(&[1.0_f64], 1).unwrap(), 1.0);
    assert_eq!(lu_rcond1(&[1.0_f64], 1, &[0], 1.0, &mut [0.0; 2]).unwrap(), 1.0);
}
