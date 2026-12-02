//! Oracle and algebraic checks for the matrix norm and LU condition estimate.
mod common;
use ricemath_ode::linalg::{self as la, lu_rcond1, matrix_norm1};
use ricemath_ode::{Error, Float};

#[test]
fn identity_and_validation() {
    assert_eq!(matrix_norm1(&[1.0_f64], 1).unwrap(), 1.0);
    assert_eq!(
        lu_rcond1(&[1.0_f64], 1, &[0], 1.0, &mut [0.0; 2]).unwrap(),
        1.0
    );
    for (n, a, p, norm, len, name) in [
        (0, &[1.0][..], &[0][..], 1.0, 2, "n"),
        (usize::MAX, &[1.0], &[0], 1.0, 2, "a"),
        (2, &[1.0], &[0], 1.0, 2, "a"),
        (1, &[1.0], &[], 1.0, 2, "pivots"),
        (1, &[1.0], &[1], 1.0, 2, "pivots"),
        (1, &[1.0], &[0], f64::NAN, 2, "anorm"),
        (1, &[1.0], &[0], f64::INFINITY, 2, "anorm"),
        (1, &[1.0], &[0], -1.0, 2, "anorm"),
        (1, &[1.0], &[0], 1.0, 1, "work"),
    ] {
        let result = lu_rcond1(a, n, p, norm, &mut vec![0.0; len]);
        assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
        if name == "n" || name == "a" {
            assert!(
                matches!(matrix_norm1(a, n), Err(Error::InvalidInput { name: got, .. }) if got == name)
            );
        }
    }
    let mut work = [0.0, 0.0, 99.0];
    assert_eq!(
        lu_rcond1(&[2.0, 99.0], 1, &[0, usize::MAX], 2.0, &mut work).unwrap(),
        1.0
    );
    assert_eq!(work[2], 99.0);
    assert_eq!(matrix_norm1(&[2.0, 99.0], 1).unwrap(), 2.0);
    assert_eq!(lu_rcond1(&[1.0], 1, &[0], 0.0, &mut work).unwrap(), 0.0);
    assert_eq!(
        lu_rcond1(&[0.0], 1, &[0], 1.0, &mut work),
        Err(Error::SingularMatrix { column: 0 })
    );
}

fn replay<T: Float>(data: &str) {
    let mut count = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let n = f[3].parse::<usize>().unwrap();
        let mut a: Vec<_> = f[4]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let norm = T::from_f64(f[5].parse().unwrap());
        let mut p = vec![0; n];
        let mut work = vec![T::ZERO; 2 * n];
        if f[7] == "-" {
            if f[2] == "work" {
                work.clear();
            }
            if f[2] == "pivots" {
                p.fill(n);
            }
            assert!(
                matches!(lu_rcond1(&a, n, &p, norm, &mut work), Err(Error::InvalidInput { name, .. }) if name == f[6])
            );
            continue;
        }
        let measured = matrix_norm1(&a, n).unwrap();
        let [o, x, k, scale] = [6, 7, 8, 9].map(|i| f[i].parse::<f64>().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((measured - norm).abs() <= T::from_f64(8.0) * T::EPSILON * norm);
        if a.iter().all(|v| v.to_f64().fract() == 0.0) {
            assert_eq!(measured, norm);
        }
        la::lu_factor(&mut a, n, &mut p).unwrap();
        let got = lu_rcond1(&a, n, &p, measured, &mut work).unwrap().to_f64();
        assert!((got - o).abs() <= bound, "{line}: {got}");
        assert!(got + bound >= x, "reciprocal bound: {line}");
        if f[2].starts_with("identity") {
            assert_eq!(got, 1.0);
        }
        count += 1;
    }
    assert_eq!(count, 30);
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/lu_rcond.tsv"));
    replay::<f32>(include_str!("data/lu_rcond_f32.tsv"));
    common::replay::<f64, _>("lu_solve", "-", |c| {
        let (n, mut a, mut b) = c.lu::<f64>();
        let mut p = vec![0; n];
        la::lu_factor(&mut a, n, &mut p)?;
        la::lu_solve(&a, n, &p, &mut b)?;
        Ok(common::Outcome {
            values: b,
            steps: None,
        })
    });
}
