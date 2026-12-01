//! Replay, residual, dense comparison and input tests of the banded LU factor and solve.
use ricemath_ode::linalg::{band_len, band_lu_factor, band_lu_solve, lu_factor, lu_solve};
use ricemath_ode::{Error, Float};

fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

/// Replays the rows of a data file and returns the numbers of value rows and error rows.
///
/// Columns: function, method, name, n, kl, ku, A (dense, row by row), b, i, o, k, scale. A
/// singular row has the column of the zero pivot in `i` and `SingularMatrix` in `o`.
fn replay<T: Float>(data: &str) -> (usize, usize) {
    let (mut rows, mut error_rows) = (0, 0);
    let lines = data.lines().filter(|l| !l.starts_with('#')).skip(1);
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!((f.len(), f[0], f[1]), (12, "band_lu_solve", "-"), "{line}");
        let name = f[2];
        let [n, kl, ku, i] = [3, 4, 5, 8].map(|c| f[c].parse::<usize>().unwrap());
        let (a, rhs) = (list::<T>(f[6]), list::<T>(f[7]));
        assert_eq!((a.len(), rhs.len()), (n * n, n), "{name}");
        let mut ab = to_band(&a, n, kl, ku, T::ZERO);
        let mut pivots = vec![0; n];
        let factored = band_lu_factor(&mut ab, n, kl, ku, &mut pivots);
        if f[9] == "SingularMatrix" {
            assert_eq!(factored, Err(Error::SingularMatrix { column: i }), "{name}");
            error_rows += 1;
            continue;
        }
        factored.unwrap();
        let mut x = rhs.clone();
        band_lu_solve(&ab, n, kl, ku, &pivots, &mut x).unwrap();
        let [o, k, scale] = [9, 10, 11].map(|c| f[c].parse::<f64>().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        let got = x[i].to_f64();
        assert!((got - o).abs() <= bound, "{name} {i}: {got} {o} {bound}");
        // Route P: the dense solver gives the same value within the bound.
        let (mut dense, mut y, mut p) = (a, rhs, vec![0; n]);
        lu_factor(&mut dense, n, &mut p).unwrap();
        lu_solve(&dense, n, &p, &mut y).unwrap();
        assert!((got - y[i].to_f64()).abs() <= bound, "{name} {i}: dense");
        rows += 1;
    }
    (rows, error_rows)
}

#[test]
fn replay_f64() {
    let counts = replay::<f64>(include_str!("data/band_lu.tsv"));
    assert_eq!(counts, (412, 2));
}

#[test]
fn replay_f32() {
    let counts = replay::<f32>(include_str!("data/band_lu_f32.tsv"));
    assert_eq!(counts, (412, 2));
}

/// Copies a dense row-major matrix into LAPACK band storage; the fill rows hold `fill`.
fn to_band<T: Float>(a: &[T], n: usize, kl: usize, ku: usize, fill: T) -> Vec<T> {
    let width = 2 * kl + ku + 1;
    let mut ab = vec![fill; band_len(n, kl, ku)];
    for i in 0..n {
        for j in i.saturating_sub(kl)..n.min(i + ku + 1) {
            ab[(kl + ku + i - j) + j * width] = a[i * n + j];
        }
    }
    ab
}

/// A banded matrix with small diagonal entries, so that the factorization must swap rows.
fn sample(n: usize, kl: usize, ku: usize) -> Vec<f64> {
    let mut a = vec![0.0; n * n];
    for i in 0..n {
        for j in i.saturating_sub(kl)..n.min(i + ku + 1) {
            let v = f64::from(u32::try_from((7 * i + 3 * j) % 11).unwrap()) - 5.5;
            a[i * n + j] = if i == j && kl > 0 { v / 64.0 } else { v };
        }
    }
    a
}

#[test]
fn matches_dense_and_has_small_residual() {
    let bands = [
        (0, 0),
        (1, 0),
        (0, 1),
        (1, 1),
        (2, 1),
        (1, 3),
        (3, 2),
        (9, 9),
    ];
    for n in [1, 2, 3, 5, 8, 13] {
        for (kl, ku) in bands {
            let a = sample(n, kl, ku);
            let rhs: Vec<f64> = (0..n)
                .map(|i| 1.0 + f64::from(u8::try_from(i).unwrap()))
                .collect();
            let (mut dense, mut x_dense, mut p_dense) = (a.clone(), rhs.clone(), vec![0; n]);
            let want = lu_factor(&mut dense, n, &mut p_dense);
            let mut ab = to_band(&a, n, kl, ku, f64::NAN);
            let mut pivots = vec![0; n];
            assert_eq!(band_lu_factor(&mut ab, n, kl, ku, &mut pivots), want);
            if want.is_err() {
                continue;
            }
            assert_eq!(pivots, p_dense, "{n} {kl} {ku}");
            lu_solve(&dense, n, &p_dense, &mut x_dense).unwrap();
            let mut x = rhs.clone();
            band_lu_solve(&ab, n, kl, ku, &pivots, &mut x).unwrap();
            let size = x.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
            for (band, full) in x.iter().zip(&x_dense) {
                assert!(
                    (band - full).abs() <= 64.0 * f64::EPSILON * size,
                    "{n} {kl} {ku}"
                );
            }
            for (row, b) in a.chunks_exact(n).zip(&rhs) {
                let residual = row.iter().zip(&x).fold(-b, |s, (a, x)| s + a * x);
                assert!(residual.abs() <= 1e-12 * size, "{n} {kl} {ku} {residual}");
            }
        }
    }
}

fn diagonal<T: Float>() {
    let d = [T::TWO, -T::HALF, T::from_f64(3.0)];
    let rhs = [T::ONE, T::from_f64(5.0), T::from_f64(7.0)];
    let (mut ab, mut b, mut pivots) = (d, rhs, [9; 3]);
    band_lu_factor(&mut ab, 3, 0, 0, &mut pivots).unwrap();
    band_lu_solve(&ab, 3, 0, 0, &pivots, &mut b).unwrap();
    assert_eq!(pivots, [0, 1, 2]);
    for ((x, d), r) in b.iter().zip(d).zip(rhs) {
        assert_eq!(*x, r / d);
    }
}

#[test]
fn diagonal_is_a_divide() {
    diagonal::<f64>();
    diagonal::<f32>();
}

#[test]
fn singular_column() {
    let mut ab = [1.0_f64, 0.0, 2.0];
    assert_eq!(
        band_lu_factor(&mut ab, 3, 0, 0, &mut [0; 3]),
        Err(Error::SingularMatrix { column: 1 })
    );
}

#[test]
fn length_of_the_storage() {
    assert_eq!(band_len(5, 2, 1), 30);
    assert_eq!(band_len(0, 2, 1), 0);
    assert_eq!(band_len(usize::MAX, 1, 1), usize::MAX);
    assert_eq!(band_len(2, usize::MAX, 0), usize::MAX);
}

#[test]
fn input_errors() {
    let mut ab = [1.0_f64; 8];
    let name = |r: Result<(), Error<f64>>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    let mut b = [1.0_f64; 2];
    assert_eq!(name(band_lu_factor(&mut ab, 0, 1, 1, &mut [])), "n");
    assert_eq!(name(band_lu_solve(&ab, 0, 1, 1, &[], &mut b)), "n");
    assert_eq!(
        name(band_lu_factor(&mut ab[..7], 2, 1, 1, &mut [0; 2])),
        "ab"
    );
    assert_eq!(
        name(band_lu_solve(&ab[..7], 2, 1, 1, &[0, 1], &mut b)),
        "ab"
    );
    assert_eq!(
        name(band_lu_factor(&mut ab, 2, usize::MAX, 0, &mut [0; 2])),
        "ab"
    );
    assert_eq!(name(band_lu_factor(&mut ab, 2, 1, 1, &mut [0])), "pivots");
    assert_eq!(name(band_lu_solve(&ab, 2, 1, 1, &[0], &mut b)), "pivots");
    assert_eq!(name(band_lu_solve(&ab, 2, 1, 1, &[0, 0], &mut b)), "pivots");
    assert_eq!(name(band_lu_solve(&ab, 2, 0, 1, &[1, 1], &mut b)), "pivots");
    assert_eq!(name(band_lu_solve(&ab, 2, 1, 1, &[0, 1], &mut b[..1])), "b");
    assert_eq!(b.map(f64::to_bits), [1.0_f64; 2].map(f64::to_bits));
}
