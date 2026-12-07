//! SVERIF-2 checks: fresh oracle points (route O, `tests/sverif/generated/fresh_points.tsv`),
//! edge cases and properties of docs/sverif/dod.md. Tolerances follow the fixture rule
//! (`k * eps * scale`, k a power of two, or `k * (atol + rtol |o|)`).

mod common;

use ricemath_ode::linalg::{lu_det, lu_factor, lu_solve, lu_solve_transpose};
use ricemath_ode::{
    Accepted, BS23, CASH_KARP, DOPRI5, EULER, Error, Float, HEUN, MIDPOINT, Options, RALSTON, RK4,
    RK38, RKF45, SSPRK3, Tableau, error_norm, hermite, richardson_work_len, solve, solve_dense,
    solve_event, solve_fixed, solve_fixed_richardson, solve_with, step, work_len,
};

struct Row {
    function: String,
    method: String,
    problem: String,
    ins: Vec<String>,
    o: Vec<f64>,
    x: Vec<f64>,
}

fn rows(function: &str) -> Vec<Row> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let mut out = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        if c.first() != Some(&function) {
            continue;
        }
        out.push(Row {
            function: c[0].to_string(),
            method: c[1].to_string(),
            problem: c[2].to_string(),
            ins: c[3..9].iter().map(ToString::to_string).collect(),
            o: list(c[9]),
            x: list(c[10]),
        });
    }
    assert!(!out.is_empty(), "no rows for {function}");
    out
}

fn list(s: &str) -> Vec<f64> {
    s.split(';').map(|v| v.parse().expect("number")).collect()
}

fn vec_of<T: Float>(s: &str) -> Vec<T> {
    list(s).into_iter().map(T::from_f64).collect()
}

fn num<T: Float>(s: &str) -> T {
    T::from_f64(s.parse().expect("number"))
}

fn check(r: &Row, got: &[f64], tol: &[f64]) {
    assert_eq!(got.len(), r.o.len());
    assert_eq!(got.len(), r.x.len());
    for ((g, o), t) in got.iter().zip(&r.o).zip(tol) {
        assert!(
            (g - o).abs() <= *t,
            "{} {} {} {:?}: got {g}, oracle {o}, tol {t}",
            r.function,
            r.method,
            r.problem,
            r.ins
        );
    }
    for ((g, x), t) in got.iter().zip(&r.x).zip(tol) {
        assert!(
            (g - x).abs() <= 2.0 * t,
            "{} {}: got {g}, upstream {x}, bound {}",
            r.function,
            r.method,
            2.0 * t
        );
    }
}

fn error_norm_rows<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for r in rows("error_norm") {
        let v = error_norm(
            &vec_of::<T>(&r.ins[0]),
            &vec_of::<T>(&r.ins[1]),
            &vec_of::<T>(&r.ins[2]),
            num(&r.ins[3]),
            num(&r.ins[4]),
        );
        check(&r, &[v.to_f64()], &[32.0 * eps * r.o[0].abs()]);
    }
}

fn hermite_rows<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for r in rows("hermite") {
        let (t0, t1, t): (T, T, T) = (num(&r.ins[0]), num(&r.ins[1]), num(&r.ins[4]));
        let (y, f) = (vec_of::<T>(&r.ins[2]), vec_of::<T>(&r.ins[3]));
        let step = Accepted {
            t0,
            t1,
            y0: &y[0..1],
            y1: &y[1..2],
            f0: &f[0..1],
            f1: &f[1..2],
        };
        let mut out = [T::ZERO];
        hermite(&step, t, &mut out);
        let h = (t1 - t0).to_f64();
        let th = ((t - t0).to_f64() / h).abs();
        let scale = (y[0].to_f64().abs()
            + y[1].to_f64().abs()
            + h.abs() * (f[0].to_f64().abs() + f[1].to_f64().abs()))
            * (1.0 + th).powi(3);
        check(&r, &[out[0].to_f64()], &[32.0 * eps * scale]);
    }
}

fn lu_rows<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for r in rows("lu_solve") {
        let n: usize = r.ins[0].parse().expect("n");
        let mut a = vec_of::<T>(&r.ins[1]);
        let mut b = vec_of::<T>(&r.ins[2]);
        let mut p = vec![0usize; n];
        lu_factor(&mut a, n, &mut p).expect("factor");
        lu_solve(&a, n, &p, &mut b).expect("solve");
        let big = r.o.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let got: Vec<f64> = b.iter().map(|v| v.to_f64()).collect();
        check(
            &r,
            &got,
            &vec![256.0 * eps * f64::from(u32::try_from(n).unwrap()) * big; n],
        );
    }
}

fn rhs<T: Float>(problem: &str, y: &[T], dy: &mut [T]) {
    match problem {
        "decay" => dy[0] = -y[0],
        "oscillator" => {
            dy[0] = y[1];
            dy[1] = -y[0];
        }
        _ => dy[0] = y[0] * (T::ONE - y[0]),
    }
}

fn solve_run<T: Float, const S: usize>(tab: &Tableau<S>, r: &Row) {
    let floor = if T::EPSILON.to_f64() > 1e-10 {
        1e-4
    } else {
        0.0
    };
    let (rtol, atol) = (
        r.ins[1].parse::<f64>().unwrap().max(floor),
        r.ins[2].parse::<f64>().unwrap().max(floor * 1e-2),
    );
    let mut y = vec_of::<T>(&r.ins[3]);
    let n = y.len();
    let mut work = vec![T::ZERO; work_len(S, n)];
    let mut opts = Options::<T>::default();
    opts.rtol = T::from_f64(rtol);
    opts.atol = T::from_f64(atol);
    let p = r.problem.clone();
    solve(
        tab,
        |_t: T, y: &[T], dy: &mut [T]| rhs(&p, y, dy),
        T::ZERO,
        num(&r.ins[0]),
        &mut y,
        &opts,
        &mut work,
    )
    .expect("solve");
    let got: Vec<f64> = y.iter().map(|v| v.to_f64()).collect();
    let tol: Vec<f64> = r.o.iter().map(|o| 64.0 * (atol + rtol * o.abs())).collect();
    check(r, &got, &tol);
}

fn solve_rows<T: Float>() {
    for r in rows("solve") {
        match r.method.as_str() {
            "bs23" => solve_run::<T, 4>(&BS23, &r),
            "dopri5" => solve_run::<T, 7>(&DOPRI5, &r),
            "rkf45" => solve_run::<T, 6>(&RKF45, &r),
            _ => solve_run::<T, 6>(&CASH_KARP, &r),
        }
    }
}

#[test]
fn header_names_generator_date_and_mpmath() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let first = text.lines().next().unwrap();
    assert!(
        first.starts_with("# generator: tools/sverif/fresh_points.py 20"),
        "{first}"
    );
    assert!(
        first.contains(" mpmath 1.") && first.contains(" upstream "),
        "{first}"
    );
}

#[test]
fn fresh_error_norm_f64() {
    error_norm_rows::<f64>();
}
#[test]
fn fresh_error_norm_f32() {
    error_norm_rows::<f32>();
}
#[test]
fn fresh_hermite_f64() {
    hermite_rows::<f64>();
}
#[test]
fn fresh_hermite_f32() {
    hermite_rows::<f32>();
}
#[test]
fn fresh_lu_solve_f64() {
    lu_rows::<f64>();
}
#[test]
fn fresh_lu_solve_f32() {
    lu_rows::<f32>();
}
#[test]
fn fresh_solve_f64() {
    solve_rows::<f64>();
}
#[test]
fn fresh_solve_f32() {
    solve_rows::<f32>();
}

// ---- fresh core rows: step, tableaus, fixed steps, effective-tolerance solves, LU extras ----

fn rhs_t<T: Float>(problem: &str, t: T, y: &[T], dy: &mut [T]) {
    let half = T::from_f64(0.5);
    match problem {
        "decay" => dy[0] = -y[0],
        "oscillator" => {
            dy[0] = y[1];
            dy[1] = -y[0];
        }
        "logistic" => dy[0] = y[0] * (T::ONE - y[0]),
        "gaussian" => dy[0] = -(T::from_f64(2.0) * t) * y[0],
        "forced" => dy[0] = t.cos() - y[0],
        "rotdecay" => {
            dy[0] = -half * y[0] + T::from_f64(2.0) * y[1];
            dy[1] = T::from_f64(-2.0) * y[0] - half * y[1];
        }
        _ => panic!("unknown problem {problem}"),
    }
}

/// Run `$f::<T, S>(&TAB, $r)` for the tableau named by the row (all 11 tableaus).
macro_rules! by_tableau {
    ($f:ident, $t:ty, $r:expr $(, $arg:expr)*) => {
        match $r.method.as_str() {
            "bs23" => $f::<$t, 4>(&BS23, $r $(, $arg)*),
            "dopri5" => $f::<$t, 7>(&DOPRI5, $r $(, $arg)*),
            "rkf45" => $f::<$t, 6>(&RKF45, $r $(, $arg)*),
            "cash_karp" => $f::<$t, 6>(&CASH_KARP, $r $(, $arg)*),
            "rk4" => $f::<$t, 4>(&RK4, $r $(, $arg)*),
            "euler" => $f::<$t, 1>(&EULER, $r $(, $arg)*),
            "midpoint" => $f::<$t, 2>(&MIDPOINT, $r $(, $arg)*),
            "heun" => $f::<$t, 2>(&HEUN, $r $(, $arg)*),
            "ralston" => $f::<$t, 2>(&RALSTON, $r $(, $arg)*),
            "ssprk3" => $f::<$t, 3>(&SSPRK3, $r $(, $arg)*),
            "rk38" => $f::<$t, 4>(&RK38, $r $(, $arg)*),
            other => panic!("unknown tableau {other}"),
        }
    };
}

fn tableau_run<T: Float, const S: usize>(tab: &Tableau<S>, r: &Row) {
    let _ = T::EPSILON; // T is fixed by the macro; the orders do not depend on it.
    // o and x hold the exact order and the embedded order of the generator.
    assert_eq!(f64::from(tab.order), r.o[0], "{}", r.method);
    assert_eq!(f64::from(tab.error_order), r.o[1], "{}", r.method);
    assert_eq!(tab.stages().to_string(), r.ins[0], "{}", r.method);
    assert_eq!(u8::from(tab.fsal).to_string(), r.ins[1], "{}", r.method);
}

#[test]
fn fresh_tableau_orders_cover_all_eleven() {
    let all = rows("tableau");
    assert_eq!(all.len(), 11);
    for r in &all {
        by_tableau!(tableau_run, f64, r);
    }
}

fn step_run<T: Float, const S: usize>(tab: &Tableau<S>, r: &Row) {
    let eps = T::EPSILON.to_f64();
    let (t, h): (T, T) = (num(&r.ins[0]), num(&r.ins[1]));
    let y = vec_of::<T>(&r.ins[2]);
    let n = y.len();
    let (mut k, mut y_new, mut err) = (vec![T::ZERO; S * n], vec![T::ZERO; n], vec![T::ZERO; n]);
    let p = r.problem.clone();
    let mut f = |tt: T, yy: &[T], dy: &mut [T]| rhs_t(&p, tt, yy, dy);
    f(t, &y, &mut k[..n]); // the first stage is the caller's
    step(tab, &mut f, t, h, &y, &mut k, &mut y_new, &mut err).expect("step");
    let ysum: f64 = y.iter().map(|v| v.to_f64().abs()).sum();
    let hh = h.to_f64().abs();
    let mut got: Vec<f64> = y_new.iter().map(|v| v.to_f64()).collect();
    got.extend(err.iter().map(|v| v.to_f64()));
    let mut tol = vec![64.0 * eps * (1.0 + ysum) * (1.0 + hh); n];
    tol.extend(vec![64.0 * eps * hh * (1.0 + ysum); n]);
    check(r, &got, &tol);
}

fn step_rows<T: Float>() {
    let all = rows("step");
    assert_eq!(all.len(), 33);
    for r in &all {
        by_tableau!(step_run, T, r);
    }
}
#[test]
fn fresh_step_f64() {
    step_rows::<f64>();
}
#[test]
fn fresh_step_f32() {
    step_rows::<f32>();
}

fn fixed_run<T: Float, const S: usize>(tab: &Tableau<S>, r: &Row) {
    let eps = T::EPSILON.to_f64();
    let mut y = vec_of::<T>(&r.ins[2]);
    let steps: u32 = r.ins[1].parse().expect("steps");
    let mut work = vec![T::ZERO; work_len(S, y.len())];
    let p = r.problem.clone();
    solve_fixed(
        tab,
        |t: T, yy: &[T], dy: &mut [T]| rhs_t(&p, t, yy, dy),
        T::ZERO,
        num(&r.ins[0]),
        steps,
        &mut y,
        &mut work,
    )
    .expect("solve_fixed");
    let got: Vec<f64> = y.iter().map(|v| v.to_f64()).collect();
    let tol: Vec<f64> = list(&r.ins[3]).iter().map(|s| 64.0 * eps * s).collect();
    check(r, &got, &tol);
}

fn fixed_rows<T: Float>() {
    let all = rows("fixed");
    assert_eq!(all.len(), 42);
    for r in &all {
        by_tableau!(fixed_run, T, r);
    }
}
#[test]
fn fresh_fixed_f64() {
    fixed_rows::<f64>();
}
#[test]
fn fresh_fixed_f32() {
    fixed_rows::<f32>();
}

fn eff_run<T: Float, const S: usize>(tab: &Tableau<S>, r: &Row, tag: &str) {
    if r.ins[4] != tag {
        return;
    }
    let eps = T::EPSILON.to_f64();
    // The generator ran SciPy with these very values: no floor is applied here.
    let (rtol, atol) = (
        r.ins[1].parse::<f64>().unwrap(),
        r.ins[2].parse::<f64>().unwrap(),
    );
    let mut y = vec_of::<T>(&r.ins[3]);
    let mut work = vec![T::ZERO; work_len(S, y.len())];
    let mut opts = Options::<T>::default();
    opts.rtol = T::from_f64(rtol);
    opts.atol = T::from_f64(atol);
    let p = r.problem.clone();
    solve(
        tab,
        |t: T, yy: &[T], dy: &mut [T]| rhs_t(&p, t, yy, dy),
        T::ZERO,
        num(&r.ins[0]),
        &mut y,
        &opts,
        &mut work,
    )
    .expect("solve");
    let got: Vec<f64> = y.iter().map(|v| v.to_f64()).collect();
    let tol: Vec<f64> =
        r.o.iter()
            .map(|o| 64.0 * (atol + rtol * o.abs()) + 64.0 * eps * o.abs())
            .collect();
    check(r, &got, &tol);
}

fn eff_rows<T: Float>(tag: &str) {
    let all = rows("solve_eff");
    assert_eq!(all.len(), 144);
    for r in &all {
        by_tableau!(eff_run, T, r, tag);
    }
}
#[test]
fn fresh_solve_effective_tolerance_f64() {
    eff_rows::<f64>("f64");
}
#[test]
fn fresh_solve_effective_tolerance_f32() {
    eff_rows::<f32>("f32");
}

fn lu_extra_rows<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for r in rows("lu_det") {
        let n: usize = r.ins[0].parse().expect("n");
        let mut a = vec_of::<T>(&r.ins[1]);
        let mut p = vec![0usize; n];
        lu_factor(&mut a, n, &mut p).expect("factor");
        let d = lu_det(&a, n, &p).expect("det").to_f64();
        let nn = f64::from(u32::try_from(n).unwrap());
        check(&r, &[d], &[256.0 * eps * nn * nn * r.o[0].abs()]);
    }
    for r in rows("lu_solve_t") {
        let n: usize = r.ins[0].parse().expect("n");
        let mut a = vec_of::<T>(&r.ins[1]);
        let mut b = vec_of::<T>(&r.ins[2]);
        let mut p = vec![0usize; n];
        lu_factor(&mut a, n, &mut p).expect("factor");
        lu_solve_transpose(&a, n, &p, &mut b).expect("solve");
        let big = r.o.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let got: Vec<f64> = b.iter().map(|v| v.to_f64()).collect();
        check(
            &r,
            &got,
            &vec![256.0 * eps * f64::from(u32::try_from(n).unwrap()) * big; n],
        );
    }
}
#[test]
fn fresh_lu_extras_f64() {
    lu_extra_rows::<f64>();
}
#[test]
fn fresh_lu_extras_f32() {
    lu_extra_rows::<f32>();
}

fn decay<T: Float>(_t: T, y: &[T], dy: &mut [T]) {
    dy[0] = -y[0];
}

#[test]
fn d3_6_solve_with_equal_times_keeps_y() {
    let mut y = [1.5f64];
    let mut w = vec![0.0; work_len(7, 1)];
    let s = solve(
        &DOPRI5,
        decay,
        2.0,
        2.0,
        &mut y,
        &Options::default(),
        &mut w,
    )
    .unwrap();
    assert_eq!(y[0], 1.5);
    assert_eq!(s.steps, 0);
}

#[test]
fn d3_1_solve_non_finite_t1_is_invalid_input() {
    for t1 in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut y = [1.0f64];
        let mut w = vec![0.0; work_len(7, 1)];
        let e = solve(&DOPRI5, decay, 0.0, t1, &mut y, &Options::default(), &mut w).unwrap_err();
        assert!(matches!(e, Error::InvalidInput { name: "t1", .. }), "{e:?}");
    }
}

#[test]
fn d3_4_first_bad_argument_is_named() {
    let mut y = [f64::NAN];
    let mut w = vec![0.0; work_len(7, 1)];
    let e = solve(
        &DOPRI5,
        decay,
        f64::NAN,
        1.0,
        &mut y,
        &Options::default(),
        &mut w,
    )
    .unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "t0", .. }), "{e:?}");
}

#[test]
fn d3_8_too_many_steps_reports_t_inside_span() {
    let mut y = [1.0f64];
    let mut w = vec![0.0; work_len(7, 1)];
    let mut o = Options::<f64>::default();
    o.max_steps = 1;
    o.rtol = 1e-10;
    o.atol = 1e-12;
    match solve(&DOPRI5, decay, 0.0, 50.0, &mut y, &o, &mut w) {
        Err(Error::TooManySteps { t }) => assert!(t > 0.0 && t < 50.0, "{t}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn d2_25_work_slice_one_short_is_invalid_input() {
    let mut y = [1.0f64, 0.0];
    let mut w = vec![0.0; work_len(7, 2) - 1];
    let f = |_t: f64, y: &[f64], dy: &mut [f64]| {
        dy[0] = y[1];
        dy[1] = -y[0];
    };
    let e = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &Options::default(), &mut w).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { .. }), "{e:?}");
    assert_eq!(work_len(7, 2), 18);
}

#[test]
fn d3_11_singular_matrix_names_zero_pivot_column() {
    let mut a = [1.0f64, 2.0, 2.0, 4.0];
    let mut p = [0usize; 2];
    assert_eq!(
        lu_factor(&mut a, 2, &mut p),
        Err(Error::SingularMatrix { column: 1 })
    );
}

#[test]
fn d4_13_lu_det_changes_sign_with_row_swap() {
    let m = [3.0f64, 1.0, 2.0, 5.0, 4.0, 1.0, 0.5, 2.0, 7.0];
    let sw = [5.0f64, 4.0, 1.0, 3.0, 1.0, 2.0, 0.5, 2.0, 7.0];
    let det = |mut a: [f64; 9]| {
        let mut p = [0usize; 3];
        lu_factor(&mut a, 3, &mut p).unwrap();
        lu_det(&a, 3, &p).unwrap()
    };
    assert!((det(m) + det(sw)).abs() <= 1e-13 * det(m).abs());
}

#[test]
fn d3_13_hermite_equal_nodes_gives_nan() {
    let (y0, y1, f0, f1) = ([1.0f64], [2.0f64], [0.5f64], [0.5f64]);
    let step = Accepted {
        t0: 1.0,
        t1: 1.0,
        y0: &y0,
        y1: &y1,
        f0: &f0,
        f1: &f1,
    };
    let mut out = [0.0];
    hermite(&step, 1.0, &mut out);
    assert!(out[0].is_nan());
}

#[test]
fn d4_14_error_norm_zero_scale_and_symmetry() {
    let (y0, y1) = ([1.0f64, -2.0], [1.5f64, 2.5]);
    assert_eq!(error_norm(&[0.0, 0.0], &y0, &y1, 1e-6, 1e-3), 0.0);
    let a = error_norm(&[1e-4, 2e-4], &y0, &y1, 1e-6, 1e-3);
    let b = error_norm(&[1e-4, 2e-4], &y1, &y0, 1e-6, 1e-3);
    let c = error_norm(&[2e-4, 4e-4], &y0, &y1, 1e-6, 1e-3);
    assert_eq!(a, b);
    assert!((c - 2.0 * a).abs() <= 4.0 * f64::EPSILON * c);
}

#[test]
fn d4_17_solve_is_deterministic() {
    let run = || {
        let mut y = [1.0f64];
        let mut w = vec![0.0; work_len(7, 1)];
        let s = solve(
            &DOPRI5,
            decay,
            0.0,
            3.0,
            &mut y,
            &Options::default(),
            &mut w,
        )
        .unwrap();
        (y[0].to_bits(), s)
    };
    assert_eq!(run(), run());
}

/// Camel case of a C name: `lu_rcond1` gives `LuRcond1`.
fn camel(name: &str) -> String {
    name.split('_')
        .map(|w| {
            w.chars()
                .next()
                .map(|c| c.to_ascii_uppercase().to_string() + &w[1..])
                .unwrap_or_default()
        })
        .collect()
}

#[test]
fn d5_9_go_cgo_has_every_c_function() {
    let root = env!("CARGO_MANIFEST_DIR");
    let header = std::fs::read_to_string(format!("{root}/capi/include/ricemath_ode.h")).unwrap();
    let cgo = std::fs::read_to_string(format!("{root}/go/cgo/odecgo.go")).unwrap();
    let mut missing = Vec::new();
    for part in header.split("rm_ode_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if !part[name.len()..].starts_with('(') || name.ends_with("_f32") {
            continue;
        }
        let go = camel(&name);
        if !cgo.contains(&format!("func {go}("))
            && !cgo.contains(&format!("func {go}["))
            && !missing.contains(&go)
        {
            missing.push(go);
        }
    }
    assert!(missing.is_empty(), "go/cgo lacks: {missing:?}");
}

#[test]
fn upstream_values_are_present_and_header_names_scipy() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let header = text.lines().next().unwrap();
    assert!(header.contains(" scipy "), "{header}");
    assert!(!header.contains("scipy none"), "{header}");
    for (function, count) in [
        ("error_norm", 12),
        ("hermite", 7),
        ("lu_solve", 5),
        ("solve", 48),
    ] {
        assert_eq!(rows(function).len(), count);
        for line in text.lines().filter(|line| line.starts_with(function)) {
            let columns: Vec<_> = line.split('\t').collect();
            assert_eq!(columns.len(), 11);
            assert!(list(columns[10]).iter().all(|v| v.is_finite()));
            assert_eq!(list(columns[9]).len(), list(columns[10]).len());
        }
    }
}

fn decay_jac<T: Float>(_: T, _: &[T], jy: &mut [T], jt: &mut [T]) {
    jy[0] = -T::ONE;
    jt[0] = T::ZERO;
}

// The 14 finite-time APIs share the same problem so each input can be varied alone.
fn time_call<T: Float>(
    kind: usize,
    time: (T, T),
    opts: &Options<T>,
    len: usize,
) -> Result<(), Error<T>> {
    use ricemath_ode::dense::{solve_dense, solve_integral};
    use ricemath_ode::event::{EventOptions, solve_event, solve_event_dir};
    use ricemath_ode::fixed::{solve_fixed, solve_fixed_richardson};
    use ricemath_ode::rosenbrock23::{
        fd_jacobian, rosenbrock23, rosenbrock23_fd, rosenbrock23_step,
    };
    let (t0, t1) = time;
    let mut y = [T::ONE];
    let mut w = vec![T::ZERO; len];
    let (mut out, mut aux) = ([T::ZERO; 2], [T::ZERO]);
    let mut piv = [0];
    let mut f = decay::<T>;
    let mut jac = decay_jac::<T>;
    let g = |_: T, y: &[T]| y[0] - T::HALF;
    let event_opts = EventOptions::new(opts);
    match kind {
        0 => step(&DOPRI5, &mut f, t0, t1, &y, &mut w, &mut aux, &mut out[..1]),
        1 => solve(&DOPRI5, f, t0, t1, &mut y, opts, &mut w).map(|_| ()),
        2 => solve_with(&DOPRI5, f, t0, t1, &mut y, opts, &mut w, |_| false).map(|_| ()),
        3 => solve_fixed(&DOPRI5, f, t0, t1, 4, &mut y, &mut w).map(|_| ()),
        4 => solve_fixed_richardson(&DOPRI5, f, t0, t1, 4, &mut y, &mut aux, &mut w).map(|_| ()),
        5 => solve_dense(&DOPRI5, f, t0, &mut y, &[t1], &mut aux, opts, &mut w).map(|_| ()),
        6 => solve_integral(&DOPRI5, f, t0, t1, &mut y, &mut aux, opts, &mut w).map(|_| ()),
        7 => solve_event(&DOPRI5, f, g, t0, t1, &mut y, opts, &mut w).map(|_| ()),
        8 => solve_event_dir(&DOPRI5, f, g, t0, t1, &mut y, &event_opts, &mut w).map(|_| ()),
        9 => rosenbrock23_step(&mut f, &mut jac, t0, t1, &y, &mut out, &mut w, &mut piv),
        10 => rosenbrock23(f, jac, t0, t1, &mut y, opts, &mut w, &mut piv).map(|_| ()),
        11 => rosenbrock23_fd(f, t0, t1, &mut y, opts, &mut w, &mut piv).map(|_| ()),
        12 => fd_jacobian(&mut f, t0, &y, &[-T::ONE], &mut aux, &mut out[..1], &mut w),
        _ => {
            ricemath_ode::initial_step(&mut f, t0, t1, &y, &[-T::ONE], 4, opts, &mut w).map(|_| ())
        }
    }
}

fn nonfinite_times<T: Float>() {
    for kind in 0..14 {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for input in 0..if kind == 12 { 1 } else { 2 } {
                let mut time = (T::ZERO, T::ONE);
                if input == 0 {
                    time.0 = T::from_f64(bad);
                } else {
                    time.1 = T::from_f64(bad);
                }
                let result = time_call(kind, time, &Options::default(), 64);
                let name = if input == 0 {
                    if [0, 9, 12].contains(&kind) {
                        "t"
                    } else {
                        "t0"
                    }
                } else if [0, 9].contains(&kind) {
                    "h"
                } else if kind == 5 {
                    "t_out"
                } else {
                    "t1"
                };
                assert!(
                    matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name),
                    "API {kind}, input {input}: {result:?}"
                );
            }
        }
    }
}

#[test]
fn d3_1_d3_2_all_time_apis_reject_nonfinite_times() {
    nonfinite_times::<f64>();
    nonfinite_times::<f32>();
}

fn nonfinite_options<T: Float>() {
    for kind in [1, 2, 5, 6, 7, 8, 10, 11, 13] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for name in ["rtol", "atol", "first_step", "max_step"] {
                if name == "max_step" && bad == f64::INFINITY {
                    continue; // Positive infinity is explicitly permitted for max_step.
                }
                let mut options = Options::default();
                let value = T::from_f64(bad);
                match name {
                    "rtol" => options.rtol = value,
                    "atol" => options.atol = value,
                    "first_step" => options.first_step = value,
                    _ => options.max_step = value,
                }
                let result = time_call(kind, (T::ZERO, T::ONE), &options, 64);
                assert!(
                    matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name),
                    "API {kind}, {name}: {result:?}"
                );
            }
        }
    }
}

#[test]
fn d3_1_d3_2_option_apis_reject_nonfinite_finite_only_options() {
    nonfinite_options::<f64>();
    nonfinite_options::<f32>();
}

#[test]
fn d2_25_work_lengths_accept_exact_and_reject_one_short() {
    use ricemath_ode::linalg::{band_len, band_lu_factor};
    use ricemath_ode::rosenbrock23::{rosenbrock23_fd_work_len, rosenbrock23_work_len};
    use richardson_work_len;
    for n in [1, 2, 5] {
        assert_eq!(work_len(7, n), 9 * n);
        assert_eq!(rosenbrock23_work_len(n), n * n + 9 * n);
        assert_eq!(rosenbrock23_fd_work_len(n), n * n + 12 * n);
        for (kl, ku) in [(0, 0), (1, 0), (0, 1), (2, 1)] {
            let len = band_len(n, kl, ku);
            assert_eq!(len, (2 * kl + ku + 1) * n);
            let mut a = vec![0.0f64; len];
            for column in a.chunks_exact_mut(2 * kl + ku + 1) {
                column[kl + ku] = 1.0;
            }
            let mut pivots = vec![0; n];
            band_lu_factor(&mut a, n, kl, ku, &mut pivots).unwrap();
            assert!(matches!(
                band_lu_factor(&mut a[..len - 1], n, kl, ku, &mut pivots),
                Err(Error::InvalidInput { .. })
            ));
        }
    }
    for kind in 0..14 {
        let len = match kind {
            0 => 7,
            4 => richardson_work_len(7, 1),
            7..=10 => 10,
            11 => 13,
            12 | 13 => 2,
            _ => 9,
        };
        for actual in [len, len - 1] {
            let result = time_call(kind, (0.0f64, 1.0), &Options::default(), actual);
            if actual == len {
                assert!(result.is_ok(), "API {kind}, exact {len}: {result:?}");
            } else {
                assert!(
                    matches!(result, Err(Error::InvalidInput { .. })),
                    "API {kind}, short: {result:?}"
                );
            }
        }
    }
}

#[test]
fn d3_11_dense_and_band_solve_report_zero_pivot() {
    use ricemath_ode::linalg::{band_lu_factor, lu_solve_transpose};
    let a = [1.0f64, 2.0, 2.0, 0.0]; // Factored storage with U[1,1] = 0.
    assert_eq!(
        lu_solve_transpose(&a, 2, &[0, 1], &mut [1.0, 2.0]),
        Err(Error::SingularMatrix { column: 1 })
    );
    let mut ab = [0.0f64, 0.0, 1.0, 2.0, 0.0, 2.0, 4.0, 0.0];
    assert_eq!(
        band_lu_factor(&mut ab, 2, 1, 1, &mut [0; 2]),
        Err(Error::SingularMatrix { column: 1 })
    );
}

#[test]
fn d3_11_rosenbrock_drivers_report_singular_w() {
    use ricemath_ode::rosenbrock23::{rosenbrock23, rosenbrock23_fd};
    let d = 1.0 / (2.0 + libm::sqrt(2.0));
    let slope = 1.0 / d;
    let f = |_: f64, y: &[f64], out: &mut [f64]| out[0] = slope * y[0];
    let jac = |_: f64, _: &[f64], jy: &mut [f64], jt: &mut [f64]| {
        jy[0] = slope;
        jt[0] = 0.0;
    };
    let mut options = Options::default();
    options.first_step = 1.0;
    for finite_difference in [false, true] {
        let mut y = [0.0];
        let mut w = [0.0; 13];
        let result = if finite_difference {
            rosenbrock23_fd(f, 0.0, 2.0, &mut y, &options, &mut w, &mut [0])
        } else {
            rosenbrock23(f, jac, 0.0, 2.0, &mut y, &options, &mut w, &mut [0])
        };
        assert_eq!(result, Err(Error::SingularMatrix { column: 0 }));
    }
}

#[test]
fn d3_11_dense_solve_zero_diagonal_finding() {
    assert_eq!(
        lu_solve(&[1.0f64, 0.0, 0.0, 0.0], 2, &[0, 1], &mut [1.0, 2.0]),
        Err(Error::SingularMatrix { column: 1 })
    );
}

#[test]
fn d3_11_band_solve_zero_diagonal_finding() {
    assert_eq!(
        ricemath_ode::linalg::band_lu_solve(&[1.0f64, 0.0], 2, 0, 0, &[0, 1], &mut [1.0, 2.0]),
        Err(Error::SingularMatrix { column: 1 })
    );
}

#[test]
fn replay_error_norm_f64_and_f32() {
    fn norm<T: Float>(c: &common::Case) -> Result<common::Outcome<T>, Error<T>> {
        let v = c.list::<T>();
        if v.len() != 6 {
            return Err(Error::InvalidInput {
                name: "extra",
                reason: "expected six norm inputs",
            });
        }
        Ok(common::Outcome {
            values: vec![error_norm(
                &v[..2],
                &v[2..4],
                &v[4..6],
                c.options::<T>().atol,
                c.options::<T>().rtol,
            )],
            steps: None,
        })
    }
    assert_eq!(common::replay::<f64, _>("error_norm", "-", norm).rows, 23);
    assert_eq!(common::replay::<f32, _>("error_norm", "-", norm).rows, 23);
}

/// Given the recheck report, when regression results are recorded, then closures and open failures agree.
#[test]
fn recheck_report_matches_regression_findings() {
    let report = include_str!("../docs/sverif/report.md");
    for id in ["F1", "F2", "F3", "F6", "F7"] {
        assert!(
            report.contains(&format!("{id} (closed")),
            "{id} must record its closure"
        );
    }
    assert!(report.contains("F4 (open"), "F4 must retain its evidence");
    let source = include_str!("sverif.rs");
    for line in source.lines().filter(|line| line.starts_with("#[ignore =")) {
        let id = line
            .split("SVERIF ")
            .nth(1)
            .unwrap()
            .split(':')
            .next()
            .unwrap();
        assert!(
            report.contains(&format!("{id} (open")),
            "unreported ignored test: {id}"
        );
    }
    let footer: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(footer.len(), 4);
    assert_eq!(footer[0], "SVERIF:");
    assert!(["A", "B", "C", "D", "F"].contains(&footer[1]));
    assert_eq!(footer[2].len(), 10);
    assert_eq!(footer[3].len(), 40);
    assert!(footer[3].chars().all(|c| c.is_ascii_hexdigit()));
}

fn function_doc<'a>(source: &'a str, name: &str) -> &'a str {
    let before = source.split(&format!("\npub fn {name}<")).next().unwrap();
    let start = before.rfind("\n}\n").map_or(0, |i| i + 3);
    &before[start..]
}

#[test]
fn d6_2_lu_factor_documents_units_and_citation() {
    let doc = function_doc(include_str!("../src/linalg.rs"), "lu_factor");
    assert!(doc.contains("read:") && doc.contains("units"), "{doc}");
}

#[test]
fn d6_3_richardson_documents_f32_computation() {
    let doc = function_doc(include_str!("../src/fixed.rs"), "solve_fixed_richardson");
    assert!(doc.contains("f32") && doc.contains("caller"), "{doc}");
}

#[test]
fn d6_4_integral_has_runnable_example() {
    let doc = function_doc(include_str!("../src/dense.rs"), "solve_integral");
    assert!(doc.contains("/// ```"), "{doc}");
}

/// Given every spec citation, when PROVENANCE.md is read, then each source is named and no locator is given.
#[test]
fn d6_5_spec_citations_are_in_provenance() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let provenance = std::fs::read_to_string(root.join("PROVENANCE.md")).unwrap();
    let mut checked = 0;
    for entry in std::fs::read_dir(root.join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            let t = line.trim();
            if let Some(locator) = t.strip_prefix("locator:") {
                let locator = locator.trim().trim_matches('"');
                assert!(
                    locator == "missing" || locator.starts_with("route X"),
                    "{}: locator {locator}",
                    path.display()
                );
            }
            let Some(source) = t.strip_prefix("- source:") else {
                continue;
            };
            let source = source.trim().trim_matches('"');
            if source.contains("no source text read") {
                continue;
            }
            let key = if source.contains("Hermite") {
                "Hermite"
            } else {
                source
                    .split(',')
                    .next()
                    .unwrap()
                    .split(" (")
                    .next()
                    .unwrap()
            };
            assert!(
                provenance.contains(key),
                "{}: {key} not in PROVENANCE.md",
                path.display()
            );
            checked += 1;
        }
    }
    assert!(checked >= 20, "checked only {checked} citations");
}

/// Given the five criterion defects, when the report is read, then each original statement stays in
/// dod.md and the report gives its contract-based disposition.
#[test]
fn f4_criterion_defects_keep_original_text_with_dispositions() {
    let dod = include_str!("../docs/sverif/dod.md");
    let report = include_str!("../docs/sverif/report.md");
    let section = report
        .split("## Contract dispositions")
        .nth(1)
        .expect("disposition section")
        .split("\n## ")
        .next()
        .unwrap();
    for id in ["D1.21", "D2.24", "D3.5", "D3.20", "D7.5"] {
        assert!(
            dod.contains(&format!("| {id} |")),
            "{id} original text missing"
        );
        assert!(
            section.contains(&format!("| {id} |")),
            "{id} disposition missing"
        );
    }
    assert!(report.contains("F8 (resolved"));
}

/// Given the three mutant reports, when read, then each names a test file that exists.
#[test]
fn mutant_reports_name_existing_tests() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (doc, test) in [
        (
            "docs/mutants/1-linalg-control.md",
            "tests/mutants_1_linalg_control.rs",
        ),
        (
            "docs/mutants/2-dense-options.md",
            "tests/mutants_2_dense_options.rs",
        ),
        (
            "docs/mutants/3-event-control.md",
            "tests/mutants_3_event_control.rs",
        ),
    ] {
        assert!(
            std::fs::metadata(root.join(doc)).unwrap().len() > 0,
            "{doc}"
        );
        assert!(root.join(test).is_file(), "{test}");
    }
}

/// Given the D3.20 growth case, when either precision solves it, then both results are finite.
#[test]
fn d3_20_growth_case_is_finite_in_both_precisions() {
    fn run<T: Float>() {
        let mut y = [T::from_f64(1e30)];
        let mut w = [T::ZERO; 9];
        solve(
            &DOPRI5,
            |_, y, dy| dy[0] = y[0],
            T::ZERO,
            T::from_f64(10.0),
            &mut y,
            &Options::default(),
            &mut w,
        )
        .unwrap();
        assert!(y[0].is_finite() && y[0] > T::from_f64(1e30));
    }
    run::<f32>();
    run::<f64>();
}

// ---- F4 core boundaries and properties (D1.10, D1.15, D3.2, D3.3, D3.17, D3.22, D4.x) ----

fn defaults_hold<T: Float>() {
    let o = Options::<T>::default();
    assert_eq!(o.rtol.to_f64(), T::from_f64(1e-3).to_f64());
    assert_eq!(o.atol.to_f64(), T::from_f64(1e-6).to_f64());
    assert_eq!(o.first_step.to_f64(), 0.0);
    assert!(o.max_step.to_f64().is_infinite() && o.max_step.to_f64() > 0.0);
    assert_eq!(o.max_steps, 100_000);
    assert_eq!(o.validate(), Ok(()));
}

#[test]
fn d1_10_default_options_every_field_both_precisions() {
    defaults_hold::<f64>();
    defaults_hold::<f32>();
}

#[test]
fn d1_15_every_time_api_instantiates_and_runs_in_both_precisions() {
    for kind in 0..14 {
        let t = (0.0, 0.5);
        let a = time_call::<f64>(kind, (t.0, t.1), &Options::default(), 64);
        let b = time_call::<f32>(kind, (0.0, 0.5), &Options::default(), 64);
        assert!(a.is_ok(), "f64 API {kind}: {a:?}");
        assert!(b.is_ok(), "f32 API {kind}: {b:?}");
    }
}

fn linalg_both<T: Float>() {
    use ricemath_ode::linalg::{lu_rcond1, lu_solve_transpose, matrix_norm1};
    let mut a = [
        T::from_f64(4.0),
        T::from_f64(1.0),
        T::from_f64(2.0),
        T::from_f64(3.0),
    ];
    let norm = matrix_norm1(&a, 2).unwrap();
    assert_eq!(norm.to_f64(), 6.0);
    let mut p = [0usize; 2];
    lu_factor(&mut a, 2, &mut p).unwrap();
    let mut b = [T::from_f64(1.0), T::from_f64(2.0)];
    lu_solve(&a, 2, &p, &mut b).unwrap();
    let mut bt = [T::from_f64(1.0), T::from_f64(2.0)];
    lu_solve_transpose(&a, 2, &p, &mut bt).unwrap();
    assert!(lu_det(&a, 2, &p).unwrap().to_f64() > 0.0);
    let mut w = [T::ZERO; 4];
    let rc = lu_rcond1(&a, 2, &p, norm, &mut w).unwrap();
    assert!(rc.to_f64() > 0.0 && rc.to_f64() <= 1.0 + 1e-6);
    // D3.22: negative anorm, non-finite anorm and a zero anorm are specified.
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let r = lu_rcond1(&a, 2, &p, T::from_f64(bad), &mut w);
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "anorm", .. })),
            "{r:?}"
        );
    }
    assert_eq!(lu_rcond1(&a, 2, &p, T::ZERO, &mut w).unwrap().to_f64(), 0.0);
}

#[test]
fn d1_15_d3_22_linalg_both_precisions_and_anorm_boundaries() {
    linalg_both::<f64>();
    linalg_both::<f32>();
}

fn nonfinite_state<T: Float>() {
    for kind in [1usize, 2, 3, 4, 7, 8, 10, 11] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut y = [T::from_f64(bad)];
            let mut w = vec![T::ZERO; 64];
            let mut aux = [T::ZERO];
            let mut piv = [0];
            let opts = Options::<T>::default();
            let g = |_: T, y: &[T]| y[0] - T::HALF;
            let eo = ricemath_ode::EventOptions::new(&opts);
            let (t0, t1) = (T::ZERO, T::ONE);
            let f = decay::<T>;
            let r = match kind {
                1 => solve(&DOPRI5, f, t0, t1, &mut y, &opts, &mut w).map(|_| ()),
                2 => solve_with(&DOPRI5, f, t0, t1, &mut y, &opts, &mut w, |_| false).map(|_| ()),
                3 => solve_fixed(&DOPRI5, f, t0, t1, 4, &mut y, &mut w).map(|_| ()),
                4 => solve_fixed_richardson(&DOPRI5, f, t0, t1, 4, &mut y, &mut aux, &mut w)
                    .map(|_| ()),
                7 => solve_event(&DOPRI5, f, g, t0, t1, &mut y, &opts, &mut w).map(|_| ()),
                8 => ricemath_ode::solve_event_dir(&DOPRI5, f, g, t0, t1, &mut y, &eo, &mut w)
                    .map(|_| ()),
                10 => ricemath_ode::rosenbrock23(
                    f,
                    decay_jac::<T>,
                    t0,
                    t1,
                    &mut y,
                    &opts,
                    &mut w,
                    &mut piv,
                )
                .map(|_| ()),
                _ => ricemath_ode::rosenbrock23_fd(f, t0, t1, &mut y, &opts, &mut w, &mut piv)
                    .map(|_| ()),
            };
            assert!(
                matches!(r, Err(Error::InvalidInput { name: "y", .. })),
                "kind {kind} bad {bad}: {r:?}"
            );
        }
    }
}

#[test]
fn d3_2_d3_3_nonfinite_state_rejected_by_drivers_in_both_precisions() {
    nonfinite_state::<f64>();
    nonfinite_state::<f32>();
}

#[test]
fn d3_3_empty_state_is_rejected_or_trivial_without_panic() {
    let mut y: [f64; 0] = [];
    let mut w = vec![0.0; 64];
    let r = solve(
        &DOPRI5,
        |_t: f64, _y: &[f64], _d: &mut [f64]| {},
        0.0,
        1.0,
        &mut y,
        &Options::default(),
        &mut w,
    );
    assert!(
        matches!(r, Err(Error::InvalidInput { name: "y", .. })),
        "{r:?}"
    );
}

#[test]
fn d3_17_richardson_steps_overflow_boundary() {
    use ricemath_ode::fixed::{richardson_work_len, solve_fixed_richardson};
    let mut y = [1.0f64];
    let mut err = [0.0];
    let mut w = vec![0.0; richardson_work_len(7, 1)];
    let big = u32::MAX / 2 + 1;
    let r = solve_fixed_richardson(&DOPRI5, decay, 0.0, 1.0, big, &mut y, &mut err, &mut w);
    assert!(
        matches!(r, Err(Error::InvalidInput { name: "steps", .. })),
        "{r:?}"
    );
    let r0 = solve_fixed_richardson(&DOPRI5, decay, 0.0, 1.0, 0, &mut y, &mut err, &mut w);
    assert!(
        matches!(r0, Err(Error::InvalidInput { name: "steps", .. })),
        "{r0:?}"
    );
    assert_eq!(y[0], 1.0);
}

// ---- F4 inventories (D5.12, D5.13): data/fixture replay coverage and C export coverage ----

fn read_repo(rel: &str) -> String {
    let p = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn tsv_files(dir: &str) -> Vec<String> {
    let p = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), dir);
    let mut v: Vec<String> = std::fs::read_dir(&p)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            std::path::Path::new(n)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("tsv"))
        })
        .collect();
    v.sort();
    v
}

#[test]
fn d5_12_every_data_and_fixture_file_has_a_c_replay() {
    let replay = read_repo("capi/tests/replay.rs");
    // Declared gap (F4 finding): the tableau data is replayed by tests/fixed_tableaus.rs and the
    // wasm fixture example only; the C API exposes no tableau accessor, so no C replay exists.
    // The list must match the real gap exactly, so closing it forces this list to shrink.
    let declared_gap = [
        "tests/data/fixed_tableaus.tsv",
        "tests/data/fixed_tableaus_f32.tsv",
    ];
    let mut gap = Vec::new();
    for (dir, key) in [
        ("tests/data", "tests/data/"),
        ("tests/fixtures", "tests/fixtures/"),
    ] {
        let files = tsv_files(dir);
        assert!(!files.is_empty(), "{dir} has no tsv files");
        for f in files {
            let needle = format!("{key}{f}");
            if !replay.contains(&needle) {
                gap.push(needle);
            }
        }
    }
    assert_eq!(gap, declared_gap, "C replay coverage gap changed");
}

#[test]
fn d5_12_every_data_file_is_replayed_by_the_rust_suite() {
    let mut text = String::new();
    for e in std::fs::read_dir(format!("{}/tests", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "rs") {
            text.push_str(&std::fs::read_to_string(&p).unwrap());
        }
    }
    for f in tsv_files("tests/data") {
        let stem = f.trim_end_matches(".tsv").trim_end_matches("_f32");
        assert!(
            text.contains(stem),
            "no Rust test names data file stem {stem}"
        );
    }
}

#[test]
fn d5_12_generated_files_are_loaded_by_this_suite() {
    let me = read_repo("tests/sverif.rs");
    for f in tsv_files("tests/sverif/generated") {
        assert!(me.contains(&f), "{f} is not loaded by tests/sverif.rs");
    }
}

#[test]
fn d5_13_fresh_points_have_five_rows_per_function() {
    // A function with fewer than five fresh rows is a failure, not a silent omission.
    let text = read_repo("tests/sverif/generated/fresh_points.tsv");
    let mut counts: std::collections::BTreeMap<String, usize> =
        std::collections::BTreeMap::default();
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        if let Some(f) = l.split('\t').next() {
            *counts.entry(f.to_string()).or_default() += 1;
        }
    }
    assert!(!counts.is_empty());
    for (f, n) in &counts {
        assert!(*n >= 5, "fresh_points.tsv has only {n} rows for {f}");
    }
}

#[test]
fn d4_8_hermite_endpoints_reproduce_values() {
    let (y0, y1, f0, f1) = ([1.25f64], [-0.5], [0.75], [2.0]);
    let st = Accepted {
        t0: 1.0,
        t1: 3.0,
        y0: &y0,
        y1: &y1,
        f0: &f0,
        f1: &f1,
    };
    let mut o = [0.0];
    hermite(&st, 1.0, &mut o);
    assert_eq!(o[0], 1.25);
    hermite(&st, 3.0, &mut o);
    assert!((o[0] + 0.5).abs() <= 1e-15);
    // endpoint derivatives from a symmetric difference of the cubic
    let d = 1e-5;
    let mut hi = [0.0];
    let mut lo = [0.0];
    hermite(&st, 1.0 + d, &mut hi);
    hermite(&st, 1.0 - d, &mut lo);
    assert!(((hi[0] - lo[0]) / (2.0 * d) - 0.75).abs() <= 1e-6);
    hermite(&st, 3.0 + d, &mut hi);
    hermite(&st, 3.0 - d, &mut lo);
    assert!(((hi[0] - lo[0]) / (2.0 * d) - 2.0).abs() <= 1e-6);
}

#[test]
fn d5_5_d5_6_every_c_export_is_named_in_a_c_or_wasm_test() {
    let header = read_repo("capi/include/ricemath_ode.h");
    let mut tests = read_repo("capi/tests/replay.rs");
    tests.push_str(&read_repo("capi/tests/smoke.c"));
    tests.push_str(&read_repo("capi/tests/threads.rs"));
    let wasm = read_repo("wasm/js/ode.js") + &read_repo("wasm/tests/replay.mjs");
    let mut missing = Vec::new();
    let mut n = 0;
    for w in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        // Only function declarations: the name is followed directly by `(`.
        if w.starts_with("rm_ode_") && header.contains(&format!("{w}(")) {
            n += 1;
            if !tests.contains(w) {
                missing.push(w.to_string());
            }
        }
    }
    let _ = &wasm;
    missing.sort();
    missing.dedup();
    assert!(n > 40, "header inventory too small: {n}");
    assert!(
        missing.is_empty(),
        "exports with no C test reference: {missing:?}"
    );
}

// ---- F4 core properties, full scope (D4.2-D4.10, D4.12, D4.15, D4.16, D4.18) ----
// Problems are drawn by a fixed-seed generator; references are closed forms or the
// public building blocks recombined here, so no fixture value is typed.

/// Fixed-seed 64-bit LCG (MMIX constants): draws problem data, not reference values.
struct Draw(u64);

impl Draw {
    fn next(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let top = u32::try_from(self.0 >> 32).unwrap_or(0);
        lo + (hi - lo) * (f64::from(top) / 4_294_967_296.0)
    }
}

/// Run `$f::<T, S>(&TAB, name)` for each of the four embedded (adaptive) pairs.
macro_rules! each_adaptive {
    ($f:ident, $t:ty) => {{
        $f::<$t, 4>(&BS23, "bs23");
        $f::<$t, 7>(&DOPRI5, "dopri5");
        $f::<$t, 6>(&RKF45, "rkf45");
        $f::<$t, 6>(&CASH_KARP, "cash_karp");
    }};
}

/// Run `$f::<T, S>(&TAB, name)` for each of the 11 tableaus.
macro_rules! each_tableau {
    ($f:ident, $t:ty) => {{
        each_adaptive!($f, $t);
        $f::<$t, 4>(&RK4, "rk4");
        $f::<$t, 1>(&EULER, "euler");
        $f::<$t, 2>(&MIDPOINT, "midpoint");
        $f::<$t, 2>(&HEUN, "heun");
        $f::<$t, 2>(&RALSTON, "ralston");
        $f::<$t, 3>(&SSPRK3, "ssprk3");
        $f::<$t, 4>(&RK38, "rk38");
    }};
}

/// Run `$f::<T>()` once (a property that takes no tableau).
macro_rules! no_tableau {
    ($f:ident, $t:ty) => {
        $f::<$t>()
    };
}

/// Define test `$name` that runs `$run` through the list macro `$each` in f64 and f32.
macro_rules! both_test {
    ($name:ident, $each:ident, $run:ident) => {
        #[test]
        fn $name() {
            $each!($run, f64);
            $each!($run, f32);
        }
    };
}

const SMOOTH: [&str; 5] = ["decay", "oscillator", "logistic", "gaussian", "forced"];

fn is_f32<T: Float>() -> bool {
    T::EPSILON.to_f64() > 1e-10
}

/// (rtol, atol, options) per precision.
fn tols<T: Float>() -> (f64, f64, Options<T>) {
    let (r, a) = if is_f32::<T>() {
        (1e-4, 1e-6)
    } else {
        (1e-8, 1e-10)
    };
    (r, a, opts(r, a))
}

/// Closed-form solution of a SMOOTH problem started at t = 0.
fn exact_at(problem: &str, t: f64, y0: &[f64]) -> Vec<f64> {
    match problem {
        "decay" => vec![y0[0] * (-t).exp()],
        "oscillator" => vec![
            y0[0] * t.cos() + y0[1] * t.sin(),
            -y0[0] * t.sin() + y0[1] * t.cos(),
        ],
        "logistic" => vec![y0[0] / (y0[0] + (1.0 - y0[0]) * (-t).exp())],
        "gaussian" => vec![y0[0] * (-t * t).exp()],
        "forced" => vec![f64::midpoint(t.cos(), t.sin()) + (y0[0] - 0.5) * (-t).exp()],
        _ => panic!("unknown problem {problem}"),
    }
}

fn draw_y0(problem: &str, d: &mut Draw) -> Vec<f64> {
    match problem {
        "oscillator" => vec![d.next(-1.5, 1.5), d.next(-1.5, 1.5)],
        "logistic" => vec![d.next(0.05, 0.95)],
        _ => vec![d.next(0.25, 2.0)],
    }
}

fn opts<T: Float>(rtol: f64, atol: f64) -> Options<T> {
    let mut o = Options::<T>::default();
    o.rtol = T::from_f64(rtol);
    o.atol = T::from_f64(atol);
    o.max_steps = 1_000_000;
    o
}

fn tv<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|x| T::from_f64(*x)).collect()
}

fn fv<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}

/// The right-hand side of the named problem as a closure.
fn pf<T: Float>(p: &str) -> impl FnMut(T, &[T], &mut [T]) + Copy + '_ {
    move |t, y, d| rhs_t(p, t, y, d)
}

fn adapt<T: Float, const S: usize>(
    tab: &Tableau<S>,
    f: impl FnMut(T, &[T], &mut [T]),
    t0: f64,
    t1: f64,
    y0: &[f64],
    o: &Options<T>,
) -> (Vec<f64>, u32) {
    let mut y = tv::<T>(y0);
    let mut w = vec![T::ZERO; work_len(S, y.len())];
    let st = solve(tab, f, T::from_f64(t0), T::from_f64(t1), &mut y, o, &mut w).expect("solve");
    (fv(&y), st.steps)
}

fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f64::max)
}

fn max_abs(a: &[f64]) -> f64 {
    a.iter().map(|x| x.abs()).fold(0.0, f64::max)
}

fn d4_2_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let mut d = Draw(0xD42);
    let floor = 64.0 * T::EPSILON.to_f64();
    let l = if is_f32::<T>() { 1e-2 } else { 1e-5 };
    let (o1, o2) = (opts::<T>(l, l), opts::<T>(l / 100.0, l / 100.0));
    for p in SMOOTH {
        for _ in 0..3 {
            let y0 = draw_y0(p, &mut d);
            let t1 = d.next(1.0, 4.0);
            let ex = exact_at(p, t1, &y0);
            let e1 = max_diff(&adapt(tab, pf(p), 0.0, t1, &y0, &o1).0, &ex);
            let e2 = max_diff(&adapt(tab, pf(p), 0.0, t1, &y0, &o2).0, &ex);
            let bound = e1.max(floor * max_abs(&ex).max(1.0));
            assert!(e2 <= bound, "{name} {p} {y0:?} {t1}: {e1} {e2}");
        }
    }
}

both_test!(
    d4_2_tighter_tolerance_every_adaptive_method_both_precisions,
    each_adaptive,
    d4_2_run
);

fn d4_3_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let eps = T::EPSILON.to_f64();
    // atol = 0 makes the error norm scale with y, so the step sequence does not depend on c.
    let o = opts::<T>(tols::<T>().0, 0.0);
    for a in [-1.0, 0.7, -3.0] {
        let f = |_t: T, y: &[T], dy: &mut [T]| dy[0] = T::from_f64(a) * y[0];
        let base = adapt(tab, f, 0.0, 1.5, &[1.0], &o).0[0];
        for c in [3.0, -0.25, 1e3, -7.5] {
            let got = adapt(tab, f, 0.0, 1.5, &[c], &o).0[0];
            let bound = 128.0 * eps * (c * base).abs();
            assert!(
                (got - c * base).abs() <= bound,
                "{name} a={a} c={c}: {got} {base}"
            );
        }
    }
}

both_test!(
    d4_3_linearity_every_adaptive_method_both_precisions,
    each_adaptive,
    d4_3_run
);

fn d4_4_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let mut d = Draw(0xD44);
    let (rtol, atol, o) = tols::<T>();
    for p in SMOOTH {
        let y0 = draw_y0(p, &mut d);
        let t1 = d.next(0.5, 2.0);
        let mid = adapt(tab, pf(p), 0.0, t1, &y0, &o).0;
        let e = max_diff(&adapt(tab, pf(p), t1, 0.0, &mid, &o).0, &y0);
        let bound = 64.0 * (atol + rtol * max_abs(&y0)) * t1.max(1.0);
        assert!(e <= bound, "{name} {p} {y0:?} {t1}: {e} > {bound}");
    }
}

both_test!(
    d4_4_time_reversal_every_adaptive_method_both_precisions,
    each_adaptive,
    d4_4_run
);

fn kepler<T: Float>(_t: T, y: &[T], dy: &mut [T]) {
    let r2 = y[0] * y[0] + y[1] * y[1];
    let r3 = r2 * r2.sqrt();
    dy[0] = y[2];
    dy[1] = y[3];
    dy[2] = -y[0] / r3;
    dy[3] = -y[1] / r3;
}

fn kepler_invariants(y: &[f64]) -> (f64, f64) {
    let r = (y[0] * y[0] + y[1] * y[1]).sqrt();
    let energy = f64::midpoint(y[2] * y[2], y[3] * y[3]) - 1.0 / r;
    (energy, y[0] * y[3] - y[1] * y[2])
}

fn d4_5_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let mut d = Draw(0xD45);
    let (rtol, atol, o) = tols::<T>();
    for _ in 0..3 {
        let y0 = draw_y0("oscillator", &mut d);
        let span = d.next(1.0, 20.0);
        let y = adapt(tab, pf("oscillator"), 0.0, span, &y0, &o).0;
        let e0 = y0[0] * y0[0] + y0[1] * y0[1];
        let e = (y[0] * y[0] + y[1] * y[1] - e0).abs();
        let bound = 16.0 * (rtol * e0 + atol) * span;
        assert!(e <= bound, "{name} oscillator {y0:?} {span}: {e} > {bound}");
    }
    // Kepler, eccentricity e = 1/2, at the periapsis: r = 1 - e, v = sqrt((1 + e) / (1 - e)).
    let ecc = 0.5f64;
    let y0 = [1.0 - ecc, 0.0, 0.0, ((1.0 + ecc) / (1.0 - ecc)).sqrt()];
    let (h0, l0) = kepler_invariants(&y0);
    for _ in 0..2 {
        let span = d.next(1.0, 12.6);
        let (h, l) = kepler_invariants(&adapt(tab, kepler::<T>, 0.0, span, &y0, &o).0);
        let bound = 64.0 * (rtol + atol) * span;
        let e = (h - h0).abs().max((l - l0).abs());
        assert!(e <= bound, "{name} kepler {span}: {h} {h0} {l} {l0}");
    }
}

both_test!(
    d4_5_oscillator_and_kepler_invariants_every_adaptive_method_both_precisions,
    each_adaptive,
    d4_5_run
);

fn d4_6_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let mut d = Draw(0xD46);
    let (rtol, atol, o) = tols::<T>();
    let drawn: Vec<f64> = (0..3).map(|_| d.next(0.0, 1.0)).collect();
    for y0 in [0.0, 1.0, 1e-3, 0.999].iter().chain(&drawn) {
        let y = adapt(tab, pf("logistic"), 0.0, 10.0, &[*y0], &o).0[0];
        let slack = rtol + atol;
        assert!((-slack..=1.0 + slack).contains(&y), "{name} {y0}: {y}");
    }
}

both_test!(
    d4_6_logistic_closure_every_adaptive_method_both_precisions,
    each_adaptive,
    d4_6_run
);

fn d4_7_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let eps = T::EPSILON.to_f64();
    let (t0, h, y0) = (0.5f64, 0.75f64, 0.25f64);
    let (a, y) = (T::from_f64(t0), [T::from_f64(y0)]);
    for deg in 0..tab.order {
        let mut f = |t: T, _y: &[T], dy: &mut [T]| dy[0] = (0..deg).fold(T::ONE, |v, _| v * t);
        let (mut k, mut yn, mut err) = (vec![T::ZERO; S], [T::ZERO], [T::ZERO]);
        // `step` takes the first stage f(t0, y0) in k[0..n].
        f(a, &y, &mut k[..1]);
        step(
            tab,
            &mut f,
            a,
            T::from_f64(h),
            &y,
            &mut k,
            &mut yn,
            &mut err,
        )
        .expect("step");
        let e = i32::try_from(deg + 1).unwrap_or(0);
        let want = y0 + ((t0 + h).powi(e) - t0.powi(e)) / f64::from(deg + 1);
        let (got, bound) = (yn[0].to_f64(), 16.0 * eps * want.abs().max(1.0));
        assert!(
            (got - want).abs() <= bound,
            "{name} degree {deg}: {got} {want}"
        );
    }
}

both_test!(
    d4_7_polynomial_exactness_all_eleven_tableaus_both_precisions,
    each_tableau,
    d4_7_run
);

/// An accepted step held in f64: (t0, t1, [y0, y1, f0, f1]).
type Step = (f64, f64, [Vec<f64>; 4]);

/// `hermite` evaluated in `T` for a step held in f64.
fn herm<T: Float>(s: &Step, t: f64) -> Vec<f64> {
    let [y0, y1, f0, f1] = s.2.each_ref().map(|x| tv::<T>(x));
    let st = Accepted {
        t0: T::from_f64(s.0),
        t1: T::from_f64(s.1),
        y0: &y0,
        y1: &y1,
        f0: &f0,
        f1: &f1,
    };
    let mut h = vec![T::ZERO; y0.len()];
    hermite(&st, T::from_f64(t), &mut h);
    fv(&h)
}

fn d4_8_run<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let mut d = Draw(0xD48);
    for _ in 0..20 {
        let c: Vec<f64> = (0..4).map(|_| d.next(-2.0, 2.0)).collect();
        let t0 = d.next(-1.0, 1.0);
        let t1 = t0 + d.next(0.25, 2.0);
        let p = |t: f64| ((c[3] * t + c[2]) * t + c[1]) * t + c[0];
        let dp = |t: f64| (3.0 * c[3] * t + 2.0 * c[2]) * t + c[1];
        // Inputs are rounded to T first; the reference uses the rounded times.
        let (a, b) = (T::from_f64(t0).to_f64(), T::from_f64(t1).to_f64());
        let s: Step = (a, b, [vec![p(a)], vec![p(b)], vec![dp(a)], vec![dp(b)]]);
        let scale =
            c.iter().map(|v| v.abs()).sum::<f64>() * t1.abs().max(t0.abs()).max(1.0).powi(3);
        assert_eq!(herm::<T>(&s, a)[0], T::from_f64(p(a)).to_f64());
        for j in 1..=8 {
            let t = T::from_f64(t0 + (t1 - t0) * f64::from(j) / 8.0).to_f64();
            let (got, want) = (herm::<T>(&s, t)[0], p(t));
            assert!(
                (got - want).abs() <= 64.0 * eps * scale,
                "{c:?} t={t}: {got} {want}"
            );
        }
    }
}

both_test!(
    d4_8_hermite_exact_for_drawn_cubics_both_precisions,
    no_tableau,
    d4_8_run
);

/// Independent float mirror of an adaptive run (PLAN.md D12): its own accept/reject loop and
/// step-size rule (safety 0.9, factor in [0.2, 10], no growth after a rejection, exponent
/// -1/(min(order, error order) + 1)), using only the public stage `step` and `error_norm`.
fn mirror_steps<T: Float, const S: usize>(
    tab: &Tableau<S>,
    p: &str,
    t1: f64,
    y0: &[f64],
    o: &Options<T>,
) -> u32 {
    let n = y0.len();
    let mut y = tv::<T>(y0);
    let (mut k, mut yn, mut err) = (vec![T::ZERO; S * n], vec![T::ZERO; n], vec![T::ZERO; n]);
    let mut f = pf::<T>(p);
    let q = f64::from(tab.order.min(tab.error_order));
    let end = T::from_f64(t1);
    let (mut t, mut h, mut steps, mut rejected) = (T::ZERO, o.first_step, 0u32, false);
    loop {
        let last = h >= end - t;
        let hs = if last { end - t } else { h };
        f(t, &y, &mut k[..n]);
        step(tab, &mut f, t, hs, &y, &mut k, &mut yn, &mut err).expect("step");
        steps += 1;
        let en = error_norm(&err, &y, &yn, o.atol, o.rtol).to_f64();
        // en = 0 gives an infinite power, which the clamp turns into the maximum factor 10.
        let fac = (0.9 * en.powf(-1.0 / (q + 1.0))).clamp(0.2, 10.0);
        if en > 1.0 {
            h = hs * T::from_f64(fac);
            rejected = true;
            continue;
        }
        if last {
            return steps;
        }
        t = t + hs;
        y.copy_from_slice(&yn);
        h = hs * T::from_f64(if rejected { fac.min(1.0) } else { fac });
        rejected = false;
    }
}

fn d4_9_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let mut d = Draw(0xD49);
    let (_, _, mut o) = tols::<T>();
    for p in SMOOTH {
        for _ in 0..2 {
            let y0 = draw_y0(p, &mut d);
            let t1 = d.next(1.0, 6.0);
            o.first_step = T::from_f64(d.next(1e-3, 1e-1));
            let got = adapt(tab, pf(p), 0.0, t1, &y0, &o).1;
            let mirror = mirror_steps(tab, p, t1, &y0, &o);
            let msg = format!("{name} {p} {y0:?} {t1}: {got} vs mirror {mirror}");
            assert!(got.abs_diff(mirror) <= 3.max(mirror / 5), "{msg}");
        }
    }
}

both_test!(
    d4_9_step_counts_match_independent_mirror_both_precisions,
    each_adaptive,
    d4_9_run
);

fn d4_10_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let eps = T::EPSILON.to_f64();
    let mut d = Draw(0xD410);
    let (_, _, o) = tols::<T>();
    for p in ["oscillator", "forced", "gaussian"] {
        let y0 = draw_y0(p, &mut d);
        let n = y0.len();
        let t1 = d.next(1.0, 4.0);
        let mut ts: Vec<f64> = (0..6)
            .map(|_| T::from_f64(d.next(0.0, t1)).to_f64())
            .collect();
        ts.sort_by(f64::total_cmp);
        ts.push(T::from_f64(t1).to_f64());
        // The observer records each accepted step of the plain run.
        let mut kept: Vec<Step> = Vec::new();
        let (mut y, mut yd) = (tv::<T>(&y0), tv::<T>(&y0));
        let mut w = vec![T::ZERO; work_len(S, n)];
        let obs = |a: &Accepted<'_, T>| {
            kept.push((
                a.t0.to_f64(),
                a.t1.to_f64(),
                [a.y0, a.y1, a.f0, a.f1].map(fv),
            ));
            false
        };
        let t1t = T::from_f64(t1);
        solve_with(tab, pf(p), T::ZERO, t1t, &mut y, &o, &mut w, obs).expect("solve_with");
        let mut out = vec![T::ZERO; ts.len() * n];
        let tout = tv::<T>(&ts);
        solve_dense(tab, pf(p), T::ZERO, &mut yd, &tout, &mut out, &o, &mut w).expect("dense");
        let bound = 4.0 * eps * max_abs(&fv(&y)).max(1.0);
        assert!(
            max_diff(&fv(&yd), &fv(&y)) <= bound,
            "{name} {p} end: {yd:?} {y:?}"
        );
        for (j, t) in ts.iter().enumerate() {
            let s = kept
                .iter()
                .find(|s| s.0 <= *t && *t <= s.1)
                .expect("covering step");
            let (got, h) = (fv(&out[j * n..(j + 1) * n]), herm::<T>(s, *t));
            assert!(
                max_diff(&got, &h) <= bound,
                "{name} {p} t={t}: {got:?} {h:?}"
            );
        }
    }
}

both_test!(
    d4_10_dense_output_is_observer_step_hermite_both_precisions,
    each_adaptive,
    d4_10_run
);

fn d4_12_run<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let mut d = Draw(0xD412);
    for n in 1..=8usize {
        let nf = f64::from(u32::try_from(n).expect("n"));
        for _ in 0..4 {
            // Row-major draws; the diagonal (k a multiple of n + 1) gets 2 n added.
            let dg = |k: usize| if k % (n + 1) == 0 { 2.0 * nf } else { 0.0 };
            let m: Vec<T> = (0..n * n)
                .map(|k| T::from_f64(d.next(-1.0, 1.0) + dg(k)))
                .collect();
            let b: Vec<T> = (0..n).map(|_| T::from_f64(d.next(-2.0, 2.0))).collect();
            let (mut lu, mut piv) = (m.clone(), vec![0usize; n]);
            lu_factor(&mut lu, n, &mut piv).expect("lu_factor");
            let (mut x, mut xt) = (b.clone(), b.clone());
            lu_solve(&lu, n, &piv, &mut x).expect("lu_solve");
            lu_solve_transpose(&lu, n, &piv, &mut xt).expect("lu_solve_transpose");
            let g = |i: usize, j: usize| m[i * n + j].to_f64();
            let gt = |i: usize, j: usize| g(j, i);
            let n1 = |v: &[T]| v.iter().map(|a| a.to_f64().abs()).sum::<f64>();
            // 1-norm of A v - b and 1-norm of A, where `at` reads A or its transpose.
            let res = |v: &[T], at: &dyn Fn(usize, usize) -> f64| {
                let row = |i: usize| (0..n).map(|j| at(i, j) * v[j].to_f64()).sum::<f64>();
                (0..n).map(|i| (row(i) - b[i].to_f64()).abs()).sum::<f64>()
            };
            let norm = |at: &dyn Fn(usize, usize) -> f64| {
                let col = |j: usize| (0..n).map(|i| at(i, j).abs()).sum::<f64>();
                (0..n).map(col).fold(0.0, f64::max)
            };
            assert!(res(&x, &g) <= 4.0 * nf * eps * norm(&g) * n1(&x), "n={n}");
            assert!(
                res(&xt, &gt) <= 4.0 * nf * eps * norm(&gt) * n1(&xt),
                "n={n} T"
            );
        }
    }
}

both_test!(
    d4_12_drawn_round_trip_residuals_n1_to_8_both_precisions,
    no_tableau,
    d4_12_run
);

fn d4_15_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let mut d = Draw(0xD415);
    let (rtol, atol, o) = tols::<T>();
    let mut levels: Vec<f64> = (0..8).map(|_| d.next(0.05, 0.95)).collect();
    // Shifting g = y - c down (c decreasing) moves the root of y' = -y, y(0) = 1, to later t.
    levels.sort_by(|a, b| b.total_cmp(a));
    let mut prev = f64::NEG_INFINITY;
    for c in levels {
        let (mut y, mut w) = ([T::ONE], vec![T::ZERO; work_len(S, 1) + 1]);
        let g = |_t: T, yy: &[T]| yy[0] - T::from_f64(c);
        let t1 = T::from_f64(4.0);
        let ev = solve_event(tab, pf("decay"), g, T::ZERO, t1, &mut y, &o, &mut w).expect("event");
        let t = ev.t.to_f64();
        assert!(ev.found && t > prev, "{name} c={c}: {t} after {prev}");
        assert!(
            (t + c.ln()).abs() <= 64.0 * (rtol + atol / c),
            "{name} c={c}: {t}"
        );
        prev = t;
    }
}

both_test!(
    d4_15_event_time_monotone_under_root_shift_both_precisions,
    each_adaptive,
    d4_15_run
);

fn d4_16_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let mut d = Draw(0xD416);
    let (rtol, atol, o) = tols::<T>();
    for p in SMOOTH {
        let y0 = draw_y0(p, &mut d);
        let t1 = d.next(1.0, 3.0);
        let a = adapt(tab, pf(p), 0.0, t1, &y0, &o).0;
        let bound = 64.0 * (atol + rtol * max_abs(&a)) * t1;
        for c in [0.5, 2.0, 3.0] {
            let ct = T::from_f64(c);
            let f = |s: T, z: &[T], dz: &mut [T]| {
                rhs_t(p, ct * s, z, dz);
                dz.iter_mut().for_each(|v| *v = *v * ct);
            };
            let z = adapt(tab, f, 0.0, t1 / c, &y0, &o).0;
            assert!(max_diff(&a, &z) <= bound, "{name} {p} c={c}: {a:?} {z:?}");
        }
    }
}

both_test!(
    d4_16_time_rescaling_every_adaptive_method_both_precisions,
    each_adaptive,
    d4_16_run
);

fn d4_18_run<T: Float, const S: usize>(tab: &Tableau<S>, name: &str) {
    let eps = T::EPSILON.to_f64();
    let mut d = Draw(0xD418);
    let fixed = |p: &str, t1: T, steps: u32, y0: &[f64]| {
        let (mut y, mut w) = (tv::<T>(y0), vec![T::ZERO; work_len(S, y0.len())]);
        solve_fixed(tab, pf(p), T::ZERO, t1, steps, &mut y, &mut w).expect("solve_fixed");
        y
    };
    let dd = T::from_f64(2f64.powi(i32::try_from(tab.order).unwrap_or(0)) - 1.0);
    for p in ["decay", "oscillator", "forced"] {
        for steps in [4u32, 7] {
            let y0 = draw_y0(p, &mut d);
            let t1 = T::from_f64(d.next(0.5, 2.0));
            let (y1, y2) = (fixed(p, t1, steps, &y0), fixed(p, t1, 2 * steps, &y0));
            let (mut y, mut err) = (tv::<T>(&y0), vec![T::ZERO; y0.len()]);
            let mut w = vec![T::ZERO; richardson_work_len(S, y0.len())];
            let (f, z) = (pf(p), T::ZERO);
            solve_fixed_richardson(tab, f, z, t1, steps, &mut y, &mut err, &mut w).expect("rich");
            for i in 0..y.len() {
                let e = (y2[i] - y1[i]) / dd;
                let (ext, tol) = (y2[i] + e, 4.0 * eps * y2[i].to_f64().abs().max(1.0));
                let ok = (err[i] - e).abs().to_f64() <= tol && (y[i] - ext).abs().to_f64() <= tol;
                // y lies between (or within rounding of) y2 and the extrapolated value.
                let (lo, hi) = (y2[i].min(ext).to_f64() - tol, y2[i].max(ext).to_f64() + tol);
                let between = (lo..=hi).contains(&y[i].to_f64());
                assert!(ok && between, "{name} {p} {steps}: {} {} {e}", y[i], err[i]);
            }
        }
    }
}

both_test!(
    d4_18_richardson_arithmetic_all_eleven_tableaus_both_precisions,
    each_tableau,
    d4_18_run
);
