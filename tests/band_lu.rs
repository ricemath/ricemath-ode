//! Replay, residual, dense comparison and input tests of the banded LU factor and solve.
use ricemath_ode::linalg::{band_len, band_lu_factor, band_lu_solve, lu_factor, lu_solve};
use ricemath_ode::{Error, Float};

/// Replays a data file (columns in its header; a singular row has the pivot column in `i`)
/// and returns the numbers of value rows and error rows.
fn replay<T: Float>(data: &str) -> (usize, usize) {
    let (mut rows, mut error_rows) = (0, 0);
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!((f.len(), f[0], f[1]), (12, "band_lu_solve", "-"), "{line}");
        let [n, kl, ku, i] = [3, 4, 5, 8].map(|c| f[c].parse::<usize>().unwrap());
        let value = |v: &str| T::from_f64(v.parse().unwrap());
        let [mut a, rhs] = [6, 7].map(|c| f[c].split(',').map(value).collect::<Vec<T>>());
        // LAPACK band storage of the dense matrix; the unused and fill entries hold NaN.
        let width = 2 * kl + ku + 1;
        let mut ab = vec![T::from_f64(f64::NAN); band_len(n, kl, ku)];
        for r in 0..n {
            for c in r.saturating_sub(kl)..n.min(r + ku + 1) {
                ab[(kl + ku + r - c) + c * width] = a[r * n + c];
            }
        }
        let mut pivots = vec![0; n];
        let factored = band_lu_factor(&mut ab, n, kl, ku, &mut pivots);
        if f[9] == "SingularMatrix" {
            assert_eq!(factored, Err(Error::SingularMatrix { column: i }), "{line}");
            error_rows += 1;
            continue;
        }
        factored.unwrap();
        let (mut x, mut y, mut p) = (rhs.clone(), rhs.clone(), vec![0; n]);
        band_lu_solve(&ab, n, kl, ku, &pivots, &mut x).unwrap();
        let [o, k, scale] = [9, 10, 11].map(|c| f[c].parse::<f64>().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        let got = x[i].to_f64();
        assert!((got - o).abs() <= bound, "{line}: {got}");
        // Route P: a small residual of A x = b, and the value of the dense solver.
        for (row, b) in a.chunks_exact(n).zip(&rhs) {
            let terms = row.iter().zip(&x).map(|(a, x)| a.to_f64() * x.to_f64());
            let (sum, size) = terms.fold((0.0, 0.0), |(s, m), t| (s + t, m + t.abs()));
            let limit = 64.0 * T::EPSILON.to_f64() * (size + b.to_f64().abs());
            assert!((sum - b.to_f64()).abs() <= limit, "{line}: residual");
        }
        lu_factor(&mut a, n, &mut p).unwrap();
        lu_solve(&a, n, &p, &mut y).unwrap();
        assert!((got - y[i].to_f64()).abs() <= bound, "{line}: dense");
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

/// `kl = ku = 0` is a diagonal divide, and `kl >= n` works.
#[test]
fn diagonal_and_wide_bands() {
    let (mut ab, mut b, mut pivots) = ([2.0_f64, -0.5, 3.0], [1.0, 5.0, 7.0], [9; 3]);
    band_lu_factor(&mut ab, 3, 0, 0, &mut pivots).unwrap();
    band_lu_solve(&ab, 3, 0, 0, &pivots, &mut b).unwrap();
    assert_eq!(pivots, [0, 1, 2]);
    let want = [1.0_f64 / 2.0, 5.0 / -0.5, 7.0 / 3.0];
    assert_eq!(b.map(f64::to_bits), want.map(f64::to_bits));
    // [[0, 1], [2, 3]] with kl = ku = 9: 28 entries for each column, the diagonal at 18.
    let (mut ab, mut b, mut pivots) = ([0.0_f64; 56], [1.0, 5.0], [0; 2]);
    (ab[19], ab[45], ab[46]) = (2.0, 1.0, 3.0);
    band_lu_factor(&mut ab, 2, 9, 9, &mut pivots).unwrap();
    band_lu_solve(&ab, 2, 9, 9, &pivots, &mut b).unwrap();
    assert_eq!(b.map(f64::to_bits), [1.0_f64; 2].map(f64::to_bits));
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

#[test]
fn zero_diagonal_names_first_zero_column_f32_f64() {
    fn run<T: Float>() {
        let (o, z) = (T::ONE, T::ZERO);
        // n = 3, kl = 0, ku = 0: one entry per column.
        let mut b = [o, o, o];
        assert_eq!(
            band_lu_solve(&[z, o, z], 3, 0, 0, &[0, 1, 2], &mut b),
            Err(Error::SingularMatrix { column: 0 })
        );
        assert_eq!(
            band_lu_solve(&[o, o, z], 3, 0, 0, &[0, 1, 2], &mut b),
            Err(Error::SingularMatrix { column: 2 })
        );
        assert_eq!(b, [o, o, o]);
        assert!(matches!(
            band_lu_solve(&[o, o, z], 3, 0, 0, &[0, 1, 3], &mut b),
            Err(Error::InvalidInput { name: "pivots", .. })
        ));
        assert!(matches!(
            band_lu_solve(&[o, o, z], 3, 0, 0, &[0, 1, 2], &mut b[..2]),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
    run::<f64>();
    run::<f32>();
}
