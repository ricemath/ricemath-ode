//! Dense output with derivatives: slope of the cubic Hermite form against closed forms and `solve_dense`.
mod common;

use common::{Case, Outcome};
use ricemath_ode::dense::{solve_dense, solve_dense_deriv};
use ricemath_ode::dopri5::DOPRI5;
use ricemath_ode::{BS23, Error, Float, Options, Tableau, work_len};

fn decay<T: Float>(_: T, y: &[T], dy: &mut [T]) {
    for (d, v) in dy.iter_mut().zip(y) {
        *d = -*v;
    }
}

/// Route O: the closed form `y = y0 exp(-t)` and `y' = -y` at each output time, both directions.
fn closed_form<T: Float, const S: usize>(tab: &Tableau<S>, sign: T, tol: f64) {
    let times = [
        T::ZERO,
        sign * T::from_f64(0.3),
        sign,
        sign * T::from_f64(2.5),
    ];
    let mut y = [T::ONE, T::TWO];
    let mut out = [T::ZERO; 16];
    let mut work = vec![T::ZERO; work_len(S, 2)];
    let mut options = Options::default();
    options.rtol = T::from_f64(tol);
    options.atol = T::from_f64(tol * 1e-2);
    solve_dense_deriv(
        tab,
        decay,
        T::ZERO,
        &mut y,
        &times,
        &mut out,
        &options,
        &mut work,
    )
    .unwrap();
    for (j, t) in times.iter().enumerate() {
        for (i, start) in [T::ONE, T::TWO].iter().enumerate() {
            let exact = *start * (-*t).exp();
            let (value, slope) = (out[j * 4 + i], out[j * 4 + 2 + i]);
            assert!((value - exact).abs().to_f64() < 1e3 * tol);
            assert!(
                (slope + exact).abs().to_f64() < 1e4 * tol,
                "S={S} t={} got {} want {}",
                t.to_f64(),
                slope.to_f64(),
                -exact.to_f64()
            );
        }
    }
}

#[test]
fn derivative_matches_closed_form() {
    for sign in [1.0_f64, -1.0] {
        closed_form::<f64, 7>(&DOPRI5, sign, 1e-8);
        closed_form::<f64, 4>(&BS23, sign, 1e-8);
        closed_form::<f32, 7>(&DOPRI5, f32::from_f64(sign), 1e-5);
    }
}

/// Route P: the slope error is `O(h^3)`, so a smaller tolerance gives a smaller slope error.
#[test]
fn slope_error_shrinks_with_tolerance() {
    let error = |tol: f64| {
        let mut y = [1.0_f64];
        let mut out = [0.0; 6];
        let mut work = [0.0; work_len(7, 1)];
        let mut options = Options::default();
        options.rtol = tol;
        options.atol = tol * 1e-2;
        let times = [0.37, 0.9, 1.6];
        solve_dense_deriv(
            &DOPRI5, decay, 0.0, &mut y, &times, &mut out, &options, &mut work,
        )
        .unwrap();
        let slopes = out.chunks_exact(2).map(|c| c[1]);
        times
            .iter()
            .zip(slopes)
            .map(|(t, d)| (d + (-t).exp()).abs())
            .fold(0.0, f64::max)
    };
    assert!(error(1e-10) < 0.1 * error(1e-6));
}

/// Route P: a cubic solution is reproduced exactly, so `y'` is `3 t^2` between steps too.
#[test]
fn cubic_slope_is_exact() {
    let rhs = |t: f64, _: &[f64], dy: &mut [f64]| dy[0] = 3.0 * t * t;
    let times = [0.1, 0.35, 0.5, 0.77, 1.0];
    let mut y = [0.0];
    let mut out = [0.0; 10];
    let mut work = [0.0; work_len(4, 1)];
    let options = Options::default();
    let stats = solve_dense_deriv(
        &BS23, rhs, 0.0, &mut y, &times, &mut out, &options, &mut work,
    )
    .unwrap();
    assert!(stats.accepted >= 1);
    for (j, t) in times.iter().enumerate() {
        assert!((out[2 * j] - t * t * t).abs() < 1e-12, "value {j}");
        assert!((out[2 * j + 1] - 3.0 * t * t).abs() < 1e-12, "slope {j}");
    }
}

/// Route P: the values equal `solve_dense` bit for bit; the last slope is `f` at the end state.
#[test]
fn values_equal_solve_dense() {
    let times = [0.0, 0.0, 0.4, 1.0, 1.0];
    let (mut y, mut z) = ([1.0_f64, 2.0], [1.0_f64, 2.0]);
    let (mut a, mut b) = ([0.0; 20], [0.0; 10]);
    let mut work = [0.0; work_len(7, 2)];
    let options = Options::default();
    let plain = solve_dense(
        &DOPRI5, decay, 0.0, &mut z, &times, &mut b, &options, &mut work,
    )
    .unwrap();
    let stats = solve_dense_deriv(
        &DOPRI5, decay, 0.0, &mut y, &times, &mut a, &options, &mut work,
    )
    .unwrap();
    for (j, row) in a.chunks_exact(4).enumerate() {
        for (x, w) in row[..2].iter().zip(&b[2 * j..2 * j + 2]) {
            assert_eq!(x.to_bits(), w.to_bits());
        }
    }
    assert_eq!(y, z);
    assert_eq!(stats.steps, plain.steps);
    assert_eq!(stats.evaluations, plain.evaluations + 2);
    assert_eq!(a[2..4], [-1.0, -2.0]);
    assert_eq!(a[6..8], [-1.0, -2.0]);
    for i in 0..2 {
        assert!((a[18 + i] + y[i]).abs() <= 16.0 * f64::EPSILON * y[i].abs());
    }
}

/// Route P: only start times need one call of `f` each and no steps.
#[test]
fn only_start_times() {
    let mut y = [3.0_f64];
    let mut out = [9.0; 4];
    let options = Options::default();
    let stats = solve_dense_deriv(
        &BS23,
        decay,
        0.0,
        &mut y,
        &[0.0, 0.0],
        &mut out,
        &options,
        &mut [],
    )
    .unwrap();
    assert_eq!((stats.steps, stats.evaluations), (0, 2));
    assert_eq!(out, [3.0, -3.0, 3.0, -3.0]);
}

/// Route P: input errors in the order of the arguments.
#[test]
fn input_errors() {
    let mut y = [1.0_f64];
    let mut work = [0.0; work_len(4, 1)];
    let mut run = |t0: f64, times: &[f64], len: usize| {
        let mut out = vec![0.0; len];
        let options = Options::default();
        solve_dense_deriv(
            &BS23, decay, t0, &mut y, times, &mut out, &options, &mut work,
        )
    };
    let name = |r: Result<_, Error<f64>>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    };
    assert_eq!(name(run(f64::NAN, &[1.0], 2)), "t0");
    assert_eq!(name(run(0.0, &[], 2)), "t_out");
    assert_eq!(name(run(0.0, &[1.0, 0.5], 4)), "t_out");
    assert_eq!(name(run(0.0, &[0.5, 1.0], 3)), "y_out");
}

/// Route O: the value part replays the `solve_dense` fixture rows of `BS23` and `DOPRI5`.
fn replay_row<T: Float, const S: usize>(
    c: &Case,
    tab: &Tableau<S>,
) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a dense row names a problem");
    let mut y = p.y0::<T>();
    let n = y.len();
    let times = c.t_out::<T>();
    let len = 2 * n * times.len() - usize::from(c.variant == "short_y_out");
    let mut out = vec![T::ZERO; len];
    let mut work = vec![T::ZERO; work_len(S, n)];
    let rhs = |t, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    solve_dense_deriv(
        tab,
        rhs,
        c.t0(),
        &mut y,
        &times,
        &mut out,
        &c.options(),
        &mut work,
    )?;
    let t = T::from_f64(c.extra.parse().expect("output time"));
    let j = times.iter().position(|v| *v == t).expect("output exists");
    Ok(Outcome {
        values: out[2 * n * j..2 * n * j + n].to_vec(),
        steps: None,
    })
}

#[test]
fn replay_values() {
    let r = common::replay::<f64, _>("solve_dense", "bs23", |c| replay_row(c, &BS23));
    assert_eq!((r.rows, r.error_rows), (309, 3));
    let r = common::replay::<f32, _>("solve_dense", "dopri5", |c| replay_row(c, &DOPRI5));
    assert_eq!((r.rows, r.error_rows), (306, 0));
}
