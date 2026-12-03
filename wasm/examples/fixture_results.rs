//! Prints the native results of the fixture rows, for the replay under Node (`wasm/tests/replay.mjs`).
//! One `R` line per call: type, function number, case, arguments, results (16 hex digits of `to_bits`, `-` for none),
//! status and error field (`-` for none). A callback is a problem number. Then `UNCOVERED` and `END <count>`.
use ricemath_ode::{Accepted, BS23, CASH_KARP, DOPRI5, Error, Float, Options, RK4, RKF45, Stats};
use ricemath_ode::{control, solve, step};
use ricemath_ode_capi::{Fault as CoreFault, fault_of};
use ricemath_ode_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write;
use std::process::ExitCode;
const PROBLEMS: [&str; 7] = [
    "decay",
    "oscillator",
    "logistic",
    "gaussian",
    "kepler",
    "stiff_linear",
    "prothero_robinson",
];
const METHODS: [&str; 5] = ["bs23", "dopri5", "rkf45", "cash_karp", "rk4"];
/// A call: function number, arguments, result.
type Line = (u32, Vec<f64>, Got);
struct Got {
    out: Vec<f64>,
    code: i32,
    field: String,
}
fn num(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}
fn col<'a>(f: &[&'a str], i: usize) -> &'a str {
    f.get(i).copied().unwrap_or("-")
}
fn fl(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}
fn wide<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}
fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".to_string();
    }
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn got_ok(out: Vec<f64>) -> Got {
    Got {
        out,
        code: 0,
        field: String::new(),
    }
}
fn got_err(c: &CoreFault) -> Got {
    let d = c.detail();
    let field = d
        .field
        .iter()
        .map(|b| u8::from_ne_bytes(b.to_ne_bytes()))
        .take_while(|b| *b != 0)
        .map(char::from)
        .collect();
    Got {
        out: Vec::new(),
        code: d.code,
        field,
    }
}
fn core<T: Float>(r: Result<Vec<f64>, Error<T>>) -> Got {
    r.map_or_else(|e| got_err(&fault_of(&e, &[])), got_ok)
}
/// The result of the numbered function of the module crate; a bad call is a failure.
fn via_call<T: Float>(function: u32, args: &[f64]) -> Result<Got, String> {
    let mut out = Vec::new();
    match call::<T>(function, args, &mut out) {
        Ok(()) => Ok(got_ok(out)),
        Err(Fault::Core(c)) => Ok(got_err(&c)),
        Err(Fault::BadCall(why)) => Err(format!("function {function}: bad call: {why}")),
    }
}
/// The test problems of the fixtures, in the operation order of `tools/oracle/formulas.py`.
fn rhs<T: Float>(p: usize, t: T, y: &[T], dy: &mut [T]) {
    let c = T::from_f64;
    match (p, y, dy) {
        (0, [a], [d]) => *d = -*a,
        (1, [a, b], [da, db]) => (*da, *db) = (*b, -*a),
        (2, [a], [d]) => *d = *a * (c(1.0) - *a),
        (3, [a], [d]) => *d = -(c(2.0) * t) * *a,
        (4, [a, b, u, v], [da, db, du, dv]) => {
            let r2 = *a * *a + *b * *b;
            let r3 = r2 * r2.sqrt();
            (*da, *db, *du, *dv) = (*u, *v, -*a / r3, -*b / r3);
        }
        (5, [a, b], [da, db]) => {
            (*da, *db) = (
                c(-501.0) * *a + c(500.0) * *b,
                c(500.0) * *a + c(-501.0) * *b,
            )
        }
        (6, [a], [d]) => *d = c(-10000.0) * (*a - t.sin()) + t.cos(),
        _ => {}
    }
}
fn start<T: Float>(p: usize) -> Vec<T> {
    let c = T::from_f64;
    match p {
        0 | 3 => vec![c(1.0)],
        1 => vec![c(1.0), c(0.0)],
        2 => vec![c(0.1)],
        4 => vec![c(0.5), c(0.0), c(0.0), c(3.0_f64.sqrt())],
        5 => vec![c(2.0), c(0.0)],
        _ => vec![c(0.0)],
    }
}
macro_rules! with_tableau {
    ($m:expr, |$tb:ident| $body:expr) => {
        match $m {
            0 => {
                let $tb = &BS23;
                $body
            }
            1 => {
                let $tb = &DOPRI5;
                $body
            }
            2 => {
                let $tb = &RKF45;
                $body
            }
            3 => {
                let $tb = &CASH_KARP;
                $body
            }
            _ => {
                let $tb = &RK4;
                $body
            }
        }
    };
}
/// The columns of a `cases` row.
struct Ctx<'a, T> {
    name: &'a str,
    variant: &'a str,
    extra: &'a str,
    p: Option<usize>,
    m: Option<u32>,
    t0: T,
    t1: T,
    o: Options<T>,
}
impl<'a, T: Float> Ctx<'a, T> {
    fn new(f: &[&'a str]) -> Self {
        let mut o = Options::<T>::default();
        o.rtol = T::from_f64(num(col(f, 6)));
        o.atol = T::from_f64(num(col(f, 7)));
        if let (true, Ok(k)) = (col(f, 0) == "solve", col(f, 8).parse::<u32>()) {
            o.max_steps = k;
        }
        Ctx {
            name: col(f, 0),
            variant: col(f, 3),
            extra: col(f, 8),
            p: PROBLEMS.iter().position(|n| *n == col(f, 2)),
            m: METHODS
                .iter()
                .position(|n| *n == col(f, 1))
                .and_then(|m| u32::try_from(m).ok()),
            t0: T::from_f64(num(col(f, 4))),
            t1: T::from_f64(num(col(f, 5))),
            o,
        }
    }
    /// The five option values of the argument list.
    fn ov(&self) -> Vec<f64> {
        let o = &self.o;
        vec![
            o.rtol.to_f64(),
            o.atol.to_f64(),
            o.first_step.to_f64(),
            o.max_step.to_f64(),
            f64::from(o.max_steps),
        ]
    }
    /// The comma list of the row, rounded to the type.
    fn list(&self) -> Vec<T> {
        self.extra.split(',').map(|x| T::from_f64(num(x))).collect()
    }
}
fn stats(s: &Stats) -> Vec<f64> {
    [s.steps, s.accepted, s.rejected, s.evaluations, s.jacobians]
        .map(f64::from)
        .to_vec()
}
fn one<T: Float>(function: u32, args: Vec<f64>) -> Result<Vec<Line>, String> {
    Ok(vec![(
        function,
        args.clone(),
        via_call::<T>(function, &args)?,
    )])
}
fn norm_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let v = c.list();
    if v.len() != 6 {
        return Ok(Vec::new());
    }
    one::<T>(
        0,
        [vec![c.o.atol.to_f64(), c.o.rtol.to_f64(), 2.0], wide(&v)].concat(),
    )
}
fn hermite_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let v = c.list();
    let Some((t, rest)) = v.split_last().filter(|_| v.len() == 5) else {
        return Ok(Vec::new());
    };
    one::<T>(
        2,
        [
            vec![t.to_f64(), c.t0.to_f64(), c.t1.to_f64(), 1.0],
            wide(rest),
        ]
        .concat(),
    )
}
fn initial_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let (Some(p), Ok(q)) = (c.p, c.variant.parse::<u32>()) else {
        return Ok(Vec::new());
    };
    let y = start::<T>(p);
    let mut f0 = vec![T::ZERO; y.len()];
    rhs(p, c.t0, &y, &mut f0);
    let mut work = vec![T::ZERO; 2 * y.len()];
    let h = control::initial_step(
        &mut |t, y: &[T], dy: &mut [T]| rhs(p, t, y, dy),
        c.t0,
        c.t1,
        &y,
        &f0,
        q,
        &c.o,
        &mut work,
    );
    let head = vec![fl(p), c.t0.to_f64(), c.t1.to_f64(), f64::from(q)];
    let args = [head, c.ov(), vec![fl(y.len())], wide(&y), wide(&f0)].concat();
    Ok(vec![(1, args, core(h.map(|v| vec![v.to_f64()])))])
}
fn step_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let (Some(p), Some(m)) = (c.p, c.m) else {
        return Ok(Vec::new());
    };
    let (y, h) = (start::<T>(p), c.t1 - c.t0);
    let n = y.len();
    let (mut yn, mut er) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let (done, k0) = with_tableau!(m, |tb| {
        let mut k = vec![T::ZERO; (tb.stages() + 1) * n];
        if let Some(s) = k.get_mut(..n) {
            rhs(p, c.t0, &y, s);
        }
        let k0 = wide(&k);
        (
            step(
                tb,
                &mut |t, y: &[T], dy: &mut [T]| rhs(p, t, y, dy),
                c.t0,
                h,
                &y,
                &mut k,
                &mut yn,
                &mut er,
            ),
            k0,
        )
    });
    let head = vec![f64::from(m), fl(p), c.t0.to_f64(), h.to_f64(), fl(n)];
    let args = [head, wide(&y), k0].concat();
    Ok(vec![(
        3,
        args,
        core(done.map(|()| [wide(&yn), wide(&er)].concat())),
    )])
}
fn solve_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let (Some(p), Some(m)) = (c.p, c.m) else {
        return Ok(Vec::new());
    };
    let with = c.name == "solve_with";
    if c.variant == "short_work" {
        return Ok(Vec::new());
    }
    let mut y = if c.variant == "empty_y" {
        Vec::new()
    } else {
        start::<T>(p)
    };
    let y0 = wide(&y);
    let done = with_tableau!(m, |tb| {
        let mut work = vec![T::ZERO; solve::work_len(tb.stages(), y.len())];
        let f = |t: T, y: &[T], dy: &mut [T]| rhs(p, t, y, dy);
        if with {
            solve::solve_with(
                tb,
                f,
                c.t0,
                c.t1,
                &mut y,
                &c.o,
                &mut work,
                |_: &Accepted<'_, T>| false,
            )
        } else {
            solve(tb, f, c.t0, c.t1, &mut y, &c.o, &mut work)
        }
    });
    let head = if with {
        vec![f64::from(m), fl(p), 0.0]
    } else {
        vec![f64::from(m), fl(p)]
    };
    let args = [
        head,
        vec![c.t0.to_f64(), c.t1.to_f64()],
        c.ov(),
        vec![fl(y0.len())],
        y0,
    ]
    .concat();
    Ok(vec![(
        if with { 6 } else { 5 },
        args,
        core(done.map(|s| [wide(&y), stats(&s)].concat())),
    )])
}
fn lu_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let parts = c.extra.split(';').collect::<Vec<_>>();
    let [n, a, b] = parts.as_slice() else {
        return Ok(Vec::new());
    };
    let list = |s: &str| {
        s.split(',')
            .filter_map(|v| v.parse::<f64>().ok())
            .collect::<Vec<f64>>()
    };
    let factor_args = [vec![num(n)], list(a)].concat();
    let factor = via_call::<T>(14, &factor_args)?;
    if factor.code != 0 {
        return Ok(vec![(14, factor_args, factor)]);
    }
    let solve_args = [vec![num(n)], factor.out.clone(), list(b)].concat();
    let solved = via_call::<T>(15, &solve_args)?;
    Ok(vec![(14, factor_args, factor), (15, solve_args, solved)])
}
fn rows<T: Float>(f: &[&str]) -> Result<Vec<Line>, String> {
    let c = Ctx::<T>::new(f);
    match c.name {
        "error_norm" => norm_row(&c),
        "hermite" => hermite_row(&c),
        "initial_step" => initial_row(&c),
        "step" => step_row(&c),
        "solve" | "solve_with" => solve_row(&c),
        "lu_solve" => lu_row(&c),
        _ => Ok(Vec::new()),
    }
}
/// The error column of a row against the status of its last call.
fn check(f: &[&str], last: &Got) -> Result<(), String> {
    let (kind, name) = col(f, 10).split_once(':').unwrap_or((col(f, 10), ""));
    let kinds = [
        "-",
        "InvalidInput",
        "StepSizeTooSmall",
        "TooManySteps",
        "NonFiniteValue",
        "SingularMatrix",
    ];
    let code = kinds
        .iter()
        .position(|k| *k == kind)
        .and_then(|c| i32::try_from(c).ok());
    if code == Some(last.code) && (name.is_empty() || name == last.field) {
        return Ok(());
    }
    Err(format!(
        "error column {:?}: status {} field {:?}",
        col(f, 10),
        last.code,
        last.field
    ))
}
fn file<T: Float>(
    text: &str,
    name: &str,
    w: &mut impl Write,
    seen: &mut [bool],
    count: &mut usize,
) -> Result<(), String> {
    let ty = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    for (number, line) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'))
        .skip(1)
    {
        let f = line.split('\t').collect::<Vec<_>>();
        let lines = rows::<T>(&f)?;
        if let Some((_, _, last)) = lines.last() {
            check(&f, last).map_err(|e| format!("{name}:{}: {e}", number + 1))?;
        }
        for (function, args, got) in lines {
            let field = if got.field.is_empty() {
                "-"
            } else {
                &got.field
            };
            let line = format!(
                "R\t{ty}\t{function}\t{name}:{}\t{}\t{}\t{}\t{field}",
                number + 1,
                hex(&args),
                hex(&got.out),
                got.code
            );
            writeln!(w, "{line}").map_err(|e| e.to_string())?;
            *count += 1;
            if let Some(s) = seen.get_mut(usize::try_from(function).unwrap_or(usize::MAX)) {
                *s = true;
            }
        }
    }
    Ok(())
}
fn run(w: &mut impl Write) -> Result<(), String> {
    let (mut seen, mut count) = (vec![false; FUNCTION_NAMES.len()], 0);
    file::<f64>(
        include_str!("../../tests/fixtures/cases.tsv"),
        "cases.tsv",
        w,
        &mut seen,
        &mut count,
    )?;
    file::<f32>(
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        "cases_f32.tsv",
        w,
        &mut seen,
        &mut count,
    )?;
    let open = seen
        .iter()
        .enumerate()
        .filter(|(_, s)| !**s)
        .map(|(i, _)| i.to_string())
        .collect::<Vec<_>>();
    writeln!(w, "UNCOVERED {}\nEND {count}", open.join(",")).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    if let Err(e) = run(&mut out) {
        drop(writeln!(std::io::stderr(), "fixture_results: {e}"));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
