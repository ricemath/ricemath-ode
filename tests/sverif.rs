//! SVERIF-2 checks: fresh oracle points (route O, `tests/sverif/generated/fresh_points.tsv`),
//! edge cases and properties of docs/sverif/dod.md. Tolerances follow the fixture rule
//! (`k * eps * scale`, k a power of two, or `k * (atol + rtol |o|)`).

mod common;

use ricemath_ode::linalg::{lu_det, lu_factor, lu_solve, lu_solve_transpose};
use ricemath_ode::{
    Accepted, BS23, CASH_KARP, DOPRI5, EULER, Error, Float, HEUN, MIDPOINT, Options, RALSTON, RK4,
    RK38, RKF45, SSPRK3, Tableau, error_norm, hermite, solve, solve_fixed, step, work_len,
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
        2 => ricemath_ode::solve_with(&DOPRI5, f, t0, t1, &mut y, opts, &mut w, |_| false)
            .map(|_| ()),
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
    use ricemath_ode::fixed::richardson_work_len;
    use ricemath_ode::linalg::{band_len, band_lu_factor};
    use ricemath_ode::rosenbrock23::{rosenbrock23_fd_work_len, rosenbrock23_work_len};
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
                2 => ricemath_ode::solve_with(&DOPRI5, f, t0, t1, &mut y, &opts, &mut w, |_| false)
                    .map(|_| ()),
                3 => solve_fixed(&DOPRI5, f, t0, t1, 4, &mut y, &mut w).map(|_| ()),
                4 => ricemath_ode::fixed::solve_fixed_richardson(
                    &DOPRI5, f, t0, t1, 4, &mut y, &mut aux, &mut w,
                )
                .map(|_| ()),
                7 => ricemath_ode::solve_event(&DOPRI5, f, g, t0, t1, &mut y, &opts, &mut w)
                    .map(|_| ()),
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

fn run_decay<T: Float>(y0: f64, t0: f64, t1: f64, rtol: f64) -> f64 {
    let mut y = [T::from_f64(y0)];
    let mut w = vec![T::ZERO; work_len(7, 1)];
    let mut o = Options::<T>::default();
    o.rtol = T::from_f64(rtol);
    o.atol = T::from_f64(rtol * 1e-3);
    solve(
        &DOPRI5,
        decay::<T>,
        T::from_f64(t0),
        T::from_f64(t1),
        &mut y,
        &o,
        &mut w,
    )
    .unwrap();
    y[0].to_f64()
}

#[test]
fn d4_2_tightening_tolerance_does_not_increase_error() {
    let exact = (-2.0f64).exp();
    let loose = (run_decay::<f64>(1.0, 0.0, 2.0, 1e-3) - exact).abs();
    let tight = (run_decay::<f64>(1.0, 0.0, 2.0, 1e-9) - exact).abs();
    assert!(tight <= loose && tight <= 1e-8, "{loose} {tight}");
    let loose = (run_decay::<f32>(1.0, 0.0, 2.0, 1e-2) - exact).abs();
    let tight = (run_decay::<f32>(1.0, 0.0, 2.0, 1e-5) - exact).abs();
    assert!(tight <= loose && tight <= 1e-4, "{loose} {tight}");
}

#[test]
fn d4_3_linear_problem_scales_with_initial_state() {
    for s in [0.5, 3.0, -2.0] {
        let a = run_decay::<f64>(1.0, 0.0, 1.5, 1e-10);
        let b = run_decay::<f64>(s, 0.0, 1.5, 1e-10);
        assert!((b - s * a).abs() <= 1e-9 * s.abs(), "{s}: {b} {a}");
    }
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
fn d4_4_forward_then_backward_returns_to_start() {
    let mid = run_decay::<f64>(1.0, 0.0, 1.0, 1e-11);
    let back = run_decay::<f64>(mid, 1.0, 0.0, 1e-11);
    assert!((back - 1.0).abs() <= 1e-9, "{back}");
}

#[test]
fn d4_16_time_rescaling_matches() {
    // y' = -y on [0, 2] equals z' = -2 z on [0, 1] with the same y0.
    let a = run_decay::<f64>(1.0, 0.0, 2.0, 1e-11);
    let mut z = [1.0f64];
    let mut w = vec![0.0; work_len(7, 1)];
    let mut o = Options::<f64>::default();
    o.rtol = 1e-11;
    o.atol = 1e-14;
    solve(
        &DOPRI5,
        |_t: f64, y: &[f64], d: &mut [f64]| d[0] = -2.0 * y[0],
        0.0,
        1.0,
        &mut z,
        &o,
        &mut w,
    )
    .unwrap();
    assert!((a - z[0]).abs() <= 1e-9, "{a} {}", z[0]);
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
fn d4_12_dense_and_transpose_residuals_within_bound() {
    use ricemath_ode::linalg::lu_solve_transpose;
    let n = 4;
    let m: [f64; 16] = [
        4.0, 1.0, -2.0, 0.5, 1.0, 5.0, 1.0, -1.0, -2.0, 1.0, 6.0, 2.0, 0.5, -1.0, 2.0, 7.0,
    ];
    let rhs = [1.0, -2.0, 3.0, 0.5];
    let mut lu = m;
    let mut p = [0usize; 4];
    lu_factor(&mut lu, n, &mut p).unwrap();
    let mut x = rhs;
    lu_solve(&lu, n, &p, &mut x).unwrap();
    let mut xt = rhs;
    lu_solve_transpose(&lu, n, &p, &mut xt).unwrap();
    let nrm = |v: &[f64]| v.iter().map(|a| a.abs()).sum::<f64>();
    let bound = 256.0 * f64::EPSILON;
    let mut r = [0.0; 4];
    let mut rt = [0.0; 4];
    for i in 0..n {
        for j in 0..n {
            r[i] += m[i * n + j] * x[j];
            rt[i] += m[j * n + i] * xt[j];
        }
        r[i] -= rhs[i];
        rt[i] -= rhs[i];
    }
    let mut cn = 0.0f64;
    for j in 0..n {
        cn = cn.max((0..n).map(|i| m[i * n + j].abs()).sum());
    }
    assert!(nrm(&r) <= bound * cn * nrm(&x), "{}", nrm(&r));
    assert!(nrm(&rt) <= bound * cn * nrm(&xt), "{}", nrm(&rt));
}

#[test]
fn d4_6_logistic_stays_in_unit_interval() {
    for y0 in [0.001, 0.2, 0.5, 0.9, 0.999] {
        let mut y = [y0];
        let mut w = vec![0.0; work_len(7, 1)];
        let mut o = Options::<f64>::default();
        o.rtol = 1e-9;
        o.atol = 1e-12;
        solve(
            &DOPRI5,
            |_t: f64, y: &[f64], d: &mut [f64]| d[0] = y[0] * (1.0 - y[0]),
            0.0,
            6.0,
            &mut y,
            &o,
            &mut w,
        )
        .unwrap();
        assert!(y[0] > 0.0 && y[0] < 1.0, "{y0}: {}", y[0]);
    }
}

#[test]
fn d4_5_oscillator_invariant_for_drawn_states() {
    for (a, b) in [(1.0, 0.0), (0.3, -0.8), (-2.0, 1.5)] {
        let mut y = [a, b];
        let mut w = vec![0.0; work_len(7, 2)];
        let mut o = Options::<f64>::default();
        o.rtol = 1e-10;
        o.atol = 1e-12;
        solve(
            &DOPRI5,
            |_t: f64, y: &[f64], d: &mut [f64]| {
                d[0] = y[1];
                d[1] = -y[0];
            },
            0.0,
            10.0,
            &mut y,
            &o,
            &mut w,
        )
        .unwrap();
        let e0 = a * a + b * b;
        assert!((y[0] * y[0] + y[1] * y[1] - e0).abs() <= 1e-7 * e0);
    }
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

// ---- F4 recheck 3: criterion dispositions and generation, writer, k, route P and mutant audits ----

/// The rows of the markdown table that follows `heading` in the report (cells trimmed, header and rule skipped).
fn report_table(report: &str, heading: &str) -> Vec<Vec<String>> {
    let after = report.split(heading).nth(1).expect(heading);
    after
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| {
            l.trim_matches('|')
                .split(" | ")
                .map(|c| c.trim().to_owned())
                .collect()
        })
        .collect()
}

/// The Statements row of `id`: its status and its note.
fn statement(report: &str, id: &str) -> (String, String) {
    let row = report
        .split("## Statements")
        .nth(1)
        .unwrap()
        .lines()
        .find(|l| l.starts_with(&format!("| {id} |")))
        .unwrap_or_else(|| panic!("{id} row missing"));
    let cells: Vec<_> = row.trim_matches('|').splitn(3, " | ").collect();
    (cells[1].trim().to_owned(), cells[2].trim().to_owned())
}

/// The test named in a note as `tests/<file>.rs::<name>` exists as a function of that file.
fn named_test_exists(note: &str) -> bool {
    note.split('`')
        .filter_map(|c| c.split_once(".rs::"))
        .any(|(file, name)| read_repo(&format!("{file}.rs")).contains(&format!("fn {name}(")))
}

/// Given the five criterion defects, when dod.md and report.md are read, then the original text stays
/// and each row is yes against its approved disposition with an existing test.
#[test]
fn f4_criterion_rows_are_yes_against_dispositions() {
    let dod = include_str!("../docs/sverif/dod.md");
    let report = include_str!("../docs/sverif/report.md");
    let dispositions = report_table(report, "## Contract dispositions");
    for id in ["D1.21", "D2.24", "D3.5", "D3.20", "D7.5"] {
        assert!(dod.contains(&format!("| {id} | ")), "{id} original text");
        assert!(dispositions.iter().any(|r| r[0] == id), "{id} disposition");
        let (status, note) = statement(report, id);
        assert_eq!(status, "yes", "{id}");
        assert!(note.contains("Approved disposition"), "{id}: {note}");
        assert!(named_test_exists(&note), "{id}: no existing test in {note}");
    }
}

fn fnv1a64(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")
}

/// Given the scratch regeneration (`fresh_points.py --regen-audit`), when its table is read, then it
/// covers every committed fixture and data file, each `yes` hash equals the committed file and each `no`
/// is a reported finding.
#[test]
fn d7_1_regenerated_fixtures_match_the_audit_table() {
    let report = include_str!("../docs/sverif/report.md");
    let table = report_table(report, "### Fixture regeneration (D7.1)");
    let mut committed: Vec<String> = ["tests/fixtures", "tests/data"]
        .iter()
        .flat_map(|d| tsv_files(d).into_iter().map(move |f| format!("{d}/{f}")))
        .collect();
    committed.push("tests/fixtures/MANIFEST".to_owned());
    committed.sort();
    let mut listed: Vec<String> = table.iter().map(|r| r[0].clone()).collect();
    listed.sort();
    assert_eq!(listed, committed);
    let mut differing = 0;
    for row in &table {
        let bytes = std::fs::read(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), row[0])).unwrap();
        let same = row[1] == bytes.len().to_string() && row[2] == fnv1a64(&bytes);
        assert_eq!(same, row[3] == "yes", "{}", row[0]);
        if !same {
            differing += 1;
            let stem = row[0].rsplit('/').next().unwrap().trim_end_matches(".tsv");
            let base = stem.trim_end_matches("_f32");
            assert!(
                report.contains(&format!("generators of {base} "))
                    || report.contains(&format!("generators of lu_rcond and {base}")),
                "{stem} not a finding"
            );
        }
    }
    assert!(report.contains(&format!(
        "{} of {} files are byte-equal",
        table.len() - differing,
        table.len()
    )));
}

/// Given tools/ and tests/, when every source is read, then no Python tool imports the crate and no Rust
/// test writes into tests/fixtures or tests/data.
#[test]
fn d7_3_no_writer_of_fixtures_calls_the_crate() {
    fn walk(dir: &std::path::Path, ext: &str, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
            let p = e.path();
            if p.is_dir() {
                walk(&p, ext, out);
            } else if p.extension().is_some_and(|x| x == ext) {
                out.push(p);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut py = Vec::new();
    walk(&root.join("tools"), "py", &mut py);
    assert!(py.len() >= 12, "{py:?}");
    for p in &py {
        let text = std::fs::read_to_string(p).unwrap();
        assert!(
            !text.lines().any(|l| {
                let l = l.trim_start();
                (l.starts_with("import ") || l.starts_with("from ")) && l.contains("ricemath")
            }),
            "{} imports the crate",
            p.display()
        );
    }
    let mut rs = Vec::new();
    walk(&root.join("tests"), "rs", &mut rs);
    let writers = [["fs::", "write("].concat(), ["File::", "create("].concat()];
    for p in &rs {
        let text = std::fs::read_to_string(p).unwrap();
        let has_writer = writers.iter().any(|w| text.contains(w.as_str()));
        let names = ["tests/", "fixtures"].concat();
        let data = ["tests/", "data"].concat();
        assert!(
            !(has_writer && (text.contains(&names) || text.contains(&data))),
            "{} may write a fixture",
            p.display()
        );
    }
}

/// Given every fixture and data file, when each `k` is read, then the files with a k that is not a power
/// of two are exactly the ones the report lists, with the same counts.
#[test]
fn d7_4_d7_5_fixture_k_inventory() {
    let report = include_str!("../docs/sverif/report.md");
    let mut found = Vec::new();
    for dir in ["tests/fixtures", "tests/data"] {
        for file in tsv_files(dir) {
            let text = read_repo(&format!("{dir}/{file}"));
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let head: Vec<_> = lines.next().unwrap().split('\t').collect();
            let Some(i) = head.iter().position(|c| *c == "k") else {
                continue;
            };
            let (mut n, mut bad) = (0, 0);
            for line in lines {
                let Some(cell) = line.split('\t').nth(i) else {
                    continue;
                };
                for v in cell
                    .split([',', ';'])
                    .filter(|v| *v != "-" && !v.is_empty())
                {
                    let k: f64 = v.parse().unwrap();
                    n += 1;
                    bad += usize::from(!(k > 0.0 && k.log2().fract() == 0.0));
                }
            }
            assert!(n > 0, "{file}: no k");
            if bad > 0 {
                found.push(vec![
                    format!("{dir}/{file}"),
                    n.to_string(),
                    bad.to_string(),
                ]);
            }
        }
    }
    assert_eq!(report_table(report, "### Fixture k inventory"), found);
}

/// Given the test file of each spec module, when its `InvalidInput` names are counted, then the report
/// inventory gives the same count for each file.
#[test]
fn d7_8_route_p_inventory() {
    let report = include_str!("../docs/sverif/report.md");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut specs: Vec<_> = std::fs::read_dir(root.join("spec"))
        .unwrap()
        .filter_map(Result::ok)
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_suffix(".yaml")
                .map(str::to_owned)
        })
        .collect();
    specs.sort();
    let expected: Vec<Vec<String>> = specs
        .iter()
        .map(|m| {
            let file = format!("tests/{m}.rs");
            let count = std::fs::read_to_string(root.join(&file))
                .map_or("no file".to_owned(), |t| {
                    t.matches("InvalidInput").count().to_string()
                });
            vec![file, count]
        })
        .collect();
    assert_eq!(report_table(report, "### Route P inventory"), expected);
}

/// Given the mutant reports, when the hand spot check record is read, then it holds three killed
/// mutations, each with an existing test.
#[test]
fn d7_10_hand_mutations_are_recorded() {
    let doc = read_repo("docs/mutants/5-hand-spot-checks.md");
    let rows = report_table(&doc, "# Hand mutation spot checks");
    assert_eq!(rows.len(), 3);
    for row in rows {
        assert!(row[3].starts_with("killed"), "{row:?}");
        assert!(named_test_exists(&row[2]), "{row:?}");
    }
    let (status, note) = statement(include_str!("../docs/sverif/report.md"), "D7.10");
    assert_eq!(status, "yes");
    assert!(note.contains("5-hand-spot-checks.md"));
}

// ---- F4 core input and boundary inventories (ODE-SVERIF-FIX-R3-2) ----

fn val<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

fn named<V: core::fmt::Debug, T: core::fmt::Debug>(r: &Result<V, Error<T>>, want: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want)
}

fn is_f32<T: Float>() -> bool {
    size_of::<T>() == 4
}

fn neg<T: Float>(_: T, y: &[T], d: &mut [T]) {
    for (a, b) in d.iter_mut().zip(y) {
        *a = -*b;
    }
}

fn neg_jac<T: Float>(_: T, y: &[T], jy: &mut [T], jt: &mut [T]) {
    let n = y.len();
    jy.fill(T::ZERO);
    for (i, row) in jy.chunks_exact_mut(n.max(1)).enumerate().take(n) {
        row[i] = -T::ONE;
    }
    jt.fill(T::ZERO);
}

/// The drivers in the numbering of `time_call` (0 is one `step` of size `t1 - t0`).
const DRIVERS: [usize; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11];

/// Runs driver `kind` on the state `y` with the right-hand side `f`, with enough work.
fn driver<T: Float, F: FnMut(T, &[T], &mut [T]) + Copy>(
    kind: usize,
    f: F,
    time: (T, T),
    y: &mut [T],
    opts: &Options<T>,
) -> Result<(), Error<T>> {
    use ricemath_ode::{
        EventOptions, richardson_work_len, rosenbrock23, rosenbrock23_fd, rosenbrock23_fd_work_len,
        rosenbrock23_work_len, solve_dense, solve_event, solve_event_dir, solve_fixed_richardson,
        solve_integral, solve_with,
    };
    let (t0, t1) = time;
    let n = y.len().max(1);
    let len = work_len(7, n)
        + n
        + rosenbrock23_work_len(n)
        + rosenbrock23_fd_work_len(n)
        + richardson_work_len(7, n);
    let mut w = vec![T::ZERO; len];
    let mut aux = vec![T::ZERO; n];
    let mut piv = vec![0usize; n];
    let g = |_: T, y: &[T]| y.first().copied().unwrap_or(T::ZERO) - T::HALF;
    let eo = EventOptions::new(opts);
    match kind {
        0 => {
            let s = y.len();
            let mut k = vec![T::ZERO; 7 * s];
            let mut ff = f;
            ff(t0, y, &mut k[..s]);
            let (mut yn, mut e) = (vec![T::ZERO; s], vec![T::ZERO; s]);
            let r = step(&DOPRI5, &mut ff, t0, t1 - t0, y, &mut k, &mut yn, &mut e);
            if r.is_ok() {
                y.copy_from_slice(&yn);
            }
            r
        }
        1 => solve(&DOPRI5, f, t0, t1, y, opts, &mut w).map(|_| ()),
        2 => solve_with(&DOPRI5, f, t0, t1, y, opts, &mut w, |_| false).map(|_| ()),
        3 => solve_fixed(&DOPRI5, f, t0, t1, 4, y, &mut w).map(|_| ()),
        4 => solve_fixed_richardson(&DOPRI5, f, t0, t1, 4, y, &mut aux, &mut w).map(|_| ()),
        5 => solve_dense(&DOPRI5, f, t0, y, &[t1], &mut aux, opts, &mut w).map(|_| ()),
        6 => solve_integral(&DOPRI5, f, t0, t1, y, &mut aux, opts, &mut w).map(|_| ()),
        7 => solve_event(&DOPRI5, f, g, t0, t1, y, opts, &mut w).map(|_| ()),
        8 => solve_event_dir(&DOPRI5, f, g, t0, t1, y, &eo, &mut w).map(|_| ()),
        10 => rosenbrock23(f, neg_jac::<T>, t0, t1, y, opts, &mut w, &mut piv).map(|_| ()),
        _ => rosenbrock23_fd(f, t0, t1, y, opts, &mut w, &mut piv).map(|_| ()),
    }
}

/// Calls every public function and length helper once in the type `T`; returns the count.
fn every_public_function<T: Float>() -> usize {
    use ricemath_ode::linalg::{
        band_len, band_lu_det, band_lu_factor, band_lu_solve, lu_rcond1, matrix_norm1,
    };
    use ricemath_ode::{richardson_work_len, rosenbrock23_fd_work_len, rosenbrock23_work_len};
    let mut called = 0;
    // step, solve, solve_with, solve_fixed, solve_fixed_richardson, solve_dense,
    // solve_integral, solve_event, solve_event_dir, rosenbrock23_step, rosenbrock23,
    // rosenbrock23_fd, fd_jacobian and initial_step.
    for kind in 0..14 {
        let r = time_call::<T>(kind, (T::ZERO, T::HALF), &Options::default(), 64);
        assert!(r.is_ok(), "API {kind}: {r:?}");
        called += 1;
    }
    assert!(work_len(7, 1) > 0 && richardson_work_len(7, 1) > 0);
    assert!(rosenbrock23_work_len(1) > 0 && rosenbrock23_fd_work_len(1) > 0);
    assert_eq!(band_len(2, 1, 1), 8);
    called += 5;
    assert_eq!(Options::<T>::default().validate(), Ok(()));
    let e = error_norm::<T>(&[T::ZERO], &[T::ONE], &[T::ONE], T::ONE, T::ZERO);
    assert_eq!(e.to_f64(), 0.0);
    let (y0, y1, f0, f1) = ([T::ONE], [val::<T>(2.0)], [T::ONE], [T::ONE]);
    let st = Accepted {
        t0: T::ZERO,
        t1: T::ONE,
        y0: &y0,
        y1: &y1,
        f0: &f0,
        f1: &f1,
    };
    let mut o = [T::ZERO];
    hermite(&st, T::ZERO, &mut o);
    assert_eq!(o[0].to_f64(), 1.0);
    called += 3;
    let mut a = [val::<T>(4.0), T::ONE, val::<T>(2.0), val::<T>(3.0)];
    let norm = matrix_norm1(&a, 2).unwrap();
    let mut p = [0usize; 2];
    lu_factor(&mut a, 2, &mut p).unwrap();
    let mut b = [T::ONE, T::ONE];
    lu_solve(&a, 2, &p, &mut b).unwrap();
    lu_solve_transpose(&a, 2, &p, &mut b).unwrap();
    assert!((lu_det(&a, 2, &p).unwrap().to_f64() - 10.0).abs() < 1e-5);
    assert!(
        lu_rcond1(&a, 2, &p, norm, &mut [T::ZERO; 4])
            .unwrap()
            .to_f64()
            > 0.0
    );
    called += 6;
    // [[0, 1], [2, 3]] with kl = ku = 1, in the layout of the band_lu_factor example.
    let mut ab = [0.0, 0.0, 0.0, 2.0, 0.0, 1.0, 3.0, 0.0].map(val::<T>);
    let mut bp = [0usize; 2];
    band_lu_factor(&mut ab, 2, 1, 1, &mut bp).unwrap();
    let mut bb = [T::ONE, T::ONE];
    band_lu_solve(&ab, 2, 1, 1, &bp, &mut bb).unwrap();
    assert!((bb[0].to_f64() + 1.0).abs() < 1e-5 && (bb[1].to_f64() - 1.0).abs() < 1e-5);
    assert!((band_lu_det(&ab, 2, 1, 1, &bp).unwrap().to_f64() + 2.0).abs() < 1e-5);
    called + 3
}

#[test]
fn f4_d1_15_every_public_function_runs_in_both_precisions() {
    assert_eq!(every_public_function::<f64>(), 31);
    assert_eq!(every_public_function::<f32>(), 31);
}

fn infinite_inputs<T: Float>() {
    use ricemath_ode::linalg::{band_lu_det, band_lu_factor, matrix_norm1};
    for s in [1.0, -1.0] {
        let inf = val::<T>(s * f64::INFINITY);
        // Matrix inputs: no finiteness check is specified; IEEE values propagate.
        let mut a = [inf, T::ZERO, T::ZERO, T::ONE];
        assert!(matrix_norm1(&a, 2).unwrap().to_f64().is_infinite());
        let mut p = [0usize; 2];
        lu_factor(&mut a, 2, &mut p).unwrap();
        assert_eq!(lu_det(&a, 2, &p).unwrap().to_f64(), s * f64::INFINITY);
        let mut b = [T::ONE, T::ONE];
        lu_solve(&a, 2, &p, &mut b).unwrap();
        assert_eq!((b[0].to_f64(), b[1].to_f64()), (0.0, 1.0));
        let mut ab = [inf];
        let mut bp = [0usize];
        band_lu_factor(&mut ab, 1, 0, 0, &mut bp).unwrap();
        assert_eq!(
            band_lu_det(&ab, 1, 0, 0, &bp).unwrap().to_f64(),
            s * f64::INFINITY
        );
        // Scalar inputs: step size and states.
        let mut f = neg::<T>;
        let mut k = [T::ZERO; 7];
        let (mut yn, mut e) = ([T::ZERO], [T::ZERO]);
        let r = step(
            &DOPRI5,
            &mut f,
            T::ZERO,
            inf,
            &[T::ONE],
            &mut k,
            &mut yn,
            &mut e,
        );
        assert!(named(&r, "h"), "{r:?}");
        let mut w = [T::ZERO; 8];
        let r = ricemath_ode::initial_step(
            &mut f,
            T::ZERO,
            T::ONE,
            &[inf],
            &[T::ONE],
            4,
            &Options::default(),
            &mut w,
        );
        assert!(named(&r, "y"), "{r:?}");
        let r = ricemath_ode::fd_jacobian(
            &mut f,
            T::ZERO,
            &[inf],
            &[T::ONE],
            &mut [T::ZERO],
            &mut [T::ZERO],
            &mut [T::ZERO; 2],
        );
        assert!(named(&r, "y"), "{r:?}");
        assert!(
            error_norm(&[inf], &[T::ONE], &[T::ONE], T::ONE, T::ZERO)
                .to_f64()
                .is_infinite()
        );
        let (y0, y1, f0, f1) = ([inf], [T::ONE], [T::ZERO], [T::ZERO]);
        let st = Accepted {
            t0: T::ZERO,
            t1: T::ONE,
            y0: &y0,
            y1: &y1,
            f0: &f0,
            f1: &f1,
        };
        let mut o = [T::ZERO];
        hermite(&st, T::HALF, &mut o);
        assert!(!o[0].to_f64().is_finite());
    }
}

#[test]
fn f4_d3_2_infinite_matrix_and_scalar_inputs_both_precisions() {
    infinite_inputs::<f64>();
    infinite_inputs::<f32>();
}

fn state_edges<T: Float>() {
    let opts = Options::<T>::default();
    for kind in DRIVERS {
        let mut y: [T; 0] = [];
        let r = driver(kind, neg::<T>, (T::ZERO, T::ONE), &mut y, &opts);
        assert!(named(&r, "y"), "empty y, driver {kind}: {r:?}");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for kind in [5, 6] {
            let mut y = [val::<T>(bad)];
            let r = driver(kind, neg::<T>, (T::ZERO, T::ONE), &mut y, &opts);
            assert!(named(&r, "y"), "driver {kind} y {bad}: {r:?}");
        }
        // `step` specifies only an empty y as invalid: a non-finite y propagates.
        let mut y = [val::<T>(bad)];
        let r = driver(0, neg::<T>, (T::ZERO, T::ONE), &mut y, &opts);
        assert!(
            r.is_ok() && !y[0].to_f64().is_finite(),
            "step y {bad}: {r:?}"
        );
    }
}

#[test]
fn f4_d3_3_nan_infinite_and_empty_state_for_every_driver() {
    state_edges::<f64>();
    state_edges::<f32>();
}

fn two_bad_inputs<T: Float>() {
    use ricemath_ode::linalg::lu_rcond1;
    use ricemath_ode::{fd_jacobian, solve_dense};
    let o = Options::<T>::default();
    let nan = val::<T>(f64::NAN);
    let mut w = vec![T::ZERO; 64];
    let mut empty: [T; 0] = [];
    let r = solve(&DOPRI5, neg::<T>, nan, T::ONE, &mut empty, &o, &mut w);
    assert!(named(&r, "t0"), "{r:?}");
    let r = solve(&DOPRI5, neg::<T>, T::ZERO, T::ONE, &mut [nan], &o, &mut []);
    assert!(named(&r, "y"), "{r:?}");
    let mut f = neg::<T>;
    let mut k = [T::ZERO; 7];
    let (mut a, mut b) = ([T::ZERO], [T::ZERO]);
    let r = step(&DOPRI5, &mut f, T::ZERO, nan, &[], &mut k, &mut a, &mut b);
    assert!(named(&r, "h"), "{r:?}");
    let r = step(
        &DOPRI5,
        &mut f,
        T::ZERO,
        T::HALF,
        &[T::ONE],
        &mut k[..6],
        &mut [],
        &mut b,
    );
    assert!(named(&r, "k"), "{r:?}");
    let r = solve_dense(
        &DOPRI5,
        neg::<T>,
        T::ZERO,
        &mut empty,
        &[T::ONE],
        &mut [],
        &o,
        &mut w,
    );
    assert!(named(&r, "y"), "{r:?}");
    let r = solve_dense(
        &DOPRI5,
        neg::<T>,
        T::ZERO,
        &mut [T::ONE],
        &[nan],
        &mut [],
        &o,
        &mut w,
    );
    assert!(named(&r, "t_out"), "{r:?}");
    let r = fd_jacobian(
        &mut f,
        nan,
        &[T::ONE],
        &[T::ONE],
        &mut [],
        &mut [T::ZERO],
        &mut [T::ZERO; 2],
    );
    assert!(named(&r, "t"), "{r:?}");
    let r = fd_jacobian(
        &mut f,
        T::ZERO,
        &[T::ONE],
        &[],
        &mut [T::ZERO],
        &mut [T::ZERO],
        &mut [],
    );
    assert!(named(&r, "f0"), "{r:?}");
    let r = lu_solve(&[T::ONE], 0, &[0], &mut []);
    assert!(named(&r, "n"), "{r:?}");
    let r = lu_solve(&[T::ONE], 1, &[], &mut []);
    assert!(named(&r, "pivots"), "{r:?}");
    let r = lu_rcond1(&[T::ONE], 1, &[0], -T::ONE, &mut []);
    assert!(named(&r, "anorm"), "{r:?}");
}

#[test]
fn f4_d3_4_two_bad_inputs_report_the_first_in_five_functions() {
    two_bad_inputs::<f64>();
    two_bad_inputs::<f32>();
}

fn blow_up<T: Float>() -> Error<T> {
    let mut y = [T::ONE];
    let mut w = vec![T::ZERO; work_len(7, 1)];
    let f = |_: T, y: &[T], d: &mut [T]| d[0] = y[0] * y[0];
    let r = solve(
        &DOPRI5,
        f,
        T::ZERO,
        val(2.0),
        &mut y,
        &Options::default(),
        &mut w,
    );
    match r {
        Err(e @ Error::StepSizeTooSmall { t, h }) => {
            let (t, h) = (t.to_f64(), h.to_f64());
            assert!(t > 0.99 && t <= 1.0, "t = {t}");
            assert!(
                h > 0.0 && h <= 16.0 * T::EPSILON.to_f64() * t * 1.0001,
                "h = {h}"
            );
            e
        }
        other => panic!("y' = y^2 blow-up: {other:?}"),
    }
}

#[test]
fn f4_d3_9_y_squared_blow_up_is_step_size_too_small() {
    blow_up::<f64>();
    blow_up::<f32>();
}

fn bad_callbacks<T: Float>() {
    let opts = Options::<T>::default();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let v = val::<T>(bad);
        let f = move |_: T, _: &[T], d: &mut [T]| d[0] = v;
        for kind in [1, 2, 5, 6, 7, 8, 10, 11] {
            let mut y = [T::ONE];
            let r = driver(kind, f, (val(0.25), T::ONE), &mut y, &opts);
            assert!(
                matches!(r, Err(Error::NonFiniteValue { t }) if t.to_f64().to_bits() == 0.25f64.to_bits()),
                "driver {kind} f = {bad}: {r:?}"
            );
        }
        // The fixed-step drivers and `step` specify no callback check: the value propagates.
        for kind in [0, 3, 4] {
            let mut y = [T::ONE];
            let r = driver(kind, f, (val(0.25), T::ONE), &mut y, &opts);
            assert!(
                r.is_ok() && !y[0].to_f64().is_finite(),
                "driver {kind} f = {bad}: {r:?}"
            );
        }
    }
}

#[test]
fn f4_d3_10_nonfinite_callback_for_every_driver() {
    bad_callbacks::<f64>();
    bad_callbacks::<f32>();
}

fn five_variants<T: Float + core::fmt::Display>() {
    let o = Options::<T>::default();
    let mut w = vec![T::ZERO; work_len(7, 1)];
    let e = solve(
        &DOPRI5,
        neg::<T>,
        T::ZERO,
        val(f64::NAN),
        &mut [T::ONE],
        &o,
        &mut w,
    )
    .unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "t1", .. }));
    assert!(e.to_string().starts_with("invalid input t1: "), "{e}");
    let e = blow_up::<T>();
    let s = e.to_string();
    assert!(
        s.starts_with("step size ") && s.contains(" too small at t = "),
        "{s}"
    );
    let mut o3 = o;
    o3.max_steps = 2;
    let e = solve(
        &DOPRI5,
        neg::<T>,
        T::ZERO,
        val(100.0),
        &mut [T::ONE],
        &o3,
        &mut w,
    )
    .unwrap_err();
    assert!(matches!(e, Error::TooManySteps { t } if t.to_f64() > 0.0 && t.to_f64() < 100.0));
    assert!(
        e.to_string().starts_with("too many steps, stopped at t = "),
        "{e}"
    );
    let nan = val::<T>(f64::NAN);
    let f = move |_: T, _: &[T], d: &mut [T]| d[0] = nan;
    let e = solve(&DOPRI5, f, T::ZERO, T::ONE, &mut [T::ONE], &o, &mut w).unwrap_err();
    assert!(matches!(e, Error::NonFiniteValue { t } if t.to_f64() == 0.0));
    assert_eq!(e.to_string(), "non-finite value of f at t = 0");
    let e = lu_factor(&mut [T::ZERO; 4], 2, &mut [0; 2]).unwrap_err();
    assert_eq!(e, Error::SingularMatrix { column: 0 });
    assert_eq!(e.to_string(), "singular matrix at column 0");
}

#[test]
fn f4_d3_12_five_error_variants_from_public_calls_with_display() {
    five_variants::<f64>();
    five_variants::<f32>();
}

fn hermite_cubic<T: Float>() {
    // p(t) = t^3 on [0, 1]: the cubic Hermite interpolant is p itself.
    let (y0, y1, f0, f1) = ([T::ZERO], [T::ONE], [T::ZERO], [val::<T>(3.0)]);
    let st = Accepted {
        t0: T::ZERO,
        t1: T::ONE,
        y0: &y0,
        y1: &y1,
        f0: &f0,
        f1: &f1,
    };
    for (t, want) in [
        (0.0, 0.0),
        (1.0, 1.0),
        (0.5, 0.125),
        (2.0, 8.0),
        (-1.0, -1.0),
    ] {
        let mut o = [T::ZERO];
        hermite(&st, val(t), &mut o);
        let tol = 256.0 * T::EPSILON.to_f64();
        assert!(
            (o[0].to_f64() - want).abs() <= tol,
            "t = {t}: {}",
            o[0].to_f64()
        );
    }
    let st = Accepted {
        t0: T::ONE,
        t1: T::ONE,
        y0: &y0,
        y1: &y1,
        f0: &f0,
        f1: &f1,
    };
    let mut o = [T::ZERO];
    hermite(&st, T::ONE, &mut o);
    assert!(o[0].to_f64().is_nan());
}

#[test]
fn f4_d3_13_hermite_nodes_midpoint_extrapolation_and_equal_nodes() {
    hermite_cubic::<f64>();
    hermite_cubic::<f32>();
}

fn step_end_event<T: Float>() {
    use ricemath_ode::solve_event;
    let mut o = Options::<T>::default();
    o.first_step = T::HALF;
    o.max_step = T::HALF;
    let mut w = vec![T::ZERO; work_len(7, 1) + 1];
    let one = |_: T, _: &[T], d: &mut [T]| d[0] = T::ONE;
    let g = |_: T, y: &[T]| y[0] - T::HALF;
    // y' = 1 is exact for DOPRI5, so the first step ends exactly at the zero of g.
    let mut y = [T::ZERO];
    let ev = solve_event(&DOPRI5, one, g, T::ZERO, T::ONE, &mut y, &o, &mut w).unwrap();
    assert!(ev.found);
    let tol = 4.0 * T::EPSILON.to_f64();
    assert!((ev.t.to_f64() - 0.5).abs() <= tol, "{ev:?}");
    assert!((y[0].to_f64() - 0.5).abs() <= tol, "{}", y[0].to_f64());
    // A restart from the exact zero does not count it a second time.
    y[0] = T::HALF;
    let ev = solve_event(&DOPRI5, one, g, T::HALF, T::ONE, &mut y, &o, &mut w).unwrap();
    assert!(!ev.found, "{ev:?}");
    assert!((y[0].to_f64() - 1.0).abs() <= tol, "{}", y[0].to_f64());
}

#[test]
fn f4_d3_15_event_exactly_at_a_step_end_is_found_once() {
    step_end_event::<f64>();
    step_end_event::<f32>();
}

#[test]
fn f4_d3_17_solve_fixed_zero_steps_both_precisions() {
    let mut y = [1.0f32];
    let mut w = vec![0.0f32; 64];
    let r = solve_fixed(&DOPRI5, neg::<f32>, 0.0, 1.0, 0, &mut y, &mut w);
    assert!(named(&r, "steps"), "{r:?}");
    let mut y = [1.0f64];
    let mut w = vec![0.0f64; 64];
    let r = solve_fixed(&DOPRI5, neg::<f64>, 0.0, 1.0, 0, &mut y, &mut w);
    assert!(named(&r, "steps"), "{r:?}");
    let mut e = [0.0f32];
    let mut w = vec![0.0f32; 128];
    let big = u32::MAX / 2 + 1;
    let r = ricemath_ode::solve_fixed_richardson(
        &DOPRI5,
        neg::<f32>,
        0.0,
        1.0,
        big,
        &mut [1.0],
        &mut e,
        &mut w,
    );
    assert!(named(&r, "steps"), "{r:?}");
}

fn short_slices<T: Float>() {
    use ricemath_ode::{solve_dense, solve_fixed_richardson, solve_integral};
    let o = Options::<T>::default();
    let mut w = vec![T::ZERO; 256];
    let mut f = neg::<T>;
    let one = T::ONE;
    let mut k = [T::ZERO; 7];
    let (mut a1, mut b1) = ([T::ZERO], [T::ZERO]);
    let r = step(
        &DOPRI5,
        &mut f,
        T::ZERO,
        T::HALF,
        &[one],
        &mut k[..6],
        &mut a1,
        &mut b1,
    );
    assert!(named(&r, "k"), "{r:?}");
    let r = step(
        &DOPRI5,
        &mut f,
        T::ZERO,
        T::HALF,
        &[one],
        &mut k,
        &mut [],
        &mut b1,
    );
    assert!(named(&r, "y_new"), "{r:?}");
    let r = step(
        &DOPRI5,
        &mut f,
        T::ZERO,
        T::HALF,
        &[one],
        &mut k,
        &mut a1,
        &mut [],
    );
    assert!(named(&r, "err"), "{r:?}");
    let r = solve_fixed_richardson(
        &DOPRI5,
        neg::<T>,
        T::ZERO,
        one,
        4,
        &mut [one],
        &mut [],
        &mut w,
    );
    assert!(matches!(r, Err(Error::InvalidInput { .. })), "{r:?}");
    let r = solve_dense(
        &DOPRI5,
        neg::<T>,
        T::ZERO,
        &mut [one],
        &[one, one],
        &mut a1,
        &o,
        &mut w,
    );
    assert!(named(&r, "y_out"), "{r:?}");
    let r = solve_integral(
        &DOPRI5,
        neg::<T>,
        T::ZERO,
        one,
        &mut [one, one],
        &mut a1,
        &o,
        &mut w,
    );
    assert!(named(&r, "integral"), "{r:?}");
}

fn short_rosenbrock_slices<T: Float>() {
    use ricemath_ode::{rosenbrock23, rosenbrock23_step};
    let o = Options::<T>::default();
    let mut w = vec![T::ZERO; 256];
    let mut f = neg::<T>;
    let mut jac = neg_jac::<T>;
    let one = T::ONE;
    let r = rosenbrock23(
        neg::<T>,
        neg_jac::<T>,
        T::ZERO,
        one,
        &mut [one, one],
        &o,
        &mut w,
        &mut [0],
    );
    assert!(named(&r, "pivots"), "{r:?}");
    let mut out = [T::ZERO; 2];
    let r = rosenbrock23_step(
        &mut f,
        &mut jac,
        T::ZERO,
        T::HALF,
        &[one],
        &mut out[..1],
        &mut w,
        &mut [0],
    );
    assert!(named(&r, "out"), "{r:?}");
    let r = rosenbrock23_step(
        &mut f,
        &mut jac,
        T::ZERO,
        T::HALF,
        &[one],
        &mut out,
        &mut w,
        &mut [],
    );
    assert!(named(&r, "pivots"), "{r:?}");
    let r = ricemath_ode::initial_step(&mut f, T::ZERO, one, &[one, one], &[one], 4, &o, &mut w);
    assert!(named(&r, "f0"), "{r:?}");
    let r = ricemath_ode::initial_step(&mut f, T::ZERO, one, &[one], &[one], 4, &o, &mut []);
    assert!(named(&r, "work"), "{r:?}");
}

fn short_matrix_slices<T: Float>() {
    use ricemath_ode::linalg::{
        band_lu_det, band_lu_factor, band_lu_solve, lu_rcond1, matrix_norm1,
    };
    let one = T::ONE;
    let m = [one, T::ZERO, T::ZERO, one];
    assert!(named(&lu_factor(&mut [one; 3], 2, &mut [0; 2]), "a"));
    assert!(named(&lu_factor(&mut m.clone(), 2, &mut [0]), "pivots"));
    assert!(named(&lu_solve(&m, 2, &[0, 1], &mut [one]), "b"));
    assert!(named(&lu_solve_transpose(&m, 2, &[0, 1], &mut [one]), "b"));
    assert!(named(&lu_det(&m, 2, &[0]), "pivots"));
    assert!(named(
        &lu_rcond1(&m, 2, &[0, 1], one, &mut [T::ZERO; 3]),
        "work"
    ));
    assert!(named(&matrix_norm1(&m[..3], 2), "a"));
    assert!(named(
        &band_lu_factor(&mut [one; 7], 2, 1, 1, &mut [0; 2]),
        "ab"
    ));
    assert!(named(
        &band_lu_factor(&mut [one; 8], 2, 1, 1, &mut [0]),
        "pivots"
    ));
    let ab = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].map(val::<T>);
    assert!(named(
        &band_lu_solve(&ab, 2, 1, 1, &[0, 1], &mut [one]),
        "b"
    ));
    assert!(named(&band_lu_det(&ab[..7], 2, 1, 1, &[0, 1]), "ab"));
}

#[test]
fn f4_d3_18_short_output_and_pivot_slices_are_invalid_input() {
    short_slices::<f64>();
    short_slices::<f32>();
    short_matrix_slices::<f64>();
    short_matrix_slices::<f32>();
    short_rosenbrock_slices::<f64>();
    short_rosenbrock_slices::<f32>();
}

fn extremes<T: Float>() {
    use core::panic::AssertUnwindSafe;
    use std::panic::catch_unwind;
    let (big, sub) = if is_f32::<T>() {
        (f64::from(f32::MAX), 1e-40)
    } else {
        (f64::MAX, 1e-310)
    };
    // A step bound keeps the test fast; a bounded run still returns a value or an Error.
    let mut opts = Options::<T>::default();
    opts.max_steps = 2000;
    let cases = [
        (1.0, 1.0),
        (1.0, big * 0.5),
        (sub, 1.0),
        (big, 1.0),
        (-big, 1.0),
    ];
    for kind in DRIVERS {
        for (y0, t1) in cases {
            let run = catch_unwind(AssertUnwindSafe(|| {
                let mut y = [val::<T>(y0)];
                driver(kind, neg::<T>, (T::ZERO, val(t1)), &mut y, &opts)
            }));
            assert!(run.is_ok(), "driver {kind} panicked for y0 {y0}, t1 {t1}");
        }
    }
    let run = catch_unwind(AssertUnwindSafe(|| {
        for v in [sub, big, -big] {
            let x = val::<T>(v);
            let _ = error_norm(&[x], &[x], &[x], T::ONE, T::ONE);
            let mut a = [x];
            let mut p = [0];
            if lu_factor(&mut a, 1, &mut p).is_ok() {
                let _ = lu_solve(&a, 1, &p, &mut [x]);
                let _ = lu_det(&a, 1, &p);
            }
            let st = Accepted {
                t0: T::ZERO,
                t1: val(big * 0.5),
                y0: &[x],
                y1: &[x],
                f0: &[x],
                f1: &[x],
            };
            hermite(&st, T::ONE, &mut [T::ZERO]);
            let mut f = neg::<T>;
            let _ = ricemath_ode::fd_jacobian(
                &mut f,
                T::ZERO,
                &[x],
                &[-x],
                &mut [T::ZERO],
                &mut [T::ZERO],
                &mut [T::ZERO; 2],
            );
            let _ = ricemath_ode::initial_step(
                &mut f,
                T::ZERO,
                val(big * 0.5),
                &[x],
                &[-x],
                4,
                &opts,
                &mut [T::ZERO; 8],
            );
        }
    }));
    assert!(run.is_ok(), "a helper panicked");
}

#[test]
fn f4_d3_19_extreme_inputs_never_panic() {
    extremes::<f64>();
    extremes::<f32>();
}

fn subnormal_state<T: Float>() {
    let s = if is_f32::<T>() { 1e-40 } else { 1e-310 };
    let x = val::<T>(s);
    assert!(x.to_f64() > 0.0 && x.to_f64() < 1e-37);
    assert_eq!(
        error_norm(&[x], &[T::ZERO], &[T::ZERO], x, T::ZERO).to_f64(),
        1.0
    );
    // atol equal to the subnormal state: the step control keeps rtol relative accuracy.
    let mut o = Options::<T>::default();
    o.atol = x;
    let mut y = [x];
    let mut w = vec![T::ZERO; work_len(7, 1)];
    solve(&DOPRI5, neg::<T>, T::ZERO, T::ONE, &mut y, &o, &mut w).unwrap();
    let exact = x.to_f64() * (-1.0f64).exp();
    assert!(
        (y[0].to_f64() - exact).abs() <= 1e-2 * exact,
        "{} {exact}",
        y[0].to_f64()
    );
}

#[test]
fn f4_d3_21_subnormal_state_and_norm() {
    subnormal_state::<f64>();
    subnormal_state::<f32>();
}

fn zero_estimate<T: Float>() {
    use ricemath_ode::linalg::lu_rcond1;
    let inf = val::<T>(f64::INFINITY);
    // Infinite U diagonals make every solve zero, so the estimate is zero and rcond is 0.
    let r = lu_rcond1(&[inf], 1, &[0], T::ONE, &mut [T::ZERO; 2]).unwrap();
    assert_eq!(r.to_f64(), 0.0);
    let r = lu_rcond1(
        &[inf, T::ZERO, T::ZERO, inf],
        2,
        &[0, 1],
        T::ONE,
        &mut [T::ZERO; 4],
    );
    assert_eq!(r.unwrap().to_f64(), 0.0);
}

#[test]
fn f4_d3_22_lu_rcond1_zero_estimate_gives_zero() {
    zero_estimate::<f64>();
    zero_estimate::<f32>();
}

fn fd_slices<T: Float>() {
    use ricemath_ode::fd_jacobian;
    let mut f = |_: T, y: &[T], d: &mut [T]| {
        d[0] = y[1];
        d[1] = -y[0];
    };
    let y = [T::ONE, T::HALF];
    let f0 = [T::HALF, -T::ONE];
    let (mut jy, mut jt, mut w) = ([T::ZERO; 4], [T::ZERO; 2], [T::ZERO; 4]);
    fd_jacobian(&mut f, T::ZERO, &y, &f0, &mut jy, &mut jt, &mut w).unwrap();
    let want = [0.0, 1.0, -1.0, 0.0];
    for (g, e) in jy.iter().zip(want) {
        assert!((g.to_f64() - e).abs() < 1e-2, "{} {e}", g.to_f64());
    }
    let r = fd_jacobian(&mut f, T::ZERO, &[], &f0, &mut jy, &mut jt, &mut w);
    assert!(named(&r, "y"), "{r:?}");
    let r = fd_jacobian(&mut f, T::ZERO, &y, &f0[..1], &mut jy, &mut jt, &mut w);
    assert!(named(&r, "f0"), "{r:?}");
    let r = fd_jacobian(&mut f, T::ZERO, &y, &f0, &mut jy[..3], &mut jt, &mut w);
    assert!(named(&r, "jy"), "{r:?}");
    let r = fd_jacobian(&mut f, T::ZERO, &y, &f0, &mut jy, &mut jt[..1], &mut w);
    assert!(named(&r, "jt"), "{r:?}");
    let r = fd_jacobian(&mut f, T::ZERO, &y, &f0, &mut jy, &mut jt, &mut w[..3]);
    assert!(named(&r, "work"), "{r:?}");
}

#[test]
fn f4_d3_24_fd_jacobian_short_slices_and_empty_state() {
    fd_slices::<f64>();
    fd_slices::<f32>();
}

fn integral_after_error<T: Float>() {
    let mut o = Options::<T>::default();
    o.max_steps = 3;
    let mut y = [T::ONE];
    let mut integral = [val::<T>(7.0), val::<T>(9.0)];
    let mut w = vec![T::ZERO; work_len(7, 1)];
    let zero = |_: T, _: &[T], d: &mut [T]| d[0] = T::ZERO;
    let r = ricemath_ode::solve_integral(
        &DOPRI5,
        zero,
        T::ZERO,
        val(1e6),
        &mut y,
        &mut integral,
        &o,
        &mut w,
    );
    let Err(Error::TooManySteps { t }) = r else {
        panic!("{r:?}")
    };
    // y = 1, so the accepted contributions add up to the reached time t.
    let t = t.to_f64();
    assert!(t > 0.0 && t < 1e6, "{t}");
    assert!(
        (integral[0].to_f64() - t).abs() <= 16.0 * T::EPSILON.to_f64() * t,
        "{} {t}",
        integral[0].to_f64()
    );
    assert_eq!(integral[1].to_f64(), 9.0);
    assert_eq!(y[0].to_f64(), 1.0);
}

#[test]
fn f4_d3_25_integral_keeps_accepted_contributions_after_an_error() {
    integral_after_error::<f64>();
    integral_after_error::<f32>();
}

fn stiff_bounded<T: Float>() {
    let k = val::<T>(-1000.0);
    let f = move |_: T, y: &[T], d: &mut [T]| d[0] = k * (y[0] - T::ONE);
    let jac = move |_: T, _: &[T], jy: &mut [T], jt: &mut [T]| {
        jy[0] = k;
        jt[0] = T::ZERO;
    };
    let mut o = Options::<T>::default();
    o.max_steps = 500;
    let mut y = [T::ZERO];
    let mut w = vec![T::ZERO; work_len(7, 1)];
    let r = solve(&DOPRI5, f, T::ZERO, val(100.0), &mut y, &o, &mut w);
    assert!(
        matches!(r, Err(Error::TooManySteps { t }) if t.to_f64() > 0.0 && t.to_f64() < 100.0),
        "{r:?}"
    );
    let mut y = [T::ZERO];
    let mut w = vec![T::ZERO; ricemath_ode::rosenbrock23_work_len(1)];
    let st = ricemath_ode::rosenbrock23(f, jac, T::ZERO, val(100.0), &mut y, &o, &mut w, &mut [0])
        .unwrap();
    assert!(
        st.steps <= 500 && (y[0].to_f64() - 1.0).abs() < 1e-2,
        "{st:?} {}",
        y[0].to_f64()
    );
}

#[test]
fn f4_d3_26_dopri5_stiff_case_stops_at_bounded_max_steps() {
    stiff_bounded::<f64>();
    stiff_bounded::<f32>();
}

fn observer_stop<T: Float>(k: u32) -> ricemath_ode::Stats {
    let mut y = [T::ONE];
    let mut w = vec![T::ZERO; work_len(7, 1)];
    let (mut seen, mut end_t, mut end_y) = (0u32, T::ZERO, T::ZERO);
    let o = Options::<T>::default();
    let st = ricemath_ode::solve_with(
        &DOPRI5,
        neg::<T>,
        T::ZERO,
        val(10.0),
        &mut y,
        &o,
        &mut w,
        |s: &Accepted<'_, T>| {
            assert!(seen == 0 || s.t0 == end_t, "steps are not adjacent");
            seen += 1;
            end_t = s.t1;
            end_y = s.y1[0];
            seen >= k
        },
    )
    .unwrap();
    assert_eq!(seen, k);
    assert_eq!(st.accepted, k);
    assert_eq!(st.steps, st.accepted + st.rejected);
    assert_eq!(y[0].to_f64(), end_y.to_f64());
    assert!(end_t.to_f64() < 10.0);
    st
}

fn fsal_counts<T: Float>() {
    for k in 2..5 {
        let a = observer_stop::<T>(k);
        let b = observer_stop::<T>(k + 1);
        // DOPRI5 has S = 7 stages and first-same-as-last reuse: S - 1 calls per step.
        assert_eq!(
            b.evaluations - a.evaluations,
            6 * (b.steps - a.steps),
            "{a:?} {b:?}"
        );
    }
}

#[test]
fn f4_d3_27_observer_stop_and_fsal_evaluation_counts() {
    fsal_counts::<f64>();
    fsal_counts::<f32>();
}
