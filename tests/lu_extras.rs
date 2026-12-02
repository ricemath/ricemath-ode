//! Oracle replay and algebraic checks for determinants and transpose solves.
mod common;
use ricemath_ode::linalg::{
    band_len, band_lu_det, band_lu_factor, lu_det, lu_factor, lu_solve_transpose,
};
use ricemath_ode::{Error, Float};

fn replay<T: Float>(data: &str) -> (usize, usize) {
    let (mut values, mut errors) = (0, 0);
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 12);
        assert_eq!(f[1], "-");
        let [n, kl, ku, i] = [3, 4, 5, 8].map(|c| f[c].parse::<usize>().unwrap());
        let parse = |s: &str| {
            s.split(',')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect::<Vec<_>>()
        };
        let (original, rhs) = (parse(f[6]), parse(f[7]));
        let (mut a, mut b, mut p) = (original.clone(), rhs.clone(), vec![0; n]);
        if f[9] == "SingularMatrix" {
            assert_eq!(
                lu_solve_transpose(&a, n, &p, &mut b),
                Err(Error::SingularMatrix { column: i })
            );
            errors += 1;
            continue;
        }
        lu_factor(&mut a, n, &mut p).unwrap();
        let dense = lu_det(&a, n, &p).unwrap();
        let got = match f[0] {
            "lu_det" => dense,
            "lu_solve_transpose" => {
                lu_solve_transpose(&a, n, &p, &mut b).unwrap();
                for c in 0..n {
                    let (sum, size) = (0..n).fold((0.0, 0.0), |(s, m), r| {
                        let t = original[r * n + c].to_f64() * b[r].to_f64();
                        (s + t, m + t.abs())
                    });
                    let bound = 64.0 * T::EPSILON.to_f64() * (size + rhs[c].to_f64().abs());
                    assert!((sum - rhs[c].to_f64()).abs() <= bound);
                }
                b[i]
            }
            "band_lu_det" => {
                let width = 2 * kl + ku + 1;
                let mut ab = vec![T::from_f64(f64::NAN); band_len(n, kl, ku)];
                for r in 0..n {
                    for c in r.saturating_sub(kl)..n.min(r + ku + 1) {
                        ab[c * width + kl + ku + r - c] = original[r * n + c];
                    }
                }
                band_lu_factor(&mut ab, n, kl, ku, &mut p).unwrap();
                band_lu_det(&ab, n, kl, ku, &p).unwrap()
            }
            _ => panic!("unknown row: {line}"),
        }
        .to_f64();
        let [o, k, scale] = [9, 10, 11].map(|c| f[c].parse::<f64>().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((got - o).abs() <= bound, "{line}: {got}");
        if f[0] == "band_lu_det" {
            assert!((got - dense.to_f64()).abs() <= bound);
        }
        values += 1;
    }
    (values, errors)
}

#[test]
fn oracle_rows() {
    assert_eq!(replay::<f64>(include_str!("data/lu_extras.tsv")), (82, 2));
    let single = replay::<f32>(include_str!("data/lu_extras_f32.tsv"));
    assert_eq!(single, (82, 2));
    common::replay::<f64, _>("lu_solve", "-", |c| {
        let (n, mut a, mut b) = c.lu::<f64>();
        let mut p = vec![0; n];
        lu_factor(&mut a, n, &mut p)?;
        ricemath_ode::linalg::lu_solve(&a, n, &p, &mut b)?;
        Ok(common::Outcome {
            values: b,
            steps: None,
        })
    });
}

#[test]
fn validation_and_trailing_storage() {
    let (a, p, mut b) = ([2.0_f64, 99.0], [0, usize::MAX], [4.0, 99.0]);
    assert_eq!(lu_det(&a, 1, &p).unwrap(), 2.0);
    assert_eq!(band_lu_det(&a, 1, 0, 0, &p).unwrap(), 2.0);
    lu_solve_transpose(&a, 1, &p, &mut b).unwrap();
    assert_eq!(b, [2.0, 99.0]);
    for (n, factors, pivots, wanted) in [
        (0, &a[..], &p[..], "n"),
        (usize::MAX, &a, &p, "a"),
        (2, &a, &p, "a"),
        (1, &a, &[][..], "pivots"),
        (1, &a, &[1][..], "pivots"),
    ] {
        let det = lu_det(factors, n, pivots);
        let solve = lu_solve_transpose(factors, n, pivots, &mut b);
        assert!(matches!(det, Err(Error::InvalidInput { name, .. }) if name == wanted));
        assert!(matches!(solve, Err(Error::InvalidInput { name, .. }) if name == wanted));
    }
    let short = lu_solve_transpose(&a, 1, &p, &mut []);
    assert!(matches!(short, Err(Error::InvalidInput { name: "b", .. })));
    for (n, kl, pivots, wanted) in [
        (0, 0, &p[..], "n"),
        (2, usize::MAX, &p, "ab"),
        (2, 0, &[1, 1][..], "pivots"),
        (2, 0, &[0][..], "pivots"),
        (2, 0, &[0, 0][..], "pivots"),
    ] {
        let det = band_lu_det(&a, n, kl, 0, pivots);
        assert!(matches!(det, Err(Error::InvalidInput { name, .. }) if name == wanted));
    }
    assert_eq!(lu_det(&[0.0_f64], 1, &[0]).unwrap(), 0.0);
    assert_eq!(band_lu_det(&[0.0_f64], 1, 0, 0, &[0]).unwrap(), 0.0);
}
