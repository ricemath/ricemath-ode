//! Solution integrals from accepted cubic Hermite steps.
mod common;
use ricemath_ode::dense::solve_integral;
use ricemath_ode::{BS23, Options, Stats, solve, work_len};

#[test]
fn cubic_integral_and_stats() {
    common::replay::<f64, _>("solve_with", "bs23", |c| {
        let p = c.problem().unwrap();
        let mut y = p.y0();
        let mut integral = vec![0.0; y.len()];
        let mut work = vec![0.0; work_len(4, y.len())];
        let stats = solve_integral(
            &BS23,
            |t, y, dy| p.rhs(t, y, dy),
            c.t0(),
            c.t1(),
            &mut y,
            &mut integral,
            &c.options(),
            &mut work,
        )?;
        Ok(common::Outcome {
            values: y,
            steps: Some(stats.steps),
        })
    });
    for end in [0.5_f64, 2.0, -1.0, 0.0] {
        let mut y = [0.0];
        let mut z = y;
        let mut integral = [99.0, 17.0];
        let mut work = [0.0; work_len(4, 1)];
        let options = Options::default();
        let rhs = |t: f64, _: &[f64], dy: &mut [f64]| dy[0] = 3.0 * t * t;
        let stats = solve_integral(
            &BS23,
            rhs,
            0.0,
            end,
            &mut y,
            &mut integral,
            &options,
            &mut work,
        )
        .unwrap();
        let plain = solve(&BS23, rhs, 0.0, end, &mut z, &options, &mut work).unwrap();
        assert_eq!(stats, plain);
        assert_eq!(y, z);
        assert!(
            (integral[0] - end.powi(4) / 4.0).abs() <= 16.0 * f64::EPSILON * end.powi(4).max(1.0)
        );
        assert_eq!(integral[1], 17.0);
        if end == 0.0 {
            assert_eq!(stats, Stats::default());
        }
    }
}

fn rhs<T: ricemath_ode::Float>(problem: &str, t: T, y: &[T], dy: &mut [T]) {
    match problem {
        "decay" => dy[0] = -y[0],
        "oscillator" => {
            dy[0] = y[1];
            dy[1] = -y[0];
        }
        "cubic" => dy[0] = T::from_f64(3.0) * t * t,
        _ => dy[0] = y[0] * (T::ONE - y[0]),
    }
}
fn records(text: &str) -> Vec<Vec<&str>> {
    let mut records = Vec::new();
    for line in text.lines().filter(|l| l.starts_with("solve_integral\t")) {
        let columns: Vec<_> = line
            .split('\t')
            .map(|v| v.split(';').collect::<Vec<_>>())
            .collect();
        for i in 0..columns[3].len() {
            records.push(
                columns
                    .iter()
                    .enumerate()
                    .map(|(j, v)| v[if j < 3 { 0 } else { i }])
                    .collect::<Vec<_>>(),
            );
        }
    }
    records
}
fn replay<T: ricemath_ode::Float, const S: usize>(
    text: &str,
    tab: &ricemath_ode::Tableau<S>,
    method: &str,
) {
    let mut count = 0;
    let records = records(text);
    for c in records {
        let line = c.join("\t");
        if c[1] != method {
            continue;
        }
        let num = |i: usize| T::from_f64(c[i].parse().unwrap());
        let mut y = match c[2] {
            "oscillator" => vec![T::ONE, T::ZERO],
            "cubic" => vec![T::ZERO],
            "logistic" => vec![T::from_f64(0.1)],
            _ => vec![T::ONE],
        };
        let mut integral = vec![T::ZERO; y.len()];
        let mut work = vec![T::ZERO; work_len(S, y.len())];
        let mut options = Options::default();
        options.rtol = num(5);
        options.atol = num(6);
        let mut t0 = T::ZERO;
        let mut t1 = num(4);
        match c[3] {
            "t0" => t0 = T::from_f64(f64::NAN),
            "t1" => t1 = T::from_f64(f64::INFINITY),
            "empty" => y.clear(),
            "nonfinite" => y[0] = T::from_f64(f64::NAN),
            "integral" => integral.clear(),
            "rtol" => options.rtol = -T::ONE,
            "work" => work.clear(),
            "steps" => options.max_steps = 1,
            _ => (),
        }

        let result = solve_integral(
            tab,
            |t, y, dy| rhs(c[2], t, y, dy),
            t0,
            t1,
            &mut y,
            &mut integral,
            &options,
            &mut work,
        );
        if c[3] == "-" {
            let stats = result.unwrap();
            let numbers = |i: usize| {
                c[i].split(',')
                    .map(|v| v.parse::<f64>().unwrap())
                    .collect::<Vec<_>>()
            };
            for (((v, o), k), x) in integral
                .iter()
                .zip(numbers(7))
                .zip(numbers(8))
                .zip(numbers(9))
            {
                let bound = k * (options.atol.to_f64() + options.rtol.to_f64() * o.abs());
                assert!((v.to_f64() - o).abs() <= bound, "{line}: {v:?}");
                assert!((x - o).abs() <= 100.0 * bound, "route X: {line}");
            }
            let steps: u32 = c[10].parse().unwrap();
            assert!(
                stats.steps.abs_diff(steps) <= 3.max(steps / 5),
                "{line}: {stats:?}"
            );
        } else {
            let name = if matches!(c[3], "empty" | "nonfinite") {
                "y"
            } else {
                c[3]
            };
            assert!(
                matches!(result, Err(ricemath_ode::Error::InvalidInput { name: got, .. }) if got == name)
                    || (name == "steps"
                        && matches!(result, Err(ricemath_ode::Error::TooManySteps { .. }))),
                "{line}: {result:?}"
            );
        }
        count += 1;
    }
    assert_eq!(count, if method == "bs23" { 32 } else { 24 });
}
#[test]
fn oracle_rows() {
    use ricemath_ode::dopri5::DOPRI5;
    let text = include_str!("data/solve_integral.tsv");
    replay::<f64, 4>(text, &BS23, "bs23");
    replay::<f64, 7>(text, &DOPRI5, "dopri5");
    let text = include_str!("data/solve_integral_f32.tsv");
    replay::<f32, 4>(text, &BS23, "bs23");
    replay::<f32, 7>(text, &DOPRI5, "dopri5");
}
