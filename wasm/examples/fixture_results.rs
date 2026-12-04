//! Prints the native results of the fixture rows, for the replay under Node (`wasm/tests/replay.mjs`).
//! One `R` line per call: type, function number, case, arguments, results (16 hex digits of `to_bits`, `-` for none),
//! status and error field (`-` for none). A callback is a problem number. Native-only storage checks use `N`; then `UNCOVERED` and `END <count>`.
use ricemath_ode::{Accepted, BS23, CASH_KARP, DOPRI5, Error, Float, Options, RK4, RKF45, Stats};
use ricemath_ode::{control, solve, step};
use ricemath_ode_capi::{Fault as CoreFault, fault_of};
use ricemath_ode_wasm::{FUNCTION_NAMES, Fault, call_with_host};
use std::io::Write;
use std::process::ExitCode;
#[rustfmt::skip]
const PROBLEMS: [&str; 7] = ["decay", "oscillator", "logistic", "gaussian", "kepler", "stiff_linear", "prothero_robinson"];
const METHODS: [&str; 11] = ["bs23", "dopri5", "rkf45", "cash_karp", "rk4", "euler", "midpoint", "heun", "ralston", "ssprk3", "rk38"];
/// A call: function number, arguments, result.
type Line = (u32, Vec<f64>, Got);
struct Got {
    out: Vec<f64>,
    code: i32,
    field: String,
    native_only: bool,
}
#[rustfmt::skip]
fn num(s: &str) -> f64 { s.parse().unwrap_or(f64::NAN) }
#[rustfmt::skip]
fn col<'a>(f: &[&'a str], i: usize) -> &'a str { f.get(i).copied().unwrap_or("-") }
#[rustfmt::skip]
fn fl(v: usize) -> f64 { f64::from(u32::try_from(v).unwrap_or(u32::MAX)) }
#[rustfmt::skip]
fn wide<T: Float>(v: &[T]) -> Vec<f64> { v.iter().map(|x| x.to_f64()).collect() }
#[rustfmt::skip]
fn hex(v: &[f64]) -> String {
    if v.is_empty() { return "-".to_string(); }
    v.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(",")
}
#[rustfmt::skip]
fn got_ok(out: Vec<f64>) -> Got { Got { out, code: 0, field: String::new(), native_only: false } }
#[rustfmt::skip]
fn got_err(c: &CoreFault) -> Got {
    let d = c.detail();
    let field = d.field.iter().map(|b| u8::from_ne_bytes(b.to_ne_bytes())).take_while(|b| *b != 0).map(char::from).collect();
    Got { out: Vec::new(), code: d.code, field, native_only: false }
}
fn core<T: Float>(r: Result<Vec<f64>, Error<T>>) -> Got {
    r.map_or_else(|e| got_err(&fault_of(&e, &[])), got_ok)
}
/// The result of the numbered function of the module crate; a bad call is a failure.
fn via_call<T: Float>(function: u32, args: &[f64]) -> Result<Got, String> {
    let mut out = Vec::new();
    let mut packed = args.to_vec();
    for (index, offset) in match function {
        6 => &[(2, 300.0)][..], 9 | 10 => &[(2, 200.0)][..],
        26 | 27 => &[(1, 100.0)][..], _ => &[][..],
    } {
        if let Some(slot) = packed.get_mut(*index) { *slot += offset; }
    }
    match call_with_host::<T>(function, &packed, &mut out, host::<T>) {
        Ok(()) => Ok(got_ok(out)),
        Err(Fault::Core(c)) => Ok(got_err(&c)),
        Err(Fault::BadCall(why)) => Err(format!("function {function}: bad call: {why}")),
    }
}
/// Native host uses the same packed callback buffers as the WebAssembly host.
#[rustfmt::skip]
fn host<T: Float>(slot: u32, t: f64, io: &mut [f64]) -> f64 {
    let p = usize::try_from(slot % 100).unwrap_or(0);
    if slot >= 300 { return 0.0; }
    if slot >= 200 {
        let y = io.get(1..).unwrap_or_default();
        return if p == 0 { T::from_f64(*y.first().unwrap_or(&0.0)) - T::from_f64(0.5) }
            else { T::from_f64(*y.get(usize::from(p == 4)).unwrap_or(&0.0)) }.to_f64();
    }
    let n = if slot >= 100 { (0..io.len()).find(|n| n * n + 2 * n + 1 == io.len()).unwrap_or(0) }
        else { io.len().saturating_sub(1) / 2 };
    let y = io.iter().skip(1).take(n).map(|v| T::from_f64(*v)).collect::<Vec<_>>();
    let mut out = vec![T::ZERO; io.len().saturating_sub(n + 1)];
    if slot < 100 { rhs(p, T::from_f64(t), &y, &mut out); }
    else {
        let c = T::from_f64;
        match p {
            0 => { if let Some(v) = out.first_mut() { *v = -T::ONE; } }
            1 => { out = vec![T::ZERO,T::ONE,-T::ONE,T::ZERO,T::ZERO,T::ZERO]; }
            2 => { out = vec![T::ONE-c(2.0)*y.first().copied().unwrap_or(T::ZERO),T::ZERO]; }
            3 => { out = vec![-c(2.0)*c(t),-c(2.0)*y.first().copied().unwrap_or(T::ZERO)]; }
            5 => { out = vec![c(-501.0),c(500.0),c(500.0),c(-501.0),T::ZERO,T::ZERO]; }
            6 => { out = vec![c(-10000.0),c(10000.0)*c(t).cos()-c(t).sin()]; }
            _ => {}
        }
    }
    for (v, x) in io.iter_mut().skip(n + 1).zip(out) { *v = x.to_f64(); }
    0.0
}
/// The test problems of the fixtures, in the operation order of `tools/oracle/formulas.py`.
#[rustfmt::skip]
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
        (5, [a, b], [da, db]) => (*da, *db) = (c(-501.0) * *a + c(500.0) * *b, c(500.0) * *a + c(-501.0) * *b),
        (6, [a], [d]) => *d = c(-10000.0) * (*a - t.sin()) + t.cos(),
        _ => {}
    }
}
#[rustfmt::skip]
fn start<T: Float>(p: usize) -> Vec<T> {
    let c = T::from_f64;
    match p {
        0 | 3 => vec![c(1.0)], 1 => vec![c(1.0), c(0.0)], 2 => vec![c(0.1)],
        4 => vec![c(0.5), c(0.0), c(0.0), c(3.0_f64.sqrt())], 5 => vec![c(2.0), c(0.0)], _ => vec![c(0.0)],
    }
}
#[rustfmt::skip]
macro_rules! with_tableau {
    ($m:expr, |$tb:ident| $body:expr) => {
        match $m {
            0 => { let $tb = &BS23; $body } 1 => { let $tb = &DOPRI5; $body } 2 => { let $tb = &RKF45; $body }
            3 => { let $tb = &CASH_KARP; $body } _ => { let $tb = &RK4; $body }
        }
    };
}
/// The columns of a `cases` row.
#[rustfmt::skip]
struct Ctx<'a, T> {
    name: &'a str, variant: &'a str, extra: &'a str,
    p: Option<usize>, m: Option<u32>, t0: T, t1: T, o: Options<T>,
}
impl<'a, T: Float> Ctx<'a, T> {
    #[rustfmt::skip]
    fn new(f: &[&'a str]) -> Self {
        let mut o = Options::<T>::default();
        o.rtol = T::from_f64(num(col(f, 6)));
        o.atol = T::from_f64(num(col(f, 7)));
        if let (true, Ok(k)) = (col(f, 0) == "solve", col(f, 8).parse::<u32>()) {
            o.max_steps = k;
        }
        Ctx {
            name: col(f, 0), variant: col(f, 3), extra: col(f, 8),
            p: PROBLEMS.iter().position(|n| *n == col(f, 2)),
            m: METHODS.iter().position(|n| *n == col(f, 1)).and_then(|m| u32::try_from(m).ok()),
            t0: T::from_f64(num(col(f, 4))), t1: T::from_f64(num(col(f, 5))), o,
        }
    }
    /// The five option values of the argument list.
    #[rustfmt::skip]
    fn ov(&self) -> Vec<f64> {
        let o = &self.o;
        vec![o.rtol.to_f64(), o.atol.to_f64(), o.first_step.to_f64(), o.max_step.to_f64(), f64::from(o.max_steps)]
    }
    /// The comma list of the row, rounded to the type.
    fn list(&self) -> Vec<T> {
        self.extra.split(',').map(|x| T::from_f64(num(x))).collect()
    }
}
#[rustfmt::skip]
fn stats(s: &Stats) -> Vec<f64> {
    [s.steps, s.accepted, s.rejected, s.evaluations, s.jacobians].map(f64::from).to_vec()
}
#[rustfmt::skip]
fn one<T: Float>(function: u32, args: &[f64]) -> Result<Vec<Line>, String> {
    Ok(vec![(function, args.to_vec(), via_call::<T>(function, args)?)])
}
#[rustfmt::skip]
fn norm_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let v = c.list();
    if v.len() != 6 { return Ok(Vec::new()); }
    one::<T>(0, &[vec![c.o.atol.to_f64(), c.o.rtol.to_f64(), 2.0], wide(&v)].concat())
}
#[rustfmt::skip]
fn hermite_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let v = c.list();
    let Some((t, rest)) = v.split_last().filter(|_| v.len() == 5) else { return Ok(Vec::new()) };
    one::<T>(2, &[vec![t.to_f64(), c.t0.to_f64(), c.t1.to_f64(), 1.0], wide(rest)].concat())
}
#[rustfmt::skip]
fn initial_row<T: Float>(c: &Ctx<'_, T>) -> Vec<Line> {
    let (Some(p), Ok(q)) = (c.p, c.variant.parse::<u32>()) else { return Vec::new() };
    let y = start::<T>(p);
    let mut f0 = vec![T::ZERO; y.len()];
    rhs(p, c.t0, &y, &mut f0);
    let mut work = vec![T::ZERO; 2 * y.len()];
    let h = control::initial_step(&mut |t, y: &[T], dy: &mut [T]| rhs(p, t, y, dy), c.t0, c.t1, &y, &f0, q, &c.o, &mut work);
    let head = vec![fl(p), c.t0.to_f64(), c.t1.to_f64(), f64::from(q)];
    let args = [head, c.ov(), vec![fl(y.len())], wide(&y), wide(&f0)].concat();
    vec![(1, args, core(h.map(|v| vec![v.to_f64()])))]
}
#[rustfmt::skip]
fn step_row<T: Float>(c: &Ctx<'_, T>) -> Vec<Line> {
    let (Some(p), Some(m)) = (c.p, c.m) else { return Vec::new() };
    let (y, h) = (start::<T>(p), c.t1 - c.t0);
    let n = y.len();
    let (mut yn, mut er) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let (done, k0) = with_tableau!(m, |tb| {
        let mut k = vec![T::ZERO; (tb.stages() + 1) * n];
        if let Some(s) = k.get_mut(..n) { rhs(p, c.t0, &y, s); }
        let k0 = wide(&k);
        (step(tb, &mut |t, y: &[T], dy: &mut [T]| rhs(p, t, y, dy), c.t0, h, &y, &mut k, &mut yn, &mut er), k0)
    });
    let head = vec![f64::from(m), fl(p), c.t0.to_f64(), h.to_f64(), fl(n)];
    let args = [head, wide(&y), k0].concat();
    vec![(3, args, core(done.map(|()| [wide(&yn), wide(&er)].concat())))]
}
#[rustfmt::skip]
fn solve_row<T: Float>(c: &Ctx<'_, T>) -> Vec<Line> {
    let (Some(p), Some(m)) = (c.p, c.m) else { return Vec::new() };
    let with = c.name == "solve_with";
    let mut y = if c.variant == "empty_y" { Vec::new() } else { start::<T>(p) };
    let y0 = wide(&y);
    let done = with_tableau!(m, |tb| {
        let mut work = vec![T::ZERO; solve::work_len(tb.stages(), y.len()) - usize::from(c.variant == "short_work")];
        let f = |t: T, y: &[T], dy: &mut [T]| rhs(p, t, y, dy);
        if with {
            solve::solve_with(tb, f, c.t0, c.t1, &mut y, &c.o, &mut work, |_: &Accepted<'_, T>| false)
        } else {
            solve(tb, f, c.t0, c.t1, &mut y, &c.o, &mut work)
        }
    });
    let head = if with { vec![f64::from(m), fl(p), 0.0] } else { vec![f64::from(m), fl(p)] };
    let args = [head, vec![c.t0.to_f64(), c.t1.to_f64()], c.ov(), vec![fl(y0.len())], y0].concat();
    let mut got = core(done.map(|s| [wide(&y), stats(&s)].concat()));
    got.native_only = c.variant == "short_work";
    vec![(if with { 6 } else { 5 }, args, got)]
}
#[rustfmt::skip]
fn lu_row<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let parts = c.extra.split(';').collect::<Vec<_>>();
    let [n, a, b] = parts.as_slice() else { return Ok(Vec::new()) };
    let list = |s: &str| s.split(',').filter_map(|v| v.parse::<f64>().ok()).collect::<Vec<f64>>();
    let factor_args = [vec![num(n)], list(a)].concat();
    let size = n.parse::<usize>().map_err(|e| e.to_string())?;
    if list(a).len() != size * size {
        let mut matrix = list(a).into_iter().map(T::from_f64).collect::<Vec<_>>();
        let mut got = core(ricemath_ode::linalg::lu_factor(&mut matrix, size, &mut vec![0; size]).map(|()| wide(&matrix)));
        got.native_only = true;
        return Ok(vec![(14, factor_args, got)]);
    }
    let factor = via_call::<T>(14, &factor_args)?;
    if factor.code != 0 { return Ok(vec![(14, factor_args, factor)]); }
    let solve_args = [vec![num(n)], factor.out.clone(), list(b)].concat();
    let solved = via_call::<T>(15, &solve_args)?;
    Ok(vec![(14, factor_args, factor), (15, solve_args, solved)])
}
fn rows<T: Float>(f: &[&str]) -> Result<Vec<Line>, String> {
    let c = Ctx::<T>::new(f);
    match c.name {
        "error_norm" => norm_row(&c),
        "hermite" => hermite_row(&c),
        "initial_step" => Ok(initial_row(&c)),
        "step" => Ok(step_row(&c)),
        "solve" | "solve_with" => Ok(solve_row(&c)),
        "lu_solve" => lu_row(&c),
        _ => Ok(Vec::new()),
    }
}
/// The error column of a row against the status of its last call.
#[rustfmt::skip]
fn check(f: &[&str], last: &Got) -> Result<(), String> {
    let (kind, name) = col(f, 10).split_once(':').unwrap_or((col(f, 10), ""));
    let kinds = ["-", "InvalidInput", "StepSizeTooSmall", "TooManySteps", "NonFiniteValue", "SingularMatrix"];
    let code = kinds.iter().position(|k| *k == kind).and_then(|c| i32::try_from(c).ok());
    if code == Some(last.code) && (name.is_empty() || name == last.field) { return Ok(()); }
    Err(format!("error column {:?}: status {} field {:?}", col(f, 10), last.code, last.field))
}
#[rustfmt::skip]
fn file<T: Float>(text: &str, name: &str, w: &mut impl Write, seen: &mut [bool], count: &mut usize) -> Result<(), String> {
    let ty = if T::MANTISSA_DIGITS == 53 { "f64" } else { "f32" };
    for (number, line) in text.lines().enumerate().filter(|(_, l)| !l.starts_with('#')).skip(1) {
        let f = line.split('\t').collect::<Vec<_>>();
        let lines = rows::<T>(&f)?;
        if let Some((_, _, last)) = lines.last() {
            check(&f, last).map_err(|e| format!("{name}:{}: {e}", number + 1))?;
        }
        for (function, args, got) in lines {
            let field = if got.field.is_empty() { "-" } else { &got.field };
            let tag = if got.native_only { "N" } else { "R" };
            let line = format!("{tag}\t{ty}\t{function}\t{name}:{}\t{}\t{}\t{}\t{field}", number + 1, hex(&args), hex(&got.out), got.code);
            writeln!(w, "{line}").map_err(|e| e.to_string())?;
            if got.native_only { continue; }
            *count += 1;
            if let Some(s) = seen.get_mut(usize::try_from(function).unwrap_or(usize::MAX)) { *s = true; }
        }
    }
    Ok(())
}
#[rustfmt::skip]
fn run(w: &mut impl Write) -> Result<(), String> {
    let (mut seen, mut count) = (vec![false; FUNCTION_NAMES.len()], 0);
    file::<f64>(include_str!("../../tests/fixtures/cases.tsv"), "cases.tsv", w, &mut seen, &mut count)?;
    file::<f32>(include_str!("../../tests/fixtures/cases_f32.tsv"), "cases_f32.tsv", w, &mut seen, &mut count)?;
    let open = seen.iter().enumerate().filter(|(_, s)| !**s).map(|(i, _)| i.to_string()).collect::<Vec<_>>();
    writeln!(w, "UNCOVERED {}\nEND {count}", open.join(",")).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}
#[rustfmt::skip]
fn main() -> ExitCode {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    run(&mut out).map_or_else(|e| { drop(writeln!(std::io::stderr(), "fixture_results: {e}")); ExitCode::FAILURE }, |()| ExitCode::SUCCESS)
}
