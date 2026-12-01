//! Replay, residual, dense comparison and input tests of the banded LU factor and solve.
use ricemath_ode::linalg::{band_len, band_lu_factor, band_lu_solve, lu_factor, lu_solve};
use ricemath_ode::{Error, Float};

fn list<T: Float>(text: &str) -> Vec<T> {
    let value = |v: &str| T::from_f64(v.parse().unwrap());
    text.split(',').map(value).collect()
}

/// Copies a dense row-major matrix into LAPACK band storage; the fill rows hold NaN.
fn to_band<T: Float>(a: &[T], n: usize, kl: usize, ku: usize) -> Vec<T> {
    let width = 2 * kl + ku + 1;
    let mut ab = vec![T::from_f64(f64::NAN); band_len(n, kl, ku)];
    for i in 0..n {
        for j in i.saturating_sub(kl)..n.min(i + ku + 1) {
            ab[(kl + ku + i - j) + j * width] = a[i * n + j];
        }
    }
    ab
}

/// Replays a data file and returns the numbers of value rows and error rows.
///
/// Columns: function, method, name, n, kl, ku, A (dense, row by row), b, i, o, k, scale. A
/// singular row has the column of the zero pivot in `i` and `SingularMatrix` in `o`.
fn replay<T: Float>(data: &str) -> (usize, usize) {
    let (mut rows, mut error_rows) = (0, 0);
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!((f.len(), f[0], f[1]), (12, "band_lu_solve", "-"), "{line}");
        let [n, kl, ku, i] = [3, 4, 5, 8].map(|c| f[c].parse::<usize>().unwrap());
        let (mut a, mut x) = (list::<T>(f[6]), list::<T>(f[7]));
        assert_eq!((a.len(), x.len()), (n * n, n), "{line}");
        let (mut ab, mut pivots) = (to_band(&a, n, kl, ku), vec![0; n]);
        let factored = band_lu_factor(&mut ab, n, kl, ku, &mut pivots);
        if f[9] == "SingularMatrix" {
            assert_eq!(factored, Err(Error::SingularMatrix { column: i }), "{line}");
            error_rows += 1;
            continue;
        }
        factored.unwrap();
        // Route P: the dense solver gives the same value within the bound.
        let (mut y, mut p) = (x.clone(), vec![0; n]);
        band_lu_solve(&ab, n, kl, ku, &pivots, &mut x).unwrap();
        lu_factor(&mut a, n, &mut p).unwrap();
        lu_solve(&a, n, &p, &mut y).unwrap();
        let [o, k, scale] = [9, 10, 11].map(|c| f[c].parse::<f64>().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        let (got, dense) = (x[i].to_f64(), y[i].to_f64());
        assert!((got - o).abs() <= bound, "{line}: {got}");
        assert!((got - dense).abs() <= bound, "{line}: {got} {dense}");
        rows += 1;
    }
    (rows, error_rows)
}

#[test]
fn replay_data() {
    let double = replay::<f64>(include_str!("data/band_lu.tsv"));
    let single = replay::<f32>(include_str!("data/band_lu_f32.tsv"));
    assert_eq!((double, single), ((412, 2), (412, 2)));
}

/// Small diagonal entries force row swaps; `kl` and `ku` may reach past `n`.
#[test]
fn matches_dense_and_has_small_residual() {
    let bands = [(0, 0), (1, 0), (0, 1), (2, 1), (1, 3), (3, 2), (9, 9)];
    for (n, (kl, ku)) in [1, 2, 5, 13]
        .into_iter()
        .flat_map(|n| bands.map(|b| (n, b)))
    {
        let mut a = vec![0.0_f64; n * n];
        for i in 0..n {
            for j in i.saturating_sub(kl)..n.min(i + ku + 1) {
                let v = f64::from(u32::try_from((7 * i + 3 * j) % 11).unwrap()) - 5.5;
                a[i * n + j] = if i == j && kl > 0 { v / 64.0 } else { v };
            }
        }
        let rhs = vec![1.0; n];
        let (mut dense, mut y, mut p) = (a.clone(), rhs.clone(), vec![0; n]);
        let want = lu_factor(&mut dense, n, &mut p);
        let (mut ab, mut pivots) = (to_band(&a, n, kl, ku), vec![0; n]);
        assert_eq!(band_lu_factor(&mut ab, n, kl, ku, &mut pivots), want);
        if want.is_err() {
            continue;
        }
        assert_eq!(pivots, p, "{n} {kl} {ku}");
        lu_solve(&dense, n, &p, &mut y).unwrap();
        let mut x = rhs.clone();
        band_lu_solve(&ab, n, kl, ku, &pivots, &mut x).unwrap();
        let size = x.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
        for ((band, full), row) in x.iter().zip(&y).zip(a.chunks_exact(n)) {
            assert!((band - full).abs() <= 64.0 * f64::EPSILON * size);
            let residual = row.iter().zip(&x).fold(-1.0, |s, (a, x)| s + a * x);
            assert!(residual.abs() <= 1e-12 * size, "{n} {kl} {ku} {residual}");
        }
    }
}

/// `kl = ku = 0` is a diagonal divide, and a zero entry gives its column.
#[test]
fn diagonal_matrix() {
    let (mut ab, mut b, mut pivots) = ([2.0_f64, -0.5, 3.0], [1.0, 5.0, 7.0], [9; 3]);
    band_lu_factor(&mut ab, 3, 0, 0, &mut pivots).unwrap();
    band_lu_solve(&ab, 3, 0, 0, &pivots, &mut b).unwrap();
    assert_eq!(pivots, [0, 1, 2]);
    let want = [1.0_f64 / 2.0, 5.0 / -0.5, 7.0 / 3.0];
    assert_eq!(b.map(f64::to_bits), want.map(f64::to_bits));
    let singular = band_lu_factor(&mut [1.0_f64, 0.0, 2.0], 3, 0, 0, &mut pivots);
    assert_eq!(singular, Err(Error::SingularMatrix { column: 1 }));
}

#[test]
fn lengths_and_input_errors() {
    assert_eq!((band_len(5, 2, 1), band_len(0, 2, 1)), (30, 0));
    assert_eq!(band_len(usize::MAX, 1, 1), usize::MAX);
    assert_eq!(band_len(2, usize::MAX, 0), usize::MAX);
    let name = |r: Result<(), Error<f64>>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    let (mut ab, mut b, mut p) = ([1.0_f64; 8], [1.0_f64; 2], [0; 2]);
    assert_eq!(name(band_lu_factor(&mut ab, 0, 1, 1, &mut p)), "n");
    assert_eq!(name(band_lu_solve(&ab, 0, 1, 1, &p, &mut b)), "n");
    assert_eq!(name(band_lu_factor(&mut ab[..7], 2, 1, 1, &mut p)), "ab");
    assert_eq!(name(band_lu_solve(&ab[..7], 2, 1, 1, &p, &mut b)), "ab");
    let huge = band_lu_factor(&mut ab, 2, usize::MAX, 0, &mut p);
    assert_eq!(name(huge), "ab");
    let short = band_lu_factor(&mut ab, 2, 1, 1, &mut p[..1]);
    assert_eq!(name(short), "pivots");
    for (kl, pivots) in [(1, &[0][..]), (1, &[0, 0]), (0, &[1, 1])] {
        let result = band_lu_solve(&ab, 2, kl, 1, pivots, &mut b);
        assert_eq!(name(result), "pivots");
    }
    let short = band_lu_solve(&ab, 2, 1, 1, &[0, 1], &mut b[..1]);
    assert_eq!(name(short), "b");
    assert_eq!(b.map(f64::to_bits), [1.0_f64; 2].map(f64::to_bits));
}
