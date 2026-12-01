//! The fixture reader, the replay helper and the test problems, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function (and method) over all its rows of `tests/fixtures/cases.tsv`
//! (f64) or `cases_f32.tsv` (f32). The checks of the routes O, X and P are written in the
//! header of each fixture file and in the doc of [`replay`]. The helper collects every failed
//! check and panics at the end with the text `failed rows` and the list.
//! `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! Every test file calls [`replay`], and [`replay`] uses every item of this module (it checks
//! the syntax of each row with the accessors of [`Case`] and checks the test problems against
//! the fixture), so no item here is unused in a test file.
#![cfg(test)]

pub(crate) mod problems;

use std::fs;
use std::path::PathBuf;

use problems::Problem;
use ricemath_ode::{Error, Float, Options};

/// The (function, method) pairs of the plan: both fixture files hold rows of each.
const PLAN: [(&str, &str); 22] = [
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

/// A number field (`nan`, `inf`, `-inf`, shortest round-trip text); `-` gives NaN.
fn num(field: &str) -> f64 {
    if field == "-" {
        return f64::NAN;
    }
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// One row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    /// Column `function`.
    pub(crate) function: String,
    /// Column `method` (a tableau name, `rosenbrock23` or `-`).
    pub(crate) method: String,
    /// Column `problem` (a test problem, a matrix name or `-`).
    pub(crate) problem: String,
    /// Column `variant`.
    pub(crate) variant: String,
    t0: f64,
    t1: f64,
    rtol: f64,
    atol: f64,
    /// Column `extra` (text).
    pub(crate) extra: String,
    /// Column `index`: the component of the result that the row checks.
    pub(crate) index: usize,
    /// Column `error`: `-` or the error that the row must give.
    pub(crate) error: String,
    /// Column `o`: the oracle value (NaN for an error row).
    pub(crate) o: f64,
    unit_eps: bool,
    scale: f64,
    k: f64,
    x: Option<f64>,
    steps: Option<u32>,
    /// The output times of the group of a `solve_dense` value row (all its rows with the same
    /// method, problem, rtol and atol, in the order of the file).
    times: Vec<f64>,
}

impl Case {
    /// Column `t0` in the type (NaN for `-`).
    pub(crate) fn t0<T: Float>(&self) -> T {
        T::from_f64(self.t0)
    }

    /// Column `t1` in the type (NaN for `-`). A `step` row: `t1 - t0` is the step size `h`.
    pub(crate) fn t1<T: Float>(&self) -> T {
        T::from_f64(self.t1)
    }

    /// The options of the row: `rtol`, `atol` and, for a `solve` row with a number in
    /// `extra`, `max_steps`; the other fields keep their defaults.
    pub(crate) fn options<T: Float>(&self) -> Options<T> {
        let mut o = Options::default();
        o.rtol = T::from_f64(self.rtol);
        o.atol = T::from_f64(self.atol);
        if self.function == "solve" {
            if let Ok(m) = self.extra.parse::<u32>() {
                o.max_steps = m;
            }
        }
        o
    }

    /// Column `extra` as a whole number (`solve_fixed`: the step count; 0 when not a number).
    pub(crate) fn count(&self) -> u32 {
        self.extra.parse().unwrap_or(0)
    }

    /// Column `extra` as a comma list of numbers in the type (`error_norm`, `hermite`, the
    /// output times of a `solve_dense` input error row); empty when not a list of numbers.
    pub(crate) fn list<T: Float>(&self) -> Vec<T> {
        self.extra
            .split(',')
            .map(|v| v.parse::<f64>().map(T::from_f64))
            .collect::<Result<Vec<T>, _>>()
            .unwrap_or_default()
    }

    /// Column `extra` of a `lu_solve` row (`n;a row by row;b`): `(n, a, b)`; `(0, [], [])`
    /// when it is not of that form.
    pub(crate) fn lu<T: Float>(&self) -> (usize, Vec<T>, Vec<T>) {
        let parts: Vec<&str> = self.extra.split(';').collect();
        let parse = |s: &str| -> Vec<T> {
            s.split(',')
                .filter_map(|v| v.parse::<f64>().ok().map(T::from_f64))
                .collect()
        };
        match parts.as_slice() {
            [n, a, b] => (n.parse().unwrap_or(0), parse(a), parse(b)),
            _ => (0, Vec::new(), Vec::new()),
        }
    }

    /// The output times of a `solve_dense` row: the group of a value row, or the list in
    /// `extra` of an input error row.
    pub(crate) fn t_out<T: Float>(&self) -> Vec<T> {
        if self.times.is_empty() {
            self.list()
        } else {
            self.times.iter().map(|v| T::from_f64(*v)).collect()
        }
    }

    /// The test problem of the row (`None`: no problem, or a matrix name).
    pub(crate) fn problem(&self) -> Option<Problem> {
        Problem::parse(&self.problem)
    }
}

/// What a function gave for a row: the whole result vector (the row checks `values[index]`)
/// and, for a solver, the steps of its counters.
#[derive(Clone, Debug)]
pub(crate) struct Outcome<T> {
    /// The result values.
    pub(crate) values: Vec<T>,
    /// `Stats::steps` of a solver (none for the other functions).
    pub(crate) steps: Option<u32>,
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function and method.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The rows with a step count check (route P).
    pub(crate) step_rows: usize,
    /// The largest route O error, in units of `u * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// Reads `tests/fixtures/cases.tsv` (f64) or `cases_f32.tsv` (f32), with the file checks.
fn read<T: Float>() -> (String, Vec<Case>) {
    let name = if T::MANTISSA_DIGITS == 53 {
        "cases.tsv"
    } else {
        "cases_f32.tsv"
    };
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().expect("no column line").split('\t').collect();
    let col = |c: &str| {
        columns
            .iter()
            .position(|x| *x == c)
            .unwrap_or_else(|| panic!("{name}: no column {c}"))
    };
    let ix: Vec<usize> = [
        "function", "method", "problem", "variant", "t0", "t1", "rtol", "atol", "extra", "index",
        "error", "o", "unit", "scale", "k", "x", "steps",
    ]
    .iter()
    .map(|c| col(c))
    .collect();
    let mut cases: Vec<Case> = lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
            let g = |i: usize| f[ix[i]];
            Case {
                function: g(0).to_string(),
                method: g(1).to_string(),
                problem: g(2).to_string(),
                variant: g(3).to_string(),
                t0: num(g(4)),
                t1: num(g(5)),
                rtol: num(g(6)),
                atol: num(g(7)),
                extra: g(8).to_string(),
                index: g(9).parse().expect("index"),
                error: g(10).to_string(),
                o: num(g(11)),
                unit_eps: g(12) == "eps",
                scale: num(g(13)),
                k: num(g(14)),
                x: (g(15) != "-").then(|| num(g(15))),
                steps: g(16).parse().ok(),
                times: Vec::new(),
            }
        })
        .collect();
    let groups: Vec<(String, Vec<f64>)> = cases
        .iter()
        .filter(|c| c.function == "solve_dense" && c.error == "-")
        .fold(Vec::new(), |mut acc, c| {
            let key = format!("{} {} {} {}", c.method, c.problem, c.rtol, c.atol);
            let t = num(&c.extra);
            match acc.iter_mut().find(|(k, _)| *k == key) {
                Some((_, v)) if v.last().is_some_and(|l| l.to_bits() == t.to_bits()) => {}
                Some((_, v)) => v.push(t),
                None => acc.push((key, vec![t])),
            }
            acc
        });
    for c in cases
        .iter_mut()
        .filter(|c| c.function == "solve_dense" && c.error == "-")
    {
        let key = format!("{} {} {} {}", c.method, c.problem, c.rtol, c.atol);
        if let Some((_, v)) = groups.iter().find(|(k, _)| *k == key) {
            c.times.clone_from(v);
        }
    }
    check_file(name, &cases);
    (name.to_string(), cases)
}

/// The file checks: every (function, method) of the plan has rows; value rows have a bound
/// (`k` at least 16 for unit eps and at least 1 for unit tol, `scale` at least 0); error rows
/// have none; the accessors of [`Case`] parse every row; the Jacobians of the test problems
/// agree with central differences of the right-hand side, and the start values have the
/// lengths of the fixture.
fn check_file(name: &str, cases: &[Case]) {
    for (function, method) in PLAN {
        assert!(
            cases
                .iter()
                .any(|c| c.function == function && c.method == method),
            "{name}: no rows of {function} {method}"
        );
    }
    for c in cases {
        if c.error == "-" {
            let floor = if c.unit_eps { 16.0 } else { 1.0 };
            assert!(
                c.k >= floor && c.scale >= 0.0 && c.o.is_finite(),
                "{name}: {c:?}"
            );
        } else {
            assert!(
                c.o.is_nan() && c.k.is_nan() && c.x.is_none(),
                "{name}: {c:?}"
            );
        }
        let o = c.options::<f64>();
        let _ = (
            c.t0::<f64>(),
            c.t1::<f64>(),
            o.max_steps,
            c.count(),
            c.list::<f64>().len(),
        );
        let _ = (c.lu::<f64>().0, c.t_out::<f64>().len(), &c.variant, c.steps);
        if let Some(p) = c.problem() {
            check_problem(name, p, c);
        }
    }
}

/// The test problem against the fixture: the start values cover the index, the right-hand
/// side is finite at the start, and the Jacobian (where the problem has one) agrees with
/// central differences of the right-hand side.
fn check_problem(name: &str, p: Problem, c: &Case) {
    let y = p.y0::<f64>();
    let n = y.len();
    assert!(c.index < n, "{name}: index {} of {p:?}", c.index);
    let mut dy = vec![0.0; n];
    let t = 0.25;
    p.rhs(t, &y, &mut dy);
    assert!(dy.iter().all(|v| v.is_finite()), "{name}: {p:?}");
    assert!(p.event(t, &y).is_finite());
    let (mut jy, mut jt) = (vec![0.0; n * n], vec![0.0; n]);
    p.jac(t, &y, &mut jy, &mut jt);
    if jy.iter().any(|v| v.is_nan()) {
        return;
    }
    let d = 1e-6;
    for j in 0..n {
        let (mut plus, mut minus) = (y.clone(), y.clone());
        plus[j] += d;
        minus[j] -= d;
        let (mut fu, mut fd) = (vec![0.0; n], vec![0.0; n]);
        p.rhs(t, &plus, &mut fu);
        p.rhs(t, &minus, &mut fd);
        for i in 0..n {
            let fdj = (fu[i] - fd[i]) / (2.0 * d);
            assert!(
                (fdj - jy[i * n + j]).abs() <= 1e-4 * (1.0 + fdj.abs()),
                "{name}: {p:?}"
            );
        }
    }
    let (mut fu, mut fd) = (vec![0.0; n], vec![0.0; n]);
    p.rhs(t + d, &y, &mut fu);
    p.rhs(t - d, &y, &mut fd);
    for i in 0..n {
        let fdt = (fu[i] - fd[i]) / (2.0 * d);
        assert!(
            (fdt - jt[i]).abs() <= 1e-4 * (1.0 + fdt.abs()),
            "{name}: {p:?} df/dt"
        );
    }
}

/// True when `got` is the error that the column `error` names (`InvalidInput:<name>`,
/// `TooManySteps`, `StepSizeTooSmall`, `NonFiniteValue`, `SingularMatrix`).
fn error_matches<T>(want: &str, got: &Error<T>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => matches!(
            (want, got),
            ("TooManySteps", Error::TooManySteps { .. })
                | ("StepSizeTooSmall", Error::StepSizeTooSmall { .. })
                | ("NonFiniteValue", Error::NonFiniteValue { .. })
                | ("SingularMatrix", Error::SingularMatrix { .. })
        ),
    }
}

/// Replays every row of `function` and `method` (`-` for none) through `f(case)`.
///
/// - Column `error` not `-`: `f` must return that error.
/// - Route O: `|y - o| <= k * u * scale` with `y = values[index]`, `u = EPSILON` of `T` for
///   unit `eps` and `u = 1` for unit `tol`.
/// - Route X, where the row has an `x`: `|y - x| <= k * u * scale + |x - o|`.
/// - Route P, where the row and the outcome have a step count: they differ by at most
///   `max(3, fixture steps / 5)`.
pub(crate) fn replay<T, F>(function: &str, method: &str, mut f: F) -> Report
where
    T: Float,
    F: FnMut(&Case) -> Result<Outcome<T>, Error<T>>,
{
    let (name, cases) = read::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for c in cases
        .iter()
        .filter(|c| c.function == function && c.method == method)
    {
        report.rows += 1;
        let at = format!(
            "{name} {function} {method} {} {} t0={} t1={} rtol={} atol={} extra={} index={}",
            c.problem, c.variant, c.t0, c.t1, c.rtol, c.atol, c.extra, c.index
        );
        let got = f(c);
        if c.error != "-" {
            report.error_rows += 1;
            if !got.as_ref().is_err_and(|e| error_matches(&c.error, e)) {
                failures.push(format!("{at}: expected {}, got {got:?}", c.error));
            }
            continue;
        }
        let out = match got {
            Ok(out) => out,
            Err(e) => {
                failures.push(format!("{at}: expected {:e}, got the error {e:?}", c.o));
                continue;
            }
        };
        let Some(y) = out.values.get(c.index).map(|v| v.to_f64()) else {
            failures.push(format!("{at}: no value {}", c.index));
            continue;
        };
        let u = if c.unit_eps { T::EPSILON.to_f64() } else { 1.0 };
        let bound = c.k * u * c.scale;
        if u * c.scale > 0.0 {
            report.worst = report.worst.max((y - c.o).abs() / (u * c.scale));
        }
        if (y - c.o).abs() > bound || y.is_nan() {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                c.o,
                (y - c.o).abs()
            ));
        }
        if let Some(x) = c.x {
            report.x_rows += 1;
            if (y - x).abs() > bound + (x - c.o).abs() {
                failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
            }
        }
        if let (Some(want), Some(got)) = (c.steps, out.steps) {
            report.step_rows += 1;
            if want.abs_diff(got) > (want / 5).max(3) {
                failures.push(format!(
                    "{at}: route P: {got} steps, the mirror made {want}"
                ));
            }
        }
    }
    assert!(report.rows > 0, "{name}: no rows of {function} {method}");
    assert!(
        failures.is_empty(),
        "{name}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    eprintln!(
        "{name} {function} {method}: rows {} error rows {} x rows {} step rows {} worst {:.3}",
        report.rows, report.error_rows, report.x_rows, report.step_rows, report.worst
    );
    report
}
