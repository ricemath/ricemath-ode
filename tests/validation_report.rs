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
    for name in ["batch_kernel", "FORCE_SCALAR_FOR_TESTS"] {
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

/// Given all planned pairs, when both types replay, then all measured lines match the report.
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
    extra::append(&mut text);
    assert_eq!(text.lines().count(), 93);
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

mod extra {
    use super::Report;
    use core::fmt::Write;
    use ricemath_ode::bdf::{
        bdf, bdf_band, bdf_band_work_len, bdf_fd, bdf_fd_work_len, bdf_work_len,
    };
    use ricemath_ode::dense::solve_integral;
    use ricemath_ode::dop853::{dop853_solve, dop853_solve_dense, dop853_work_len};
    use ricemath_ode::event::{EventOptions, solve_event_dir};
    use ricemath_ode::fixed::{
        EULER, HEUN, RK4, RK38, richardson_work_len, solve_fixed_richardson,
    };
    use ricemath_ode::linalg::{
        band_len, band_lu_det, band_lu_factor, band_lu_solve, lu_det, lu_factor, lu_rcond1,
        lu_solve_transpose, matrix_norm1,
    };
    use ricemath_ode::radau5::{
        radau5, radau5_fd, radau5_fd_work_len, radau5_mass, radau5_mass_fd, radau5_tableau,
        radau5_work_len,
    };
    use ricemath_ode::rosenbrock23::{fd_jacobian, rosenbrock23_fd, rosenbrock23_fd_work_len};
    use ricemath_ode::{BS23, DOPRI5, Error, Float, Options, Tableau, work_len};

    fn push(text: &mut String, function: &str, method: &str, ty: &str, r: Report) {
        writeln!(
            text,
            "{{\"function\":\"{function}\",\"method\":\"{method}\",\"type\":\"{ty}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"step_rows\":{},\"worst\":{:.3e}}}",
            r.rows, r.error_rows, r.x_rows, r.step_rows, r.worst
        )
        .unwrap();
    }

    fn band_pack<T: Float>(a: &[T], n: usize, kl: usize, ku: usize) -> Vec<T> {
        let width = 2 * kl + ku + 1;
        let mut ab = vec![T::from_f64(f64::NAN); band_len(n, kl, ku)];
        for r in 0..n {
            for c in r.saturating_sub(kl)..n.min(r + ku + 1) {
                ab[(kl + ku + r - c) + c * width] = a[r * n + c];
            }
        }
        ab
    }

    fn replay_band_lu_solve<T: Float>(data: &str) -> Report {
        let mut r = Report::default();
        for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            let [n, kl, ku, i] = [3, 4, 5, 8].map(|c| f[c].parse::<usize>().unwrap());
            let val = |v: &str| T::from_f64(v.parse().unwrap());
            let [a, rhs] = [6, 7].map(|c| f[c].split(',').map(val).collect::<Vec<T>>());
            let mut ab = band_pack(&a, n, kl, ku);
            let mut pivots = vec![0; n];
            let factored = band_lu_factor(&mut ab, n, kl, ku, &mut pivots);
            r.rows += 1;
            if f[9] == "SingularMatrix" {
                assert_eq!(factored, Err(Error::SingularMatrix { column: i }), "{line}");
                r.error_rows += 1;
                continue;
            }
            factored.unwrap();
            let mut x = rhs;
            band_lu_solve(&ab, n, kl, ku, &pivots, &mut x).unwrap();
            let [o, k, scale] = [9, 10, 11].map(|c| f[c].parse::<f64>().unwrap());
            let unit = T::EPSILON.to_f64() * scale;
            let err = (x[i].to_f64() - o).abs();
            assert!(err <= k * unit, "{line}: {}", x[i].to_f64());
            if unit > 0.0 {
                r.worst = r.worst.max(err / unit);
            }
        }
        r
    }

    fn replay_lu_extra<T: Float>(data: &str, target: &str) -> Report {
        let mut r = Report::default();
        for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            if f[0] != target {
                continue;
            }
            let [n, kl, ku, i] = [3, 4, 5, 8].map(|c| f[c].parse::<usize>().unwrap());
            let parse = |s: &str| {
                s.split(',')
                    .map(|v| T::from_f64(v.parse().unwrap()))
                    .collect::<Vec<_>>()
            };
            let (original, rhs) = (parse(f[6]), parse(f[7]));
            let (mut a, mut b, mut p) = (original.clone(), rhs, vec![0; n]);
            r.rows += 1;
            if f[9] == "SingularMatrix" {
                assert_eq!(
                    lu_solve_transpose(&a, n, &p, &mut b),
                    Err(Error::SingularMatrix { column: i })
                );
                r.error_rows += 1;
                continue;
            }
            let got = match target {
                "lu_det" => {
                    lu_factor(&mut a, n, &mut p).unwrap();
                    lu_det(&a, n, &p).unwrap()
                }
                "lu_solve_transpose" => {
                    lu_factor(&mut a, n, &mut p).unwrap();
                    lu_solve_transpose(&a, n, &p, &mut b).unwrap();
                    b[i]
                }
                "band_lu_det" => {
                    let mut ab = band_pack(&original, n, kl, ku);
                    band_lu_factor(&mut ab, n, kl, ku, &mut p).unwrap();
                    band_lu_det(&ab, n, kl, ku, &p).unwrap()
                }
                _ => panic!("unknown target {target}"),
            }
            .to_f64();
            let [o, k, scale] = [9, 10, 11].map(|c| f[c].parse::<f64>().unwrap());
            let unit = T::EPSILON.to_f64() * scale;
            let err = (got - o).abs();
            assert!(err <= k * unit, "{line}: {got}");
            if unit > 0.0 {
                r.worst = r.worst.max(err / unit);
            }
        }
        r
    }

    fn replay_lu_rcond<T: Float>(data: &str) -> (Report, Report) {
        let (mut rc, mut nm) = (Report::default(), Report::default());
        for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            let n = f[3].parse::<usize>().unwrap();
            let mut a: Vec<_> = f[4]
                .split(',')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            let norm = T::from_f64(f[5].parse().unwrap());
            let mut p = vec![0; n];
            let mut work = vec![T::ZERO; 2 * n];
            rc.rows += 1;
            if f[7] == "-" {
                if f[2] == "work" {
                    work.clear();
                }
                if f[2] == "pivots" {
                    p.fill(n);
                }
                assert!(matches!(
                    lu_rcond1(&a, n, &p, norm, &mut work),
                    Err(Error::InvalidInput { name, .. }) if name == f[6]
                ));
                rc.error_rows += 1;
                continue;
            }
            let measured = matrix_norm1(&a, n).unwrap();
            let nm_unit = T::EPSILON.to_f64() * norm.to_f64();
            let nm_err = (measured.to_f64() - norm.to_f64()).abs();
            assert!(nm_err <= 8.0 * nm_unit, "{line}: {measured:?}");
            nm.rows += 1;
            if nm_unit > 0.0 {
                nm.worst = nm.worst.max(nm_err / nm_unit);
            }
            let [o, x, k, scale] = [6, 7, 8, 9].map(|i| f[i].parse::<f64>().unwrap());
            let unit = T::EPSILON.to_f64() * scale;
            lu_factor(&mut a, n, &mut p).unwrap();
            let got = lu_rcond1(&a, n, &p, measured, &mut work).unwrap().to_f64();
            let err = (got - o).abs();
            assert!(err <= k * unit, "{line}: {got}");
            assert!(got + k * unit >= x, "reciprocal bound: {line}");
            rc.x_rows += 1;
            if unit > 0.0 {
                rc.worst = rc.worst.max(err / unit);
            }
        }
        (rc, nm)
    }

    fn fd_rhs<T: Float>(p: &str, t: T, y: &[T], dy: &mut [T]) {
        let c = T::from_f64;
        match p {
            "oscillator" => {
                dy[0] = y[1];
                dy[1] = -y[0];
            }
            "logistic" => dy[0] = y[0] * (c(1.0) - y[0]),
            "kepler" => {
                let r2 = y[0] * y[0] + y[1] * y[1];
                let r3 = r2 * r2.sqrt();
                dy.copy_from_slice(&[y[2], y[3], -y[0] / r3, -y[1] / r3]);
            }
            "stiff_linear" => {
                dy[0] = c(-501.0) * y[0] + c(500.0) * y[1];
                dy[1] = c(500.0) * y[0] + c(-501.0) * y[1];
            }
            "prothero_robinson" => dy[0] = c(-10000.0) * (y[0] - t.sin()) + t.cos(),
            _ => panic!("unknown problem {p}"),
        }
    }

    fn replay_fd_jacobian<T: Float>(text: &str) -> Report {
        let mut r = Report::default();
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let c: Vec<&str> = line.split('\t').collect();
            let t = T::from_f64(c[3].parse().unwrap());
            let y: Vec<T> = c[4]
                .split(';')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            let n = y.len();
            r.rows += 1;
            if c[1] == "E" {
                let mut nop = |_, _: &[T], _: &mut [T]| {};
                let (mut jy, mut jt, mut w) = ([T::ZERO], [T::ZERO], [T::ZERO; 2]);
                let res = fd_jacobian(&mut nop, t, &y, &[], &mut jy, &mut jt, &mut w);
                assert!(matches!(res, Err(Error::InvalidInput { name: "f0", .. })));
                r.error_rows += 1;
                continue;
            }
            let mut f0 = vec![T::ZERO; n];
            fd_rhs(c[2], t, &y, &mut f0);
            let (mut jy, mut jt) = (vec![T::ZERO; n * n], vec![T::ZERO; n]);
            fd_jacobian(
                &mut |tt, yy: &[T], d: &mut [T]| fd_rhs(c[2], tt, yy, d),
                t,
                &y,
                &f0,
                &mut jy,
                &mut jt,
                &mut vec![T::ZERO; 2 * n],
            )
            .unwrap();
            let (i, j): (usize, usize) = (c[5].parse().unwrap(), c[6].parse().unwrap());
            let d = if j == n { jt[i] } else { jy[i * n + j] }.to_f64();
            let [o, k, scale]: [f64; 3] = [7, 8, 9].map(|x| c[x].parse().unwrap());
            let unit = T::EPSILON.to_f64().sqrt() * 1.0_f64.max(o.abs()).max(scale);
            let err = (d - o).abs();
            assert!(err <= k * unit, "row {line}: {d} vs {o}");
            if c[1] == "X" {
                r.x_rows += 1;
            } else if unit > 0.0 {
                r.worst = r.worst.max(err / unit);
            }
        }
        r
    }

    fn replay_rosenbrock23_fd<T: Float>(text: &str) -> Report {
        let mut r = Report::default();
        let mut val_idx = 0usize;
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let c: Vec<&str> = line.split('\t').collect();
            let mut y = match c[2] {
                "oscillator" => vec![T::ONE, T::ZERO],
                "logistic" => vec![T::from_f64(0.1)],
                "stiff_linear" => vec![T::TWO, T::ZERO],
                _ => vec![T::ZERO],
            };
            let n = y.len();
            let mut o = Options::default();
            o.rtol = T::from_f64(c[4].parse().unwrap());
            o.atol = T::from_f64(c[5].parse().unwrap());
            let t1 = T::from_f64(c[3].parse().unwrap());
            let mut len = rosenbrock23_fd_work_len(n);
            let mut np = n;
            if c[1] == "E" {
                len -= usize::from(c[7] == "InvalidInput:work");
                np -= usize::from(c[7] == "InvalidInput:pivots");
            }
            let res = rosenbrock23_fd(
                |t, y: &[T], d: &mut [T]| fd_rhs(c[2], t, y, d),
                T::ZERO,
                t1,
                &mut y,
                &o,
                &mut vec![T::ZERO; len],
                &mut vec![0; np],
            );
            r.rows += 1;
            if c[1] == "E" {
                let name = c[7].strip_prefix("InvalidInput:").unwrap();
                assert!(
                    matches!(res, Err(Error::InvalidInput { name: m, .. }) if m == name),
                    "row {line}"
                );
                r.error_rows += 1;
                continue;
            }
            res.unwrap();
            let [ov, k, scale]: [f64; 3] = [7, 8, 9].map(|x| c[x].parse().unwrap());
            let i: usize = c[6].parse().unwrap();
            let unit = o.atol.to_f64() + o.rtol.to_f64() * scale;
            let err = (y[i].to_f64() - ov).abs();
            assert!(err <= k * unit, "row {line}: {} vs {ov}", y[i].to_f64());
            if val_idx % 2 == 1 {
                r.x_rows += 1;
            } else if unit > 0.0 {
                r.worst = r.worst.max(err / unit);
            }
            val_idx += 1;
        }
        r
    }

    fn replay_event_dir<T: Float, const S: usize>(
        text: &str,
        tableau: &Tableau<S>,
        method: &str,
    ) -> Report {
        let mut r = Report::default();
        for line in text.lines().filter(|l| l.starts_with("solve_event_dir\t")) {
            let c: Vec<&str> = line.split('\t').collect();
            if c[1] != method {
                continue;
            }
            let number = |i: usize| c[i].parse::<f64>().unwrap();
            let mut y = match c[2] {
                "decay" => vec![T::ONE],
                "oscillator" => vec![T::ONE, T::ZERO],
                _ => vec![T::from_f64(0.5), T::ZERO, T::ZERO, T::from_f64(3.0).sqrt()],
            };
            let mut work = vec![T::ZERO; work_len(S, y.len()) + y.len()];
            let mut o = Options::default();
            o.rtol = T::from_f64(number(8));
            o.atol = T::from_f64(number(9));
            let res = solve_event_dir(
                tableau,
                |_, y, dy| match c[2] {
                    "decay" => dy[0] = -y[0],
                    "oscillator" => {
                        dy[0] = y[1];
                        dy[1] = -y[0];
                    }
                    _ => {
                        let r2 = y[0] * y[0] + y[1] * y[1];
                        let r3 = r2 * r2.sqrt();
                        dy.copy_from_slice(&[y[2], y[3], -y[0] / r3, -y[1] / r3]);
                    }
                },
                |_, y| match c[2] {
                    "decay" => y[0] - T::from_f64(0.5),
                    "oscillator" => y[0],
                    _ => y[1],
                },
                T::from_f64(number(6)),
                T::from_f64(number(7)),
                &mut y,
                &EventOptions::new(&o).with_direction(c[3].parse().unwrap()),
                &mut work,
            );
            r.rows += 1;
            if c[4] == "error" {
                assert!(matches!(
                    res,
                    Err(Error::InvalidInput {
                        name: "direction",
                        ..
                    })
                ));
                r.error_rows += 1;
                continue;
            }
            let ev = res.unwrap();
            let value = match c[4] {
                "found" => {
                    if ev.found {
                        T::ONE
                    } else {
                        T::ZERO
                    }
                }
                "t" => ev.t,
                _ => y[c[10].parse::<usize>().unwrap()],
            }
            .to_f64();
            let oracle = number(11);
            let (k, scale, x) = (number(12), number(13), number(14));
            let unit = scale * (o.atol.to_f64() + o.rtol.to_f64() * oracle.abs());
            let err = (value - oracle).abs();
            assert!(err <= k * unit, "{line}: {value}");
            assert!((x - oracle).abs() <= 100.0 * k * unit, "route X: {line}");
            r.x_rows += 1;
            if unit > 0.0 {
                r.worst = r.worst.max(err / unit);
            }
        }
        r
    }

    fn richardson_error<T: Float, const S: usize>(tab: &Tableau<S>, what: &str) -> &'static str {
        let mut y = [T::ONE];
        let mut err = vec![T::ZERO; usize::from(what != "err")];
        let steps = if what == "steps" { u32::MAX } else { 4 };
        let res = if what == "tableau" {
            let bad = Tableau::new("bad", [[0.0]], [1.0], [0.0], [0.0], 0, 0, false);
            solve_fixed_richardson(
                &bad,
                |_, y: &[T], dy: &mut [T]| dy[0] = -y[0],
                T::ZERO,
                T::ONE,
                steps,
                &mut y,
                &mut err,
                &mut vec![T::ZERO; richardson_work_len(1, 1)],
            )
        } else {
            let len = richardson_work_len(S, 1) - usize::from(what == "work");
            solve_fixed_richardson(
                tab,
                |_, y: &[T], dy: &mut [T]| dy[0] = -y[0],
                T::ZERO,
                T::ONE,
                steps,
                &mut y,
                &mut err,
                &mut vec![T::ZERO; len],
            )
        };
        match res {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "none",
        }
    }

    fn replay_richardson<T: Float, const S: usize>(tab: &Tableau<S>, data: &str) -> Report {
        let mut r = Report::default();
        for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            if f[1] != tab.name {
                continue;
            }
            r.rows += 1;
            if f[9] == "error" {
                assert_eq!(richardson_error::<T, S>(tab, f[5]), f[5], "{line}");
                r.error_rows += 1;
                continue;
            }
            let steps: u32 = f[3].parse().unwrap();
            let i: usize = f[4].parse().unwrap();
            let mut y = match f[2] {
                "decay" => vec![T::ONE],
                "oscillator" => vec![T::ONE, T::ZERO],
                _ => vec![T::from_f64(0.25)],
            };
            let mut err_v = vec![T::ZERO; y.len()];
            let mut work = vec![T::ZERO; richardson_work_len(S, y.len())];
            solve_fixed_richardson(
                tab,
                |_, y: &[T], dy: &mut [T]| match f[2] {
                    "decay" => dy[0] = -y[0],
                    "oscillator" => {
                        dy[0] = y[1];
                        dy[1] = -y[0];
                    }
                    _ => dy[0] = y[0] * (T::ONE - y[0]),
                },
                T::ZERO,
                T::ONE,
                steps,
                &mut y,
                &mut err_v,
                &mut work,
            )
            .unwrap();
            let [o, k, scale, x] = [5, 6, 7, 8].map(|j| f[j].parse::<f64>().unwrap());
            let unit = T::EPSILON.to_f64() * scale;
            let got = if f[9] == "y" { y[i] } else { err_v[i] }.to_f64();
            let diff = (got - o).abs();
            assert!(diff <= k * unit, "{line}: {got}");
            if f[9] == "y" {
                assert!(((got - x).abs() - (o - x).abs()).abs() <= k * unit + 1e-15);
                r.x_rows += 1;
            }
            if unit > 0.0 {
                r.worst = r.worst.max(diff / unit);
            }
        }
        r
    }

    fn integral_run<T: Float, const S: usize>(c: &[&str], tab: &Tableau<S>, r: &mut Report) {
        let num = |i: usize| T::from_f64(c[i].parse().unwrap());
        let mut y = match c[2] {
            "oscillator" => vec![T::ONE, T::ZERO],
            "cubic" => vec![T::ZERO],
            "logistic" => vec![T::from_f64(0.1)],
            _ => vec![T::ONE],
        };
        let mut integral = vec![T::ZERO; y.len()];
        let mut work = vec![T::ZERO; work_len(S, y.len())];
        let mut o = Options::default();
        (o.rtol, o.atol) = (num(5), num(6));
        let (mut t0, mut t1) = (T::ZERO, num(4));
        match c[3] {
            "t0" => t0 = T::from_f64(f64::NAN),
            "t1" => t1 = T::from_f64(f64::INFINITY),
            "empty" => y.clear(),
            "nonfinite" => y[0] = T::from_f64(f64::NAN),
            "integral" => integral.clear(),
            "rtol" => o.rtol = -T::ONE,
            "work" => work.clear(),
            "steps" => o.max_steps = 1,
            _ => (),
        }
        let res = solve_integral(
            tab,
            |t, y, dy| match c[2] {
                "decay" => dy[0] = -y[0],
                "oscillator" => {
                    dy[0] = y[1];
                    dy[1] = -y[0];
                }
                "cubic" => dy[0] = T::from_f64(3.0) * t * t,
                _ => dy[0] = y[0] * (T::ONE - y[0]),
            },
            t0,
            t1,
            &mut y,
            &mut integral,
            &o,
            &mut work,
        );
        r.rows += 1;
        if c[3] != "-" {
            let name = if matches!(c[3], "empty" | "nonfinite") {
                "y"
            } else {
                c[3]
            };
            assert!(
                matches!(res, Err(Error::InvalidInput { name: got, .. }) if got == name)
                    || (name == "steps" && matches!(res, Err(Error::TooManySteps { .. })))
            );
            r.error_rows += 1;
            return;
        }
        let stats = res.unwrap();
        let nums = |i: usize| c[i].split(',').map(|v| v.parse::<f64>().unwrap());
        for (((v, ov), k), x) in integral.iter().zip(nums(7)).zip(nums(8)).zip(nums(9)) {
            let unit = o.atol.to_f64() + o.rtol.to_f64() * ov.abs();
            let err = (v.to_f64() - ov).abs();
            assert!(err <= k * unit);
            assert!((x - ov).abs() <= 100.0 * k * unit);
            if unit > 0.0 {
                r.worst = r.worst.max(err / unit);
            }
        }
        let steps: u32 = c[10].parse().unwrap();
        assert!(stats.steps.abs_diff(steps) <= 3.max(steps / 5));
        r.x_rows += 1;
        r.step_rows += 1;
    }

    fn replay_solve_integral<T: Float, const S: usize>(
        text: &str,
        tab: &Tableau<S>,
        method: &str,
    ) -> Report {
        let mut r = Report::default();
        for line in text.lines().filter(|l| l.starts_with("solve_integral\t")) {
            let cols: Vec<_> = line
                .split('\t')
                .map(|v| v.split(';').collect::<Vec<_>>())
                .collect();
            if cols[1][0] != method {
                continue;
            }
            for idx in 0..cols[3].len() {
                let c: Vec<&str> = cols
                    .iter()
                    .enumerate()
                    .map(|(j, v)| v[if j < 3 { 0 } else { idx }])
                    .collect();
                integral_run::<T, S>(&c, tab, &mut r);
            }
        }
        r
    }

    fn dop853_rows(text: &str) -> Vec<(&str, f64, usize, f64)> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
            .map(|l| {
                let p: Vec<&str> = l.split('\t').collect();
                (
                    p[2],
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                    p[5].parse().unwrap(),
                )
            })
            .collect()
    }

    fn replay_dop853_solve(text: &str) -> Report {
        let mut r = Report::default();
        let mut o = Options::default();
        (o.rtol, o.atol) = (1e-13, 1e-15);
        for (problem, t, index, value) in dop853_rows(text) {
            let mut y = if problem == "decay" {
                vec![1.0]
            } else {
                vec![1.0, 0.0]
            };
            let mut work = vec![0.0; dop853_work_len(y.len())];
            dop853_solve(
                |_, y: &[f64], dy: &mut [f64]| {
                    if problem == "decay" {
                        dy[0] = -y[0];
                    } else {
                        dy[0] = y[1];
                        dy[1] = -y[0];
                    }
                },
                0.0,
                t,
                &mut y,
                &o,
                &mut work,
            )
            .unwrap();
            let err = (y[index] - value).abs();
            assert!(err < 1e-11);
            r.rows += 1;
            r.worst = r.worst.max(err / (o.atol + o.rtol * value.abs()));
        }
        r
    }

    fn replay_dop853_solve_dense(text: &str) -> Report {
        let mut r = Report::default();
        let data: Vec<_> = dop853_rows(text)
            .into_iter()
            .filter(|row| row.0 == "oscillator" && row.2 == 0)
            .collect();
        let t_out: Vec<f64> = core::iter::once(0.0)
            .chain(data.iter().map(|d| d.1))
            .collect();
        let mut y = [1.0, 0.0];
        let mut out = vec![0.0; 2 * t_out.len()];
        let mut work = vec![0.0; dop853_work_len(2)];
        let mut o = Options::default();
        (o.rtol, o.atol) = (1e-12, 1e-15);
        dop853_solve_dense(
            |_, y: &[f64], dy: &mut [f64]| {
                dy[0] = y[1];
                dy[1] = -y[0];
            },
            0.0,
            &mut y,
            &t_out,
            &mut out,
            &o,
            &mut work,
        )
        .unwrap();
        for (i, d) in data.iter().enumerate() {
            let err = (out[2 * (i + 1)] - d.3).abs();
            assert!(err < 1e-9);
            r.rows += 1;
            r.worst = r.worst.max(err / (o.atol + o.rtol * d.3.abs()));
        }
        r
    }

    fn tab_rows(text: &str, problem: &str) -> Vec<(f64, usize, f64)> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
            .filter_map(|l| {
                let p: Vec<&str> = l.split('\t').collect();
                (p[2] == problem).then(|| {
                    (
                        p[3].parse().unwrap(),
                        p[4].parse().unwrap(),
                        p[5].parse().unwrap(),
                    )
                })
            })
            .collect()
    }

    fn replay_radau5_tableau<T: Float>(text: &str) -> Report {
        let mut r = Report::default();
        let (c, a) = radau5_tableau::<T>();
        let row_idx = |t: f64| {
            [0.0, 1.0, 2.0]
                .iter()
                .position(|v| (*v - t).abs() < 0.5)
                .unwrap()
        };
        let f32_mode = T::MANTISSA_DIGITS < 53;
        for (t, _, v) in tab_rows(text, "node") {
            let err = (c[row_idx(t)].to_f64() - v).abs();
            let bound = if f32_mode {
                8.0 * T::EPSILON.to_f64() * v.abs().max(1.0)
            } else {
                1e-15 * v.abs()
            };
            assert!(err <= bound);
            r.rows += 1;
            r.worst = r.worst.max(err / (T::EPSILON.to_f64() * v.abs().max(1.0)));
        }
        for (t, j, v) in tab_rows(text, "matrix") {
            let err = (a[row_idx(t)][j].to_f64() - v).abs();
            let bound = if f32_mode {
                8.0 * T::EPSILON.to_f64() * v.abs().max(1.0)
            } else {
                1e-14 * v.abs() + 1e-16
            };
            assert!(err <= bound);
            r.rows += 1;
            r.worst = r.worst.max(err / (T::EPSILON.to_f64() * v.abs().max(1.0)));
        }
        r
    }

    fn opts64(rtol: f64, atol: f64) -> Options<f64> {
        let mut o = Options::default();
        (o.rtol, o.atol) = (rtol, atol);
        o
    }

    fn rob(_t: f64, y: &[f64], dy: &mut [f64]) {
        let (r1, r2, r3) = (0.04 * y[0], 1e4 * y[1] * y[2], 3e7 * y[1] * y[1]);
        dy.copy_from_slice(&[-r1 + r2, r1 - r2 - r3, r3]);
    }

    fn rob_jac(_t: f64, y: &[f64], j: &mut [f64]) {
        j.copy_from_slice(&[
            -0.04,
            1e4 * y[2],
            1e4 * y[1],
            0.04,
            -1e4 * y[2] - 6e7 * y[1],
            -1e4 * y[1],
            0.0,
            6e7 * y[1],
            0.0,
        ]);
    }

    fn vdp(_t: f64, y: &[f64], dy: &mut [f64]) {
        dy[0] = y[1];
        dy[1] = 1000.0 * (1.0 - y[0] * y[0]) * y[1] - y[0];
    }

    fn vdp_jac(_t: f64, y: &[f64], j: &mut [f64]) {
        j.copy_from_slice(&[
            0.0,
            1.0,
            -2000.0 * y[0] * y[1] - 1.0,
            1000.0 * (1.0 - y[0] * y[0]),
        ]);
    }

    fn replay_radau5_stiff(text: &str, rad: &mut Report, fd_rep: &mut Report) {
        let stiff = |_t: f64, y: &[f64], dy: &mut [f64]| {
            dy[0] = -1000.0 * y[0] + y[1];
            dy[1] = y[0] - 2.0 * y[1];
        };
        let stiff_j =
            |_t: f64, _: &[f64], j: &mut [f64]| j.copy_from_slice(&[-1000.0, 1.0, 1.0, -2.0]);
        let o_stiff = opts64(1e-10, 1e-13);
        for (t, idx, v) in tab_rows(text, "stiff_linear") {
            let mut y = vec![1.0, 1.0];
            radau5(
                stiff,
                stiff_j,
                0.0,
                t,
                &mut y,
                &o_stiff,
                &mut vec![0.0; radau5_work_len(2)],
                &mut [0; 6],
            )
            .unwrap();
            let err = (y[idx] - v).abs();
            assert!(err <= 1e-7 * v.abs() + 1e-9);
            rad.rows += 1;
            rad.worst = rad.worst.max(err / (o_stiff.atol + o_stiff.rtol * v.abs()));

            let mut y = vec![1.0, 1.0];
            radau5_fd(
                stiff,
                0.0,
                t,
                &mut y,
                &o_stiff,
                &mut vec![0.0; radau5_fd_work_len(2)],
                &mut [0; 6],
            )
            .unwrap();
            let err = (y[idx] - v).abs();
            assert!(err <= 1e-6 * v.abs() + 1e-8);
            fd_rep.rows += 1;
            fd_rep.worst = fd_rep
                .worst
                .max(err / (o_stiff.atol + o_stiff.rtol * v.abs()));
        }
    }

    fn replay_radau5_mass(text: &str) -> (Report, Report) {
        let (mut mass_rep, mut mass_fd_rep) = (Report::default(), Report::default());
        let idx1_f = |_t: f64, y: &[f64], dy: &mut [f64]| {
            dy[0] = -y[0] + y[1];
            dy[1] = y[0] + 2.0 * y[1];
        };
        let idx1_j = |_t: f64, _: &[f64], j: &mut [f64]| j.copy_from_slice(&[-1.0, 1.0, 1.0, 2.0]);
        let mass = [1.0, 0.0, 0.0, 0.0];
        let o_m = opts64(1e-10, 1e-12);
        for (t, idx, v) in tab_rows(text, "index1") {
            let mut y = vec![1.0, -0.5];
            radau5_mass(
                idx1_f,
                idx1_j,
                &mass,
                (0.0, t),
                &mut y,
                &o_m,
                &mut vec![0.0; radau5_fd_work_len(2)],
                &mut [0; 6],
            )
            .unwrap();
            let err = (y[idx] - v).abs();
            assert!(err <= 1e-7 * v.abs() + 1e-9);
            mass_rep.rows += 1;
            mass_rep.worst = mass_rep.worst.max(err / (o_m.atol + o_m.rtol * v.abs()));

            let mut y = vec![1.0, -0.5];
            radau5_mass_fd(
                idx1_f,
                &mass,
                (0.0, t),
                &mut y,
                &o_m,
                &mut vec![0.0; radau5_fd_work_len(2)],
                &mut [0; 6],
            )
            .unwrap();
            let err = (y[idx] - v).abs();
            assert!(err <= 1e-6 * v.abs() + 1e-8);
            mass_fd_rep.rows += 1;
            mass_fd_rep.worst = mass_fd_rep.worst.max(err / (o_m.atol + o_m.rtol * v.abs()));
        }
        (mass_rep, mass_fd_rep)
    }

    fn replay_radau5_family(text: &str) -> (Report, Report, Report, Report) {
        let (mut rad, mut fd_rep) = (Report::default(), Report::default());
        replay_radau5_stiff(text, &mut rad, &mut fd_rep);
        let o_rob = opts64(1e-10, 1e-14);
        for (t, idx, v) in tab_rows(text, "robertson") {
            let mut y = vec![1.0, 0.0, 0.0];
            radau5(
                rob,
                rob_jac,
                0.0,
                t,
                &mut y,
                &o_rob,
                &mut vec![0.0; radau5_work_len(3)],
                &mut [0; 9],
            )
            .unwrap();
            let err = (y[idx] - v).abs();
            assert!(err <= 1e-6 * v.abs() + 1e-12);
            rad.rows += 1;
            rad.worst = rad.worst.max(err / (o_rob.atol + o_rob.rtol * v.abs()));
        }
        let o_rob_x = opts64(1e-9, 1e-13);
        for (t, idx, v) in tab_rows(text, "robertson_x") {
            let mut y = vec![1.0, 0.0, 0.0];
            radau5(
                rob,
                rob_jac,
                0.0,
                t,
                &mut y,
                &o_rob_x,
                &mut vec![0.0; radau5_work_len(3)],
                &mut [0; 9],
            )
            .unwrap();
            assert!((y[idx] - v).abs() <= 1e-5 * v.abs() + 1e-11);
            rad.rows += 1;
            rad.x_rows += 1;
        }
        let o_vdp = opts64(1e-9, 1e-11);
        for (t, idx, v) in tab_rows(text, "vdp1000_x") {
            let mut y = vec![2.0, 0.0];
            radau5(
                vdp,
                vdp_jac,
                0.0,
                t,
                &mut y,
                &o_vdp,
                &mut vec![0.0; radau5_work_len(2)],
                &mut [0; 6],
            )
            .unwrap();
            assert!((y[idx] - v).abs() <= 1e-4 * v.abs() + 1e-6);
            rad.rows += 1;
            rad.x_rows += 1;
        }
        let (mass_rep, mass_fd_rep) = replay_radau5_mass(text);
        (rad, fd_rep, mass_rep, mass_fd_rep)
    }

    fn bdf_heat(text: &str, dense_rep: &mut Report, band_rep: &mut Report) {
        let n = 20;
        let dx = 1.0 / 21.0;
        let c = 1.0 / (dx * dx);
        let heat_f = move |_t: f64, y: &[f64], dy: &mut [f64]| {
            for i in 0..n {
                let l = if i > 0 { y[i - 1] } else { 0.0 };
                let r = if i + 1 < n { y[i + 1] } else { 0.0 };
                dy[i] = c * (l - 2.0 * y[i] + r);
            }
        };
        let y0: Vec<f64> = (0..n)
            .map(|i| (core::f64::consts::PI * f64::from(u32::try_from(i + 1).unwrap()) * dx).sin())
            .collect();
        let o_heat = opts64(1e-8, 1e-10);
        let (mut yb, mut yd) = (y0.clone(), y0);
        bdf_band(
            heat_f,
            move |_t, _y, ab| {
                for j in 0..n {
                    ab[2 + 4 * j] = -2.0 * c;
                    if j > 0 {
                        ab[1 + 4 * j] = c;
                    }
                    if j + 1 < n {
                        ab[3 + 4 * j] = c;
                    }
                }
            },
            (1, 1),
            (0.0, 0.1),
            &mut yb,
            &o_heat,
            &mut vec![0.0; bdf_band_work_len(n, 1, 1)],
            &mut vec![0; n],
        )
        .unwrap();
        bdf(
            heat_f,
            move |_t, _y, j| {
                j.fill(0.0);
                for i in 0..n {
                    j[i * n + i] = -2.0 * c;
                    if i > 0 {
                        j[i * n + i - 1] = c;
                    }
                    if i + 1 < n {
                        j[i * n + i + 1] = c;
                    }
                }
            },
            0.0,
            0.1,
            &mut yd,
            &o_heat,
            &mut vec![0.0; bdf_work_len(n)],
            &mut vec![0; n],
        )
        .unwrap();
        for (_, idx, v) in tab_rows(text, "heat") {
            let unit = o_heat.atol + o_heat.rtol * v.abs();
            let (eb, ed) = ((yb[idx] - v).abs(), (yd[idx] - v).abs());
            assert!(eb < 1e-6 && ed < 1e-6);
            dense_rep.rows += 1;
            dense_rep.worst = dense_rep.worst.max(ed / unit);
            band_rep.rows += 1;
            band_rep.worst = band_rep.worst.max(eb / unit);
        }
    }

    fn bdf_stiff(text: &str, bdf_rep: &mut Report) {
        let o_rob = opts64(1e-8, 1e-12);
        let mut yr = [1.0, 0.0, 0.0];
        bdf(
            rob,
            rob_jac,
            0.0,
            0.4,
            &mut yr,
            &o_rob,
            &mut vec![0.0; bdf_work_len(3)],
            &mut [0; 3],
        )
        .unwrap();
        for (_, idx, v) in tab_rows(text, "robertson") {
            let err = (yr[idx] - v).abs();
            assert!(err <= 1e-5 * v.abs() + 1e-10);
            bdf_rep.rows += 1;
            bdf_rep.worst = bdf_rep.worst.max(err / (o_rob.atol + o_rob.rtol * v.abs()));
        }
        let mut yrl = [1.0, 0.0, 0.0];
        bdf(
            rob,
            rob_jac,
            0.0,
            40.0,
            &mut yrl,
            &o_rob,
            &mut vec![0.0; bdf_work_len(3)],
            &mut [0; 3],
        )
        .unwrap();
        for (_, idx, v) in tab_rows(text, "robertson_x") {
            assert!((yrl[idx] - v).abs() <= 1e-4 * v.abs() + 1e-9);
            bdf_rep.rows += 1;
            bdf_rep.x_rows += 1;
        }
        let mut yv = [2.0, 0.0];
        bdf(
            vdp,
            vdp_jac,
            0.0,
            500.0,
            &mut yv,
            &opts64(1e-9, 1e-10),
            &mut vec![0.0; bdf_work_len(2)],
            &mut [0; 2],
        )
        .unwrap();
        for (_, idx, v) in tab_rows(text, "vdp1000_x") {
            assert!((yv[idx] - v).abs() <= 1e-3 * v.abs().max(1e-2));
            bdf_rep.rows += 1;
            bdf_rep.x_rows += 1;
        }
    }

    fn replay_bdf_family(text: &str) -> (Report, Report, Report) {
        let (mut bdf_rep, mut fd_rep, mut band_rep): (Report, Report, Report) = Default::default();
        let lin = |_t: f64, y: &[f64], dy: &mut [f64]| {
            dy[0] = -y[0] + y[1];
            dy[1] = 0.5 * y[0] - 2.0 * y[1];
        };
        let lin_j = |_t: f64, _: &[f64], j: &mut [f64]| j.copy_from_slice(&[-1.0, 1.0, 0.5, -2.0]);
        let o_lin = opts64(1e-8, 1e-12);
        let (mut a, mut b) = ([1.0, 2.0], [1.0, 2.0]);
        bdf(
            lin,
            lin_j,
            0.0,
            1.0,
            &mut a,
            &o_lin,
            &mut vec![0.0; bdf_work_len(2)],
            &mut [0; 2],
        )
        .unwrap();
        bdf_fd(
            lin,
            0.0,
            1.0,
            &mut b,
            &o_lin,
            &mut vec![0.0; bdf_fd_work_len(2)],
            &mut [0; 2],
        )
        .unwrap();
        for (t, idx, v) in tab_rows(text, "linear") {
            if (t - 1.0).abs() > 1e-9 {
                continue;
            }
            let unit = o_lin.atol + o_lin.rtol * v.abs();
            let (ea, eb) = ((a[idx] - v).abs(), (b[idx] - v).abs());
            assert!(ea < 1e-6 && eb < 1e-6);
            bdf_rep.rows += 1;
            bdf_rep.worst = bdf_rep.worst.max(ea / unit);
            fd_rep.rows += 1;
            fd_rep.worst = fd_rep.worst.max(eb / unit);
        }
        bdf_heat(text, &mut bdf_rep, &mut band_rep);
        bdf_stiff(text, &mut bdf_rep);
        (bdf_rep, fd_rep, band_rep)
    }

    fn append_linalg_and_rosenbrock(text: &mut String) {
        let (b64, b32) = (
            include_str!("data/band_lu.tsv"),
            include_str!("data/band_lu_f32.tsv"),
        );
        push(
            text,
            "band_lu_solve",
            "-",
            "f64",
            replay_band_lu_solve::<f64>(b64),
        );
        push(
            text,
            "band_lu_solve",
            "-",
            "f32",
            replay_band_lu_solve::<f32>(b32),
        );
        let (l64, l32) = (
            include_str!("data/lu_extras.tsv"),
            include_str!("data/lu_extras_f32.tsv"),
        );
        for name in ["band_lu_det", "lu_det", "lu_solve_transpose"] {
            push(text, name, "-", "f64", replay_lu_extra::<f64>(l64, name));
            push(text, name, "-", "f32", replay_lu_extra::<f32>(l32, name));
        }
        let (rc64, nm64) = replay_lu_rcond::<f64>(include_str!("data/lu_rcond.tsv"));
        let (rc32, nm32) = replay_lu_rcond::<f32>(include_str!("data/lu_rcond_f32.tsv"));
        push(text, "lu_rcond1", "-", "f64", rc64);
        push(text, "lu_rcond1", "-", "f32", rc32);
        push(text, "matrix_norm1", "-", "f64", nm64);
        push(text, "matrix_norm1", "-", "f32", nm32);
        let (fj64, fj32) = (
            include_str!("data/fd_jacobian.tsv"),
            include_str!("data/fd_jacobian_f32.tsv"),
        );
        push(
            text,
            "fd_jacobian",
            "-",
            "f64",
            replay_fd_jacobian::<f64>(fj64),
        );
        push(
            text,
            "fd_jacobian",
            "-",
            "f32",
            replay_fd_jacobian::<f32>(fj32),
        );
        let (ros_fd64, ros_fd32) = (
            include_str!("data/rosenbrock23_fd.tsv"),
            include_str!("data/rosenbrock23_fd_f32.tsv"),
        );
        push(
            text,
            "rosenbrock23_fd",
            "rosenbrock23",
            "f64",
            replay_rosenbrock23_fd::<f64>(ros_fd64),
        );
        push(
            text,
            "rosenbrock23_fd",
            "rosenbrock23",
            "f32",
            replay_rosenbrock23_fd::<f32>(ros_fd32),
        );
    }

    fn append_event_dir(text: &mut String) {
        let (ev64, ev32) = (
            include_str!("data/event_dir.tsv"),
            include_str!("data/event_dir_f32.tsv"),
        );
        push(
            text,
            "solve_event_dir",
            "bs23",
            "f64",
            replay_event_dir::<f64, 4>(ev64, &BS23, "bs23"),
        );
        push(
            text,
            "solve_event_dir",
            "bs23",
            "f32",
            replay_event_dir::<f32, 4>(ev32, &BS23, "bs23"),
        );
        push(
            text,
            "solve_event_dir",
            "dopri5",
            "f64",
            replay_event_dir::<f64, 7>(ev64, &DOPRI5, "dopri5"),
        );
        push(
            text,
            "solve_event_dir",
            "dopri5",
            "f32",
            replay_event_dir::<f32, 7>(ev32, &DOPRI5, "dopri5"),
        );
    }

    fn append_richardson(text: &mut String) {
        let (fr64, fr32) = (
            include_str!("data/fixed_richardson.tsv"),
            include_str!("data/fixed_richardson_f32.tsv"),
        );
        push(
            text,
            "solve_fixed_richardson",
            "bs23",
            "f64",
            replay_richardson::<f64, 4>(&BS23, fr64),
        );
        push(
            text,
            "solve_fixed_richardson",
            "bs23",
            "f32",
            replay_richardson::<f32, 4>(&BS23, fr32),
        );
        push(
            text,
            "solve_fixed_richardson",
            "euler",
            "f64",
            replay_richardson::<f64, 1>(&EULER, fr64),
        );
        push(
            text,
            "solve_fixed_richardson",
            "euler",
            "f32",
            replay_richardson::<f32, 1>(&EULER, fr32),
        );
        push(
            text,
            "solve_fixed_richardson",
            "heun",
            "f64",
            replay_richardson::<f64, 2>(&HEUN, fr64),
        );
        push(
            text,
            "solve_fixed_richardson",
            "heun",
            "f32",
            replay_richardson::<f32, 2>(&HEUN, fr32),
        );
        push(
            text,
            "solve_fixed_richardson",
            "rk38",
            "f64",
            replay_richardson::<f64, 4>(&RK38, fr64),
        );
        push(
            text,
            "solve_fixed_richardson",
            "rk38",
            "f32",
            replay_richardson::<f32, 4>(&RK38, fr32),
        );
        push(
            text,
            "solve_fixed_richardson",
            "rk4",
            "f64",
            replay_richardson::<f64, 4>(&RK4, fr64),
        );
        push(
            text,
            "solve_fixed_richardson",
            "rk4",
            "f32",
            replay_richardson::<f32, 4>(&RK4, fr32),
        );
    }

    fn append_integral_and_stiff(text: &mut String) {
        let (si64, si32) = (
            include_str!("data/solve_integral.tsv"),
            include_str!("data/solve_integral_f32.tsv"),
        );
        push(
            text,
            "solve_integral",
            "bs23",
            "f64",
            replay_solve_integral::<f64, 4>(si64, &BS23, "bs23"),
        );
        push(
            text,
            "solve_integral",
            "bs23",
            "f32",
            replay_solve_integral::<f32, 4>(si32, &BS23, "bs23"),
        );
        push(
            text,
            "solve_integral",
            "dopri5",
            "f64",
            replay_solve_integral::<f64, 7>(si64, &DOPRI5, "dopri5"),
        );
        push(
            text,
            "solve_integral",
            "dopri5",
            "f32",
            replay_solve_integral::<f32, 7>(si32, &DOPRI5, "dopri5"),
        );

        let d853 = include_str!("data/dop853.tsv");
        push(
            text,
            "dop853_solve",
            "dop853",
            "f64",
            replay_dop853_solve(d853),
        );
        push(
            text,
            "dop853_solve_dense",
            "dop853",
            "f64",
            replay_dop853_solve_dense(d853),
        );

        let rad = include_str!("data/radau5.tsv");
        push(
            text,
            "radau5_tableau",
            "radau5",
            "f64",
            replay_radau5_tableau::<f64>(rad),
        );
        push(
            text,
            "radau5_tableau",
            "radau5",
            "f32",
            replay_radau5_tableau::<f32>(rad),
        );
        let (rad_rep, rad_fd, mass_rep, mass_fd) = replay_radau5_family(rad);
        push(text, "radau5", "radau5", "f64", rad_rep);
        push(text, "radau5_fd", "radau5", "f64", rad_fd);
        push(text, "radau5_mass", "radau5", "f64", mass_rep);
        push(text, "radau5_mass_fd", "radau5", "f64", mass_fd);

        let (bdf_rep, bdf_fd_rep, band_rep) =
            replay_bdf_family(include_str!("data/bdf_reference.tab"));
        push(text, "bdf", "bdf", "f64", bdf_rep);
        push(text, "bdf_fd", "bdf", "f64", bdf_fd_rep);
        push(text, "bdf_band", "bdf", "f64", band_rep);
    }

    pub(super) fn append(text: &mut String) {
        append_linalg_and_rosenbrock(text);
        append_event_dir(text);
        append_richardson(text);
        append_integral_and_stiff(text);
    }
}
