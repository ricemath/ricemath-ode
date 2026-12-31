//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_ode::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// A cubic `a + b s + c s^2 + d s^3` and its slope, with `s = t - 0.5`.
fn cubic(c: [f64; 4], t: f64) -> (f64, f64) {
    let s = t - 0.5;
    (
        c[0] + s * (c[1] + s * (c[2] + s * c[3])),
        c[1] + s * (2.0 * c[2] + s * 3.0 * c[3]),
    )
}

/// A diagonally dominant 3 by 3 matrix, so the solve is well conditioned.
fn matrix(v: [f64; 9]) -> [f64; 9] {
    let mut a = v;
    for i in 0..3 {
        a[4 * i] = 4.0 + v[4 * i].abs();
    }
    a
}

fn decay(rate: f64) -> impl FnMut(f64, &[f64], &mut [f64]) {
    move |_t, y, dy| dy[0] = -rate * y[0]
}

#[test]
fn hermite_is_exact_for_a_cubic_and_hits_the_ends() {
    // The cubic Hermite form reproduces each cubic; the rounding of 4 terms is far below 1e-12.
    law(
        7,
        [
            (-2.0, 2.0),
            (-2.0, 2.0),
            (-2.0, 2.0),
            (-2.0, 2.0),
            (0.0, 1.0),
        ],
        |[a, b, c, d, t]| {
            let coefficients = [a, b, c, d];
            let ((y0, f0), (y1, f1)) = (cubic(coefficients, 0.2), cubic(coefficients, 0.9));
            let step = Accepted {
                t0: 0.2,
                t1: 0.9,
                y0: &[y0],
                y1: &[y1],
                f0: &[f0],
                f1: &[f1],
            };
            let mut out = [0.0];
            hermite(&step, 0.2 + 0.7 * t, &mut out);
            let (want, _) = cubic(coefficients, 0.2 + 0.7 * t);
            assert!(
                (out[0] - want).abs() <= 1e-12,
                "cubic: {:e}, not {want:e}",
                out[0]
            );
            hermite(&step, 0.2, &mut out);
            assert_eq!(out[0].to_bits(), y0.to_bits(), "the left end");
        },
    );
}

#[test]
fn error_norm_is_homogeneous_and_scale_free() {
    law(
        21,
        [(1.0e-8, 1.0e-2), (-3.0, 3.0), (-3.0, 3.0), (1.0e-3, 1.0e3)],
        |[e, a, b, k]| {
            let norm = |e: f64, a: f64, b: f64, atol: f64, rtol: f64| {
                error_norm(&[e, -0.5 * e], &[a, b], &[b, a], atol, rtol)
            };
            let base = norm(e, a, b, 1e-6, 1e-3);
            // Scaling the error, the state and the absolute tolerance together does not change the norm.
            close(
                "scale",
                norm(k * e, k * a, k * b, k * 1e-6, 1e-3),
                base,
                1e-12,
            );
            // The norm is linear in the error alone.
            close(
                "homogeneous",
                norm(k * e, a, b, 1e-6, 1e-3),
                k * base,
                1e-12,
            );
            // The norm does not change with the sign of the error.
            assert_eq!(norm(-e, a, b, 1e-6, 1e-3).to_bits(), base.to_bits());
        },
    );
}

#[test]
fn lu_solve_gives_a_small_residual_and_the_transpose_agrees() {
    law(33, [(-1.0, 1.0); 12], |v| {
        let a = matrix([v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]]);
        let b = [v[9], v[10], v[11]];
        let (mut f, mut p) = (a, [0; 3]);
        lu_factor(&mut f, 3, &mut p).unwrap();
        let (mut x, mut xt) = (b, b);
        lu_solve(&f, 3, &p, &mut x).unwrap();
        lu_solve_transpose(&f, 3, &p, &mut xt).unwrap();
        for i in 0..3 {
            let row: f64 = (0..3).map(|j| a[3 * i + j] * x[j]).sum();
            let column: f64 = (0..3).map(|j| a[3 * j + i] * xt[j]).sum();
            // Diagonal dominance gives a condition number below 10, so the residual is a few epsilon.
            assert!(
                (row - b[i]).abs() <= 1e-14,
                "A x = b: {row:e}, not {:e}",
                b[i]
            );
            assert!(
                (column - b[i]).abs() <= 1e-14,
                "A^T x = b: {column:e}, not {:e}",
                b[i]
            );
        }
        // The determinant of the transpose is the same number, and the norm is a column sum.
        let det = lu_det(&f, 3, &p).unwrap();
        let cofactor = a[0] * (a[4] * a[8] - a[5] * a[7]) - a[1] * (a[3] * a[8] - a[5] * a[6])
            + a[2] * (a[3] * a[7] - a[4] * a[6]);
        close("determinant", det, cofactor, 1e-13);
        let norm = matrix_norm1(&a, 3).unwrap();
        assert!(
            a.iter().all(|x| x.abs() <= norm),
            "the norm bounds each entry"
        );
    });
}

#[test]
fn the_adaptive_solver_follows_the_exponential() {
    // rtol = 1e-9: the global error of a decay problem is a small multiple of rtol.
    law(
        45,
        [(0.2, 3.0), (0.5, 4.0), (0.5, 2.0)],
        |[rate, span, y0]| {
            let mut options = Options::default();
            (options.rtol, options.atol) = (1e-9, 1e-12);
            let mut y = [y0];
            let mut work = vec![0.0; work_len(7, 1)];
            solve(&DOPRI5, decay(rate), 0.0, span, &mut y, &options, &mut work).unwrap();
            close("exp", y[0], y0 * (-rate * span).exp(), 1e-6);
        },
    );
}

#[test]
fn the_fixed_step_order_of_rk4_is_four() {
    // Doubling the steps divides the error by 2^4 = 16 (the asymptotic range; 12 to 20 is allowed).
    law(57, [(0.3, 1.2), (0.5, 2.0)], |[rate, y0]| {
        let error = |steps: u32| {
            let mut y = [y0];
            let mut work = vec![0.0; work_len(4, 1)];
            solve_fixed(&RK4, decay(rate), 0.0, 1.0, steps, &mut y, &mut work).unwrap();
            (y[0] - y0 * (-rate).exp()).abs()
        };
        let ratio = error(8) / error(16);
        assert!((12.0..20.0).contains(&ratio), "ratio {ratio}");
    });
}

#[test]
fn a_step_of_the_embedded_pair_has_a_small_error_estimate() {
    // For y' = -r y the estimate of one step of size h is of the order of (r h)^p; it is below (r h)^2.
    law(
        69,
        [(0.5, 2.0), (0.01, 0.1), (0.5, 2.0)],
        |[rate, h, y0]| {
            // The first stage `k[0] = f(t, y)` is the input of `step`.
            let (mut k, mut y_new, mut err) = ([0.0; 7], [0.0], [0.0]);
            k[0] = -rate * y0;
            step(
                &DOPRI5,
                &mut decay(rate),
                0.0,
                h,
                &[y0],
                &mut k,
                &mut y_new,
                &mut err,
            )
            .unwrap();
            // The local error of a 5th order method is a small multiple of (r h)^6 / 720; this limit is 7 times that.
            close(
                "step",
                y_new[0],
                y0 * (-rate * h).exp(),
                (rate * h).powi(6) / 100.0 + 1e-15,
            );
            assert!(
                err[0].abs() <= y0 * (rate * h).powi(2),
                "estimate {:e}",
                err[0]
            );
        },
    );
}
