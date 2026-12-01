//! Dense-output fixture replays and Hermite sampling properties.
mod common;

use common::{Case, Outcome};
use ricemath_ode::dense::solve_dense;
use ricemath_ode::dopri5::DOPRI5;
use ricemath_ode::{BS23, Error, Float, Options, Tableau, solve, work_len};

fn dense_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    if c.method == "dopri5" {
        replay_row(c, &DOPRI5)
    } else {
        replay_row(c, &BS23)
    }
}

fn replay_row<T: Float, const S: usize>(
    c: &Case,
    tab: &Tableau<S>,
) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a dense row names a problem");
    let mut y = p.y0::<T>();
    let n = y.len();
    let times = c.t_out::<T>();
    let len = n * times.len() - usize::from(c.variant == "short_y_out");
    let mut out = vec![T::ZERO; len];
    let mut work = vec![T::ZERO; work_len(S, n)];
    let stats = solve_dense(
        tab,
        |t, y, dy| p.rhs(t, y, dy),
        c.t0(),
        &mut y,
        &times,
        &mut out,
        &c.options(),
        &mut work,
    )?;
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
    let t = T::from_f64(c.extra.parse().expect("output time"));
    let j = times.iter().position(|v| *v == t).expect("output exists");
    Ok(Outcome {
        values: out[j * n..(j + 1) * n].to_vec(),
        steps: None,
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("solve_dense", "bs23", dense_row);
    assert_eq!((r.rows, r.error_rows), (309, 3));
    let r = common::replay::<f64, _>("solve_dense", "dopri5", dense_row);
    assert_eq!((r.rows, r.error_rows), (306, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("solve_dense", "bs23", dense_row);
    assert_eq!((r.rows, r.error_rows), (309, 3));
    let r = common::replay::<f32, _>("solve_dense", "dopri5", dense_row);
    assert_eq!((r.rows, r.error_rows), (306, 0));
}

fn decay<T: Float>(_: T, y: &[T], dy: &mut [T]) {
    for (d, v) in dy.iter_mut().zip(y) {
        *d = -*v;
    }
}

/// Route P: repeated endpoints, multiple outputs per step, both directions and precisions.
fn sampling<T: Float, const S: usize>(tab: &Tableau<S>, backward: bool) {
    let sign = if backward { -T::ONE } else { T::ONE };
    let times = [T::ZERO, T::ZERO, sign / T::TWO, sign, sign];
    let initial = [T::ONE, T::TWO];
    let mut y = initial;
    let mut end = initial;
    let mut work = vec![T::ZERO; work_len(S, 2)];
    let mut out = [T::ZERO; 12];
    let mut options = Options::default();
    options.rtol = T::from_f64(1e-5);
    options.atol = T::from_f64(1e-7);
    let stats = solve_dense(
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
    let direct = solve(tab, decay, T::ZERO, sign, &mut end, &options, &mut work).unwrap();
    assert_eq!(stats, direct);
    for (j, t) in times.iter().enumerate() {
        for (i, start) in initial.iter().enumerate() {
            let value = out[j * 2 + i];
            if *t == T::ZERO {
                assert_eq!(value.to_f64().to_bits(), start.to_f64().to_bits());
            }
            if *t == sign {
                assert_eq!(value.to_f64().to_bits(), end[i].to_f64().to_bits());
            }
            let exact = *start * (-*t).exp();
            assert!((value - exact).abs() < T::from_f64(1e-3));
        }
    }
    for (value, expected) in y.iter().zip(end) {
        assert_eq!(value.to_f64().to_bits(), expected.to_f64().to_bits());
    }
    assert!(out[10..].iter().all(|v| *v == T::ZERO));
}

#[test]
fn samples_and_endpoints() {
    for backward in [false, true] {
        sampling::<f64, 4>(&BS23, backward);
        sampling::<f32, 4>(&BS23, backward);
        sampling::<f64, 7>(&DOPRI5, backward);
        sampling::<f32, 7>(&DOPRI5, backward);
    }
}

/// Route P: no integration is needed when all output times equal the start.
#[test]
fn only_start_times() {
    let mut y = [-0.0_f64, 2.0];
    let mut out = [1.0; 4];
    let stats = solve_dense(
        &BS23,
        |_, _, _| panic!("no derivative call at zero duration"),
        1.0,
        &mut y,
        &[1.0, 1.0],
        &mut out,
        &Options::default(),
        &mut [],
    )
    .unwrap();
    assert_eq!(stats, ricemath_ode::Stats::default());
    assert_eq!(
        out.map(f64::to_bits),
        [-0.0_f64, 2.0, -0.0, 2.0].map(f64::to_bits)
    );
}

/// Route P: invalid inputs report the first argument that fails.
#[test]
fn input_validation() {
    for times in [
        vec![],
        vec![0.5, 0.25],
        vec![-0.5, -0.25],
        vec![0.5, 0.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
    ] {
        let result = solve_dense(
            &BS23,
            decay,
            0.0,
            &mut [1.0],
            &times,
            &mut [0.0; 2],
            &Options::default(),
            &mut [],
        );
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "t_out", .. })
        ));
    }
    for (t0, initial, times, len, name) in [
        (f64::NAN, vec![], vec![], 0, "t0"),
        (0.0, vec![], vec![], 0, "y"),
        (0.0, vec![f64::NAN], vec![], 0, "y"),
        (0.0, vec![1.0], vec![1.0], 0, "y_out"),
        (0.0, vec![1.0], vec![1.0], 1, "work"),
    ] {
        let result = solve_dense(
            &BS23,
            decay,
            t0,
            &mut initial.clone(),
            &times,
            &mut vec![0.0; len],
            &Options::default(),
            &mut [],
        );
        assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
}
