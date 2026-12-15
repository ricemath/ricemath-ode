//! Deterministic validation report from every fixture pair and both float types.
mod common;

use common::{Case, Outcome, Report};
use core::fmt::Write;
use ricemath_ode::{
    Accepted, BS23, CASH_KARP, DOPRI5, Error, Float, RK4, RKF45, Tableau, error_norm, hermite,
    initial_step, lu_factor, lu_solve, rosenbrock23, rosenbrock23_step, rosenbrock23_work_len,
    solve, solve_dense, solve_event, solve_fixed, solve_with, step, work_len,
};
use std::{fs, path::Path};

const PLAN: [(&str, &str); 24] = [
    ("error_norm_batch", "-"),
    ("hermite_batch", "-"),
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

fn norm<T: Float>(c: &Case, batch: bool) -> Result<Outcome<T>, Error<T>> {
    let v = c.list::<T>();
    if v.len() != 6 {
        return Err(Error::InvalidInput {
            name: "extra",
            reason: "an error_norm row holds 6 numbers",
        });
    }
    let o = c.options::<T>();
    let (e, a, b) = (&v[0..2], &v[2..4], &v[4..6]);
    let mut values = vec![error_norm(e, a, b, o.atol, o.rtol)];
    if batch {
        ricemath_ode::error_norm_batch(&[e], &[a], &[b], &[o.atol], &[o.rtol], &mut values)
            .unwrap();
    }
    Ok(Outcome {
        values,
        steps: None,
    })
}

fn start<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("an initial_step row names a problem");
    let y = p.y0::<T>();
    let n = y.len();
    let mut f0 = vec![T::ZERO; n];
    p.rhs(c.t0(), &y, &mut f0);
    let short = c.variant == "short_work";
    let q = if short {
        2
    } else {
        c.variant.parse().expect("q")
    };
    let mut work = vec![T::ZERO; if short { 2 * n - 1 } else { 2 * n }];
    let mut f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let h = initial_step(&mut f, c.t0(), c.t1(), &y, &f0, q, &c.options(), &mut work)?;
    Ok(Outcome {
        values: vec![h],
        steps: None,
    })
}

fn value<T: Float>(c: &Case, batch: bool) -> Result<Outcome<T>, Error<T>> {
    let v = c.list::<T>();
    if v.len() != 5 {
        return Err(Error::InvalidInput {
            name: "extra",
            reason: "a hermite row holds 5 numbers",
        });
    }
    let step = Accepted {
        t0: c.t0(),
        t1: c.t1(),
        y0: &v[0..1],
        y1: &v[1..2],
        f0: &v[2..3],
        f1: &v[3..4],
    };
    let mut out = vec![T::ZERO];
    if batch {
        ricemath_ode::hermite_batch(&[step], &[v[4]], &mut [&mut out]).unwrap();
    } else {
        hermite(&step, v[4], &mut out);
    }
    Ok(Outcome {
        values: out,
        steps: None,
    })
}

fn solve_case<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let (n, mut a, mut b) = c.lu::<T>();
    let mut pivots = vec![0; n];
    lu_factor(&mut a, n, &mut pivots)?;
    lu_solve(&a, n, &pivots, &mut b)?;
    Ok(Outcome {
        values: b,
        steps: None,
    })
}

fn replay_step<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("step problem");
    let y = p.y0::<T>();
    let n = y.len();
    let mut out = vec![T::ZERO; 2 * n];
    rosenbrock23_step(
        &mut |t, y, dy| p.rhs(t, y, dy),
        &mut |t, y, jy, jt| p.jac(t, y, jy, jt),
        c.t0(),
        c.t1::<T>() - c.t0::<T>(),
        &y,
        &mut out,
        &mut vec![T::ZERO; rosenbrock23_work_len(n)],
        &mut vec![0; n],
    )?;
    Ok(Outcome {
        values: if c.variant == "err" {
            out[n..].to_vec()
        } else {
            out[..n].to_vec()
        },
        steps: None,
    })
}

fn replay_solve<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("solve problem");
    let mut y = p.y0::<T>();
    let n = y.len();
    let len = rosenbrock23_work_len(n) - usize::from(c.variant == "short_work");
    let np = n - usize::from(c.variant == "short_pivots");
    let stats = rosenbrock23(
        |t, y, dy| p.rhs(t, y, dy),
        |t, y, jy, jt| p.jac(t, y, jy, jt),
        c.t0(),
        c.t1(),
        &mut y,
        &c.options(),
        &mut vec![T::ZERO; len],
        &mut vec![0; np],
    )?;
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
    assert_eq!(stats.jacobians, stats.steps);
    Ok(Outcome {
        values: y,
        steps: Some(stats.steps),
    })
}

fn explicit_step<T: Float, const S: usize>(
    c: &Case,
    tab: &Tableau<S>,
) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("step row problem");
    let y = p.y0::<T>();
    let n = y.len();
    let t0 = c.t0::<T>();
    let mut k = vec![T::ZERO; S * n];
    p.rhs(t0, &y, &mut k[..n]);
    let (mut out, mut err) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    step(
        tab,
        &mut |t, y, dy| p.rhs(t, y, dy),
        t0,
        c.t1::<T>() - t0,
        &y,
        &mut k,
        &mut out,
        &mut err,
    )?;
    Ok(Outcome {
        values: if c.variant == "err" { err } else { out },
        steps: None,
    })
}

fn explicit<T: Float, const S: usize>(c: &Case, tab: &Tableau<S>) -> Result<Outcome<T>, Error<T>> {
    if c.function == "step" {
        return explicit_step(c, tab);
    }
    let p = c.problem().expect("explicit row problem");
    let mut y = if c.variant == "empty_y" {
        Vec::new()
    } else {
        p.y0::<T>()
    };
    let n = y.len();
    let (t0, t1) = (c.t0::<T>(), c.t1::<T>());
    let f = |t, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
    let extra = usize::from(c.function == "solve_event") * n;
    let len = work_len(S, n) + extra - usize::from(c.variant == "short_work");
    let mut work = vec![T::ZERO; len];
    let stats = match c.function.as_str() {
        "solve_dense" => {
            let times = c.t_out::<T>();
            let len = n * times.len() - usize::from(c.variant == "short_y_out");
            let mut out = vec![T::ZERO; len];
            let stats = solve_dense(
                tab,
                f,
                t0,
                &mut y,
                &times,
                &mut out,
                &c.options(),
                &mut work,
            )?;
            assert_eq!(stats.steps, stats.accepted + stats.rejected);
            let t = T::from_f64(c.extra.parse().expect("output time"));
            let j = times.iter().position(|v| *v == t).expect("output exists");
            return Ok(Outcome {
                values: out[j * n..(j + 1) * n].to_vec(),
                steps: None,
            });
        }
        "solve_event" => {
            let ev = solve_event(
                tab,
                f,
                |t, y| p.event(t, y),
                t0,
                t1,
                &mut y,
                &c.options(),
                &mut work,
            )?;
            let values = match c.variant.as_str() {
                "found" => vec![if ev.found { T::ONE } else { T::ZERO }],
                "t" => vec![ev.t],
                _ => y,
            };
            return Ok(Outcome {
                values,
                steps: None,
            });
        }
        "solve_fixed" => solve_fixed(tab, f, t0, t1, c.count(), &mut y, &mut work)?,
        "solve_with" => {
            let mut seen = 0_u32;
            let observer = |_: &Accepted<'_, T>| {
                seen += 1;
                false
            };
            let s = solve_with(tab, f, t0, t1, &mut y, &c.options(), &mut work, observer)?;
            assert_eq!(seen, s.accepted);
            s
        }
        _ => solve(tab, f, t0, t1, &mut y, &c.options(), &mut work)?,
    };
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
    Ok(Outcome {
        values: y,
        steps: Some(stats.steps),
    })
}

fn replay<T: Float>(function: &str, method: &str) -> Report {
    let scalar = function.strip_suffix("_batch").unwrap_or(function);
    let batch = function.ends_with("_batch");
    common::replay::<T, _>(scalar, method, |c| match c.function.as_str() {
        "error_norm" => norm(c, batch),
        "hermite" => value(c, batch),
        "initial_step" => start(c),
        "lu_solve" => solve_case(c),
        "rosenbrock23" => replay_solve(c),
        "rosenbrock23_step" => replay_step(c),
        _ => match c.method.as_str() {
            "bs23" => explicit(c, &BS23),
            "cash_karp" => explicit(c, &CASH_KARP),
            "dopri5" => explicit(c, &DOPRI5),
            "rkf45" => explicit(c, &RKF45),
            "rk4" => explicit(c, &RK4),
            _ => panic!("unknown method"),
        },
    })
}

/// Given every public function, when the report and its extension table are read, then each function is
/// in the replay report or has a test file that names it.
#[test]
fn extension_functions_have_measured_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = fs::read_to_string(root.join("docs/validation-report.json")).unwrap();
    let report = fs::read_to_string(root.join("docs/sverif/report.md")).unwrap();
    let table = report
        .split("## Extension coverage")
        .nth(1)
        .expect("section");
    let table = table.split("\n## ").next().unwrap();
    let mut seen = Vec::new();
    for name in ["batch_kernel", "force_scalar_for_tests"] {
        assert!(include_str!("batch.rs").contains(name));
        seen.push(name.to_string());
    }
    for line in table
        .lines()
        .filter(|l| l.starts_with("| ") && l.contains("tests/"))
    {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        let (name, file) = (cells[1], cells[2]);
        let text = fs::read_to_string(root.join(file)).expect("measured test file");
        assert!(text.contains(name), "{file} does not name {name}");
        seen.push(name.to_string());
    }
    let mut count = 0;
    for entry in fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        for line in fs::read_to_string(path).unwrap().lines() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if name == "validate" {
                continue;
            }
            count += 1;
            let in_json = json.contains(&format!("\"function\":\"{name}\""));
            assert!(
                in_json || seen.contains(&name),
                "{name} has no measured coverage"
            );
        }
    }
    assert!(count >= 24, "found only {count} public functions");
}

/// Given all planned pairs, when both types replay, then 48 measured lines match the report.
#[test]
fn validation_report() {
    let mut text = String::new();
    for (function, method) in PLAN {
        for (ty, r) in [
            ("f64", replay::<f64>(function, method)),
            ("f32", replay::<f32>(function, method)),
        ] {
            writeln!(text, "{{\"function\":\"{function}\",\"method\":\"{method}\",\"type\":\"{ty}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"step_rows\":{},\"worst\":{:.3e}}}", r.rows, r.error_rows, r.x_rows, r.step_rows, r.worst).unwrap();
        }
    }
    assert_eq!(text.lines().count(), 48);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("ODE_WRITE_REPORT").as_deref() == Ok("1") {
        fs::write(&path, &text).unwrap();
    } else {
        assert_eq!(
            text,
            fs::read_to_string(&path).expect("committed validation report")
        );
    }
}
