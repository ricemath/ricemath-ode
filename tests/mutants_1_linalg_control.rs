//! Boundary and exact arithmetic regressions for the first mutation group.
mod common;

use ricemath_ode::event::{EventOptions, solve_event_dir};
use ricemath_ode::linalg::{band_lu_det, band_lu_factor, lu_factor, lu_rcond1};
use ricemath_ode::rosenbrock23::{fd_jacobian, rosenbrock23};
use ricemath_ode::{BS23, Options, initial_step, solve_with, work_len};

#[test]
fn initial_probe_thresholds_and_direction() {
    let mut options = Options::<f64>::default();
    options.atol = 1.0;
    options.rtol = 0.0;
    // Equality belongs to the ordinary probe branch; each small input selects the fallback.
    for (y, f0, probe) in [
        (1e-5, 1e-5, 0.01),
        (1e-5, 1.0, 1e-7),
        (1e-6, 1.0, 1e-6),
        (1.0, 1e-5, 1000.0),
        (1.0, 1e-6, 1e-6),
    ] {
        for direction in [-1.0_f64, 1.0] {
            let mut calls = 0;
            let mut f = |t: f64, state: &[f64], out: &mut [f64]| {
                calls += 1;
                assert!((t - direction * probe).abs() <= 2.0 * f64::EPSILON * probe);
                assert_eq!(state[0].to_bits(), (y + direction * probe * f0).to_bits());
                out.fill(f0);
            };
            initial_step(
                &mut f,
                0.0,
                direction * 2000.0,
                &[y],
                &[f0],
                2,
                &options,
                &mut [0.0; 2],
            )
            .unwrap();
            assert_eq!(calls, 1);
        }
    }
    let mut probe = |t: f64, _: &[f64], out: &mut [f64]| {
        assert_eq!(t.to_bits(), 1.25_f64.to_bits());
        out.fill(1.0);
    };
    initial_step(
        &mut probe,
        1.0,
        1.25,
        &[100.0],
        &[1.0],
        2,
        &options,
        &mut [0.0; 2],
    )
    .unwrap();
}

#[test]
fn initial_curvature_and_exact_order_zero_step() {
    let mut options = Options::<f64>::default();
    options.atol = 1.0;
    options.rtol = 0.0;
    // y = 1 + 2^29 t^2 has zero initial slope and curvature 2^30.
    let h = initial_step(
        &mut |t: f64, _: &[f64], out: &mut [f64]| out.fill(1_073_741_824.0 * t),
        0.0,
        1.0,
        &[1.0],
        &[0.0],
        0,
        &options,
        &mut [0.0; 2],
    )
    .unwrap();
    assert!((h - 0.01 / 1_073_741_824.0).abs() <= f64::EPSILON * h);
    let h = initial_step(
        &mut |_: f64, _: &[f64], out: &mut [f64]| out.fill(2.0),
        0.0,
        1.0,
        &[1.0],
        &[2.0],
        0,
        &options,
        &mut [0.0; 2],
    )
    .unwrap();
    assert_eq!(h.to_bits(), 0.005_f64.to_bits());
}

#[test]
fn band_last_column_ties_and_pivot_limit() {
    let mut one = [2.0_f64];
    let mut p = [9];
    band_lu_factor(&mut one, 1, 0, 0, &mut p).unwrap();
    assert_eq!(p, [0]);
    // Equal absolute candidates must keep the first pivot of [[2, 0], [-2, 1]].
    let mut ab = [0.0_f64, 0.0, 2.0, -2.0, 0.0, 0.0, 1.0, 1000.0];
    let mut pivots = [9; 2];
    band_lu_factor(&mut ab, 2, 1, 1, &mut pivots).unwrap();
    assert_eq!(pivots, [0, 1]);
    assert_eq!(
        band_lu_det(&ab, 2, 1, 1, &pivots).unwrap().to_bits(),
        2.0_f64.to_bits()
    );
    assert!(matches!(
        band_lu_det(&ab, 2, 1, 1, &[0, 2]),
        Err(ricemath_ode::Error::InvalidInput { name: "pivots", .. })
    ));
}

#[test]
fn condition_estimate_preserves_first_maximum() {
    let mut matrix = [1.0_f64, 0.0, 0.0, 1.0];
    let mut pivots = [0; 2];
    lu_factor(&mut matrix, 2, &mut pivots).unwrap();
    let mut work = [0.0; 4];
    let r = lu_rcond1(&matrix, 2, &pivots, 1.0, &mut work).unwrap();
    assert_eq!(r.to_bits(), 1.0_f64.to_bits());
    assert_eq!(
        work.map(f64::to_bits),
        [1.0_f64, 0.0, 1.0, 1.0].map(f64::to_bits)
    );
}

#[test]
fn finite_difference_callbacks_use_forward_representable_points() {
    let mut seen = Vec::new();
    let mut f = |t: f64, y: &[f64], out: &mut [f64]| {
        seen.push((t, y[0]));
        out[0] = t * t + y[0] * y[0];
    };
    let (mut jy, mut jt) = ([0.0], [0.0]);
    fd_jacobian(
        &mut f,
        4.0,
        &[2.0],
        &[20.0],
        &mut jy,
        &mut jt,
        &mut [0.0; 2],
    )
    .unwrap();
    let delta = 1.0 / 67_108_864.0;
    assert_eq!(
        seen,
        vec![(4.0, 2.0 + 2.0 * delta), (4.0 + 4.0 * delta, 2.0)]
    );
    assert!((jy[0] - 4.0).abs() < 1e-6);
    assert!((jt[0] - 8.0).abs() < 1e-6);
}

#[test]
fn automatic_start_counts_actual_evaluations() {
    let mut calls = 0;
    let mut y = [0.0_f64];
    let stats = solve_with(
        &BS23,
        |_, _, out| {
            calls += 1;
            out.fill(1.0);
        },
        0.0,
        0.001,
        &mut y,
        &Options::default(),
        &mut [0.0; work_len(4, 1)],
        |_| false,
    )
    .unwrap();
    assert_eq!(stats.evaluations, calls);
    assert_eq!(stats.evaluations, 2 + 3 * stats.steps);
    assert!((y[0] - 0.001).abs() < 1e-18);
    let mut y = [0.0_f64];
    let mut options = Options::default();
    options.first_step = 0.25;
    options.max_step = 0.25;
    let stats = rosenbrock23(
        |_, _, out| out.fill(1.0),
        |_, _, jy, jt| {
            jy.fill(0.0);
            jt.fill(0.0);
        },
        1.0,
        0.0,
        &mut y,
        &options,
        &mut [0.0; 10],
        &mut [0],
    )
    .unwrap();
    assert_eq!((stats.steps, stats.accepted, stats.rejected), (4, 4, 0));
    assert!((y[0] + 1.0).abs() < 1e-14);
}

#[test]
fn direction_filter_ignores_initial_zero() {
    for direction in [-1, 1] {
        let mut options = Options::default();
        options.first_step = 1.0;
        let mut g_calls = 0;
        let result = solve_event_dir(
            &BS23,
            |_, _, out| out.fill(0.0),
            |t: f64, _| {
                g_calls += 1;
                f64::from(direction) * t
            },
            0.0,
            1.0,
            &mut [1.0],
            &EventOptions::new(&options).with_direction(direction),
            &mut [0.0; work_len(4, 1) + 1],
        )
        .unwrap();
        assert!(!result.found);
        assert_eq!(g_calls, 2);
    }
}

#[test]
fn inherited_norm_fixture_routes() {
    common::replay::<f64, _>("error_norm", "-", |c| {
        let v = c.list::<f64>();
        let options = c.options::<f64>();
        Ok(common::Outcome {
            values: vec![ricemath_ode::error_norm(
                &v[0..2],
                &v[2..4],
                &v[4..6],
                options.atol,
                options.rtol,
            )],
            steps: None,
        })
    });
}

#[test]
fn condition_estimate_needs_three_rounds() {
    // The inverse has columns (1/3,1/18,1/6), (0,-1/3,0), (-1/3,1/9,-2/3).
    // Its largest column sum is 10/9; A has norm 6, hence reciprocal condition 3/20.
    let mut matrix = [4.0_f64, 0.0, -2.0, 1.0, -3.0, -1.0, 1.0, 0.0, -2.0];
    let mut pivots = [0; 3];
    lu_factor(&mut matrix, 3, &mut pivots).unwrap();
    let mut work = [0.0; 6];
    let r = lu_rcond1(&matrix, 3, &pivots, 6.0, &mut work).unwrap();
    assert!((r - 3.0 / 20.0).abs() < 1e-15);
    // Final solves select the third inverse column and its signed transpose solve.
    let exact = [
        -1.0 / 3.0,
        1.0 / 9.0,
        -2.0 / 3.0,
        -4.0 / 9.0,
        -1.0 / 3.0,
        10.0 / 9.0,
    ];
    for (actual, expected) in work.into_iter().zip(exact) {
        assert!((actual - expected).abs() < 1e-15);
    }
}

#[test]
fn condition_stop_keeps_the_selected_column_on_tie() {
    // Inverse columns are (-2/3,-1/3) and (0,1); the first transpose solve
    // selects column two, whose next transpose solve ties at (-1,1).
    let mut matrix = [-1.5_f64, 0.0, -0.5, 1.0];
    let mut pivots = [0; 2];
    lu_factor(&mut matrix, 2, &mut pivots).unwrap();
    let mut work = [0.0; 4];
    let r = lu_rcond1(&matrix, 2, &pivots, 2.0, &mut work).unwrap();
    assert_eq!(r.to_bits(), 0.5_f64.to_bits());
    for (actual, expected) in work.into_iter().zip([0.0, 1.0, -1.0, 1.0]) {
        assert!((actual - expected).abs() < 1e-15);
    }
}

#[test]
fn condition_estimate_overflow_still_completes_a_basis_solve() {
    // Overflow is documented for unscaled arithmetic; a basis solve still has
    // an exactly zero second component, unlike an overflowing uniform solve.
    let mut work = [0.0_f64; 4];
    let r = lu_rcond1(&[1e-310, 0.0, 0.0, 1e-310], 2, &[0, 1], 1.0, &mut work).unwrap();
    assert_eq!(r.to_bits(), 0.0_f64.to_bits());
    assert!(work[0].is_infinite() && work[0].is_sign_positive());
    assert_eq!(work[1].to_bits(), 0.0_f64.to_bits());
}

#[test]
fn condition_uniform_probe_selects_the_exact_inverse_column() {
    // For A / 1e-308 = [[0,0,-4],[-3,-1,0],[2,-3,3]], the selected
    // inverse column is (-3/11,-2/11,0) * 1e308, with norm 5e308/11.
    let mut matrix = [
        0.0_f64, 0.0, -4e-308, -3e-308, -1e-308, 0.0, 2e-308, -3e-308, 3e-308,
    ];
    let mut pivots = [0; 3];
    lu_factor(&mut matrix, 3, &mut pivots).unwrap();
    let mut work = [0.0; 6];
    let r = lu_rcond1(&matrix, 3, &pivots, 7e-308, &mut work).unwrap();
    assert!((r - 11.0 / 35.0).abs() < 1e-15);
}
