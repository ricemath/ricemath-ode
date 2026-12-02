//! Solution integrals from accepted cubic Hermite steps.
mod common;
use ricemath_ode::dense::solve_integral;
use ricemath_ode::{BS23, Options, Stats, solve, work_len};

#[test]
fn cubic_integral_and_stats() {
    common::replay::<f64, _>("solve", "bs23", |c| {
        let p = c.problem().unwrap();
        let mut y = p.y0();
        let mut integral = vec![0.0; y.len()];
        let mut work = vec![0.0; work_len(4, y.len())];
        let stats = solve_integral(&BS23, |t, y, dy| p.rhs(t, y, dy), c.t0(), c.t1(), &mut y, &mut integral, &c.options(), &mut work)?;
        Ok(common::Outcome { values: y, steps: Some(stats.steps) })
    });
    for end in [0.5_f64, 2.0, -1.0, 0.0] {
        let mut y = [0.0];
        let mut z = y;
        let mut integral = [99.0, 17.0];
        let mut work = [0.0; work_len(4, 1)];
        let options = Options::default();
        let rhs = |t: f64, _: &[f64], dy: &mut [f64]| dy[0] = 3.0 * t * t;
        let stats = solve_integral(&BS23, rhs, 0.0, end, &mut y, &mut integral, &options, &mut work).unwrap();
        let plain = solve(&BS23, rhs, 0.0, end, &mut z, &options, &mut work).unwrap();
        assert_eq!(stats, plain);
        assert_eq!(y, z);
        assert!((integral[0] - end.powi(4) / 4.0).abs() <= 16.0 * f64::EPSILON * end.powi(4).max(1.0));
        assert_eq!(integral[1], 17.0);
        if end == 0.0 { assert_eq!(stats, Stats::default()); }
    }
}
