//! Replay and residual tests for partial-pivot LU factorization and solution.
mod common;

use common::{Case, Outcome};
use ricemath_ode::linalg::{lu_factor, lu_solve};
use ricemath_ode::{Error, Float};

fn solve_case<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let (n, mut a, mut b) = c.lu::<T>();
    let mut pivots = vec![0; n];
    lu_factor(&mut a, n, &mut pivots)?;
    lu_solve(&a, n, &pivots, &mut b)?;
    Ok(Outcome {
        values: b,
        steps: None,
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("lu_solve", "-", solve_case);
    assert_eq!((r.rows, r.error_rows), (17, 2));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("lu_solve", "-", solve_case);
    assert_eq!((r.rows, r.error_rows), (17, 2));
}

#[test]
fn pivoted_residual() {
    let original = [2.0_f64, 1.0, 1.0, 4.0, -6.0, 0.0, -2.0, 7.0, 2.0];
    let rhs = [5.0, -2.0, 9.0];
    let (mut a, mut x, mut pivots) = (original, rhs, [0; 3]);
    lu_factor(&mut a, 3, &mut pivots).unwrap();
    lu_solve(&a, 3, &pivots, &mut x).unwrap();
    for (row, b) in original.chunks_exact(3).zip(rhs) {
        let residual = row.iter().zip(x).fold(-b, |s, (a, x)| s + a * x);
        assert!(residual.abs() < 1e-14, "{residual}");
    }
    // The tie in column 1 picks the first row.
    assert_eq!(pivots, [1, 1, 2]);
}

#[test]
fn singular_column() {
    let mut a = [1.0_f64, 0.0, 2.0, 0.0];
    assert_eq!(
        lu_factor(&mut a, 2, &mut [0; 2]),
        Err(Error::SingularMatrix { column: 1 })
    );
}

#[test]
fn input_errors() {
    let mut a = [1.0_f64, 0.0, 0.0, 1.0];
    for result in [lu_factor(&mut a, 0, &mut []), lu_solve(&a, 0, &[], &mut [])] {
        assert!(matches!(result, Err(Error::InvalidInput { name: "n", .. })));
    }
    for result in [
        lu_factor(&mut [], 2, &mut [0; 2]),
        lu_solve(&[], 2, &[0; 2], &mut [0.0; 2]),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { name: "a", .. })));
    }
    for result in [
        lu_factor(&mut a, 2, &mut [0]),
        lu_solve(&a, 2, &[0], &mut [0.0; 2]),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "pivots", .. })
        ));
    }
    assert!(matches!(
        lu_solve(&a, 2, &[0, 1], &mut [0.0]),
        Err(Error::InvalidInput { name: "b", .. })
    ));
}

fn identity<T: Float>() {
    let mut a = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    let mut b = [T::TWO, -T::ONE];
    let original = b;
    let mut pivots = [0; 2];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    lu_solve(&a, 2, &pivots, &mut b).unwrap();
    assert_eq!(b, original);
}

#[test]
fn identity_both_types() {
    identity::<f64>();
    identity::<f32>();
}

#[test]
fn extra_storage_and_reused_factors() {
    let mut a = [2.0_f64, 1.0, 4.0, 3.0, 99.0];
    let mut pivots = [0, 0, usize::MAX];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    assert_eq!(a[4].to_bits(), 99.0_f64.to_bits());
    assert_eq!(pivots[2], usize::MAX);
    for rhs in [[3.0, 7.0, 99.0], [6.0, 14.0, 99.0]] {
        let mut b = rhs;
        lu_solve(&a, 2, &pivots, &mut b).unwrap();
        assert!((2.0 * b[0] + b[1] - rhs[0]).abs() < 1e-14);
        assert!((4.0 * b[0] + 3.0 * b[1] - rhs[1]).abs() < 1e-14);
        assert_eq!(b[2].to_bits(), rhs[2].to_bits());
    }
}

#[test]
fn oversized_dimension_and_invalid_pivot() {
    for result in [
        lu_factor::<f64>(&mut [], usize::MAX, &mut []),
        lu_solve::<f64>(&[], usize::MAX, &[], &mut []),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { name: "a", .. })));
    }
    let mut b = [1.0_f64];
    assert!(matches!(
        lu_solve(&[1.0], 1, &[1], &mut b),
        Err(Error::InvalidInput { name: "pivots", .. })
    ));
    assert_eq!(b[0].to_bits(), 1.0_f64.to_bits());
}

#[test]
fn zero_diagonal_names_first_zero_column_f32_f64() {
    fn run<T: Float>() {
        let (o, z) = (T::ONE, T::ZERO);
        let mut b = [o, o, o];
        let first = [z, o, o, z, o, o, z, o, o];
        assert_eq!(
            lu_solve(&first, 3, &[0, 1, 2], &mut b),
            Err(Error::SingularMatrix { column: 0 })
        );
        let last = [o, z, z, z, o, z, z, z, z];
        assert_eq!(
            lu_solve(&last, 3, &[0, 1, 2], &mut b),
            Err(Error::SingularMatrix { column: 2 })
        );
        assert_eq!(b, [o, o, o]);
        // Invalid input wins over a singular diagonal.
        assert!(matches!(
            lu_solve(&last, 3, &[0, 1, 3], &mut b),
            Err(Error::InvalidInput { name: "pivots", .. })
        ));
        assert!(matches!(
            lu_solve(&last, 3, &[0, 1, 2], &mut b[..2]),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
    run::<f64>();
    run::<f32>();
}
