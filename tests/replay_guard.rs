//! The replay helper accepts exact data and rejects wrong results. The accept tests feed the
//! helper the fixture values themselves (no function of the crate), so they prove that the
//! bounds of every function of the plan hold for exact data; each `should_panic` test gives
//! the helper a broken result and expects the panic with the list of failed rows.

mod common;

use common::{Case, Outcome};
use ricemath_ode::{BS23, Error, Float, solve, work_len};

/// The (function, method) pairs of the plan.
const ALL: [(&str, &str); 22] = [
    ("error_norm", "-"),
    ("hermite", "-"),
    ("initial_step", "-"),
    ("lu_solve", "-"),
    ("rosenbrock23", "rosenbrock23"),
    ("rosenbrock23_step", "rosenbrock23"),
    ("solve", "bs23"),
    ("solve", "cash_karp"),
    ("solve", "dopri5"),
    ("solve", "rkf45"),
    ("solve_dense", "bs23"),
    ("solve_dense", "dopri5"),
    ("solve_event", "bs23"),
    ("solve_event", "dopri5"),
    ("solve_fixed", "bs23"),
    ("solve_fixed", "rk4"),
    ("solve_with", "bs23"),
    ("step", "bs23"),
    ("step", "cash_karp"),
    ("step", "dopri5"),
    ("step", "rk4"),
    ("step", "rkf45"),
];

/// The oracle itself: the row's value at its index (the other components 0), or the error
/// that the row names.
fn oracle<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    match c.error.as_str() {
        "-" => {
            let mut values = vec![T::ZERO; c.index + 1];
            values[c.index] = T::from_f64(c.o);
            Ok(Outcome {
                values,
                steps: None,
            })
        }
        "TooManySteps" => Err(Error::TooManySteps { t: T::ZERO }),
        "SingularMatrix" => Err(Error::SingularMatrix { column: 0 }),
        other => Err(Error::InvalidInput {
            name: Box::leak(
                other
                    .trim_start_matches("InvalidInput:")
                    .to_string()
                    .into_boxed_str(),
            ),
            reason: "the oracle",
        }),
    }
}

#[test]
fn exact_data_passes_every_function_f64() {
    for (function, method) in ALL {
        common::replay::<f64, _>(function, method, oracle);
    }
}

#[test]
fn exact_data_passes_every_function_f32() {
    for (function, method) in ALL {
        common::replay::<f32, _>(function, method, oracle);
    }
}

/// A solve of `BS23` with a changed result.
fn bs23_scaled<T: Float>(c: &Case, factor: f64) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a solve row names a problem");
    let mut y = p.y0::<T>();
    let mut work = vec![T::ZERO; work_len(4, y.len())];
    let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let s = solve(&BS23, f, c.t0(), c.t1(), &mut y, &c.options(), &mut work)?;
    Ok(Outcome {
        values: y.iter().map(|v| *v * T::from_f64(factor)).collect(),
        steps: Some(s.steps),
    })
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_a_solve_off_by_a_small_factor() {
    common::replay::<f64, _>("solve", "bs23", |c| bs23_scaled::<f64>(c, 1.0 + 1e-3));
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_a_wrong_step_count() {
    common::replay::<f64, _>("solve", "bs23", |c| {
        bs23_scaled::<f64>(c, 1.0).map(|o| Outcome {
            values: o.values,
            steps: o.steps.map(|s| s * 2 + 4),
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_a_missing_input_check() {
    // The closure models no short work slice and no empty state: those error rows fail.
    common::replay::<f64, _>("solve", "bs23", |c| bs23_scaled::<f64>(c, 1.0));
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_a_wrong_error_name() {
    common::replay::<f64, _>("solve", "bs23", |c| {
        bs23_scaled::<f64>(c, 1.0).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_an_f32_value_off_in_the_last_bits() {
    common::replay::<f32, _>("hermite", "-", |c| {
        oracle::<f32>(c).map(|o| Outcome {
            values: o.values.iter().map(|v| *v * (1.0 + 1e-4)).collect(),
            steps: None,
        })
    });
}
