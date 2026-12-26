//! Prints the native results of the fixture rows, for the replay under Node (`wasm/tests/replay.mjs`).
//! One `R` line per distinct call: type, function number, case, arguments, results (16 hex digits of `to_bits`, `-` for none),
//! status and error field (`-` for none). A callback is a problem number. Native-only storage/tableau checks use `N`; `T` rows supply shared transcendental callback inputs.
//! An optional ninth column carries set bits, index, time bits and reason. Then `UNCOVERED` and `END <count>`.
use ricemath_ode::{Accepted, BS23, CASH_KARP, DOPRI5, Error, Float, Options, RK4, RKF45, Stats};
use ricemath_ode::{control, solve, step};
use ricemath_ode_capi::{Fault as CoreFault, fault_of};
use ricemath_ode_wasm::{FUNCTION_NAMES, Fault, call_with_host};
use std::io::Write;
use std::process::ExitCode;
#[rustfmt::skip]
const PROBLEMS: [&str; 7] = ["decay", "oscillator", "logistic", "gaussian", "kepler", "stiff_linear", "prothero_robinson"];
const METHODS: [&str; 11] = [
    "bs23",
    "dopri5",
    "rkf45",
    "cash_karp",
    "rk4",
    "euler",
    "midpoint",
    "heun",
    "ralston",
    "ssprk3",
    "rk38",
];
/// A call: function number, arguments, result.
type Line = (u32, Vec<f64>, Got);
struct Got {
    out: Vec<f64>,
    code: i32,
    field: String,
    native_only: bool,
    detail: String,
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
fn got_ok(out: Vec<f64>) -> Got { Got { out, code: 0, field: String::new(), native_only: false, detail: "-".to_string() } }
#[rustfmt::skip]
fn got_err(c: &CoreFault) -> Got {
    let d = c.detail();
    let field = d.field.iter().map(|b| u8::from_ne_bytes(b.to_ne_bytes())).take_while(|b| *b != 0).map(char::from).collect();
    let reason = d.reason.iter().map(|b| u8::from_ne_bytes(b.to_ne_bytes())).take_while(|b| *b != 0).map(char::from).collect::<String>();
    let detail = format!("{}|{}|{:016x}|{}",d.set,d.index,d.found_value.to_bits(),if reason.is_empty() {"-"} else {&reason});
    Got { out: Vec::new(), code: d.code, field, native_only: false, detail }
}
fn core<T: Float>(r: Result<Vec<f64>, Error<T>>) -> Got {
    r.map_or_else(|e| got_err(&fault_of(&e, &[])), got_ok)
}
/// The result of the numbered function of the module crate; a bad call is a failure.
fn via_call<T: Float>(function: u32, args: &[f64]) -> Result<Got, String> {
    let mut out = Vec::new();
    let mut packed = args.to_vec();
    for (index, offset) in match function {
        6 => &[(2, 300.0)][..],
        9 | 10 => &[(2, 200.0)][..],
        26 | 27 => &[(1, 100.0)][..],
        _ => &[][..],
    } {
        if let Some(slot) = packed.get_mut(*index) {
            *slot += offset;
        }
    }
    match call_with_host::<T>(function, &packed, &mut out, host::<T>) {
        Ok(()) => Ok(got_ok(out)),
        Err(Fault::Core(c)) => Ok(got_err(&c)),
        Err(Fault::BadCall(why)) => Err(format!("function {function}: bad call: {why}")),
    }
}
type TrigTable = std::collections::BTreeMap<u64, (f64, f64)>;
thread_local! {
    static TRIG: core::cell::RefCell<TrigTable> = const { core::cell::RefCell::new(std::collections::BTreeMap::new()) };
}
/// Native host uses the same packed callback buffers as the WebAssembly host.
#[rustfmt::skip]
fn host<T: Float>(slot: u32, t: f64, io: &mut [f64]) -> f64 {
    let p = usize::try_from(slot % 100).unwrap_or(0);
    if p == 6 { TRIG.with(|table| table.borrow_mut().insert(t.to_bits(),(t.sin(),t.cos()))); }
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
    if slot < 100 {
        rhs(p, T::from_f64(t), &y, &mut out);
        if p == 6 { if let (Some(y),Some(d)) = (y.first(),out.first_mut()) {
            *d = T::from_f64(-10000.0) * (*y - T::from_f64(t.sin())) + T::from_f64(t.cos());
        }}
    }
    else {
        let c = T::from_f64;
        match p {
            0 => { if let Some(v) = out.first_mut() { *v = -T::ONE; } }
            1 => { out = vec![T::ZERO,T::ONE,-T::ONE,T::ZERO,T::ZERO,T::ZERO]; }
            2 => { out = vec![T::ONE-c(2.0)*y.first().copied().unwrap_or(T::ZERO),T::ZERO]; }
            3 => { out = vec![-c(2.0)*c(t),-c(2.0)*y.first().copied().unwrap_or(T::ZERO)]; }
            5 => { out = vec![c(-501.0),c(500.0),c(500.0),c(-501.0),T::ZERO,T::ZERO]; }
            6 => { out = vec![c(-10000.0),c(10000.0)*c(t.cos())-c(t.sin())]; }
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
    let Some(p) = c.p else { return Vec::new() };
    let q = c.variant.parse::<u32>().unwrap_or(2);
    let y = start::<T>(p);
    let mut f0 = vec![T::ZERO; y.len()];
    rhs(p, c.t0, &y, &mut f0);
    let mut work = vec![T::ZERO; 2 * y.len() - usize::from(c.variant == "short_work")];
    let h = control::initial_step(&mut |t, y: &[T], dy: &mut [T]| rhs(p, t, y, dy), c.t0, c.t1, &y, &f0, q, &c.o, &mut work);
    let head = vec![fl(p), c.t0.to_f64(), c.t1.to_f64(), f64::from(q)];
    let args = [head, c.ov(), vec![fl(y.len())], wide(&y), wide(&f0)].concat();
    let mut got=core(h.map(|v|vec![v.to_f64()])); got.native_only=c.variant=="short_work";
    vec![(1,args,got)]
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
#[rustfmt::skip]
fn other_case<T: Float>(c: &Ctx<'_, T>) -> Result<Vec<Line>, String> {
    let Some(p) = c.p else { return Ok(Vec::new()) };
    let mut y = start::<T>(p);
    let n = fl(y.len());
    let mut head = vec![f64::from(c.m.unwrap_or(0)), fl(p)];
    let (function, tail) = match c.name {
        "solve_fixed" => (11, vec![c.t0.to_f64(), c.t1.to_f64(), num(c.extra), n]),
        "solve_dense" => {
            let times = if c.extra == "-" { vec![c.t1.to_f64()] } else { wide(&c.list()) };
            head.extend([c.t0.to_f64()]); head.extend(c.ov()); head.extend([n, fl(times.len())]);
            head.extend(wide(&y)); head.extend(times);
            if c.variant == "short_y_out" {
                let size = y.len();
                let got = with_tableau!(c.m.unwrap_or(0), |tb| {
                    let times = c.list(); let mut out=vec![T::ZERO;y.len()*times.len()-1];
                    ricemath_ode::solve_dense(tb,|t,y,dy| rhs(p,t,y,dy),c.t0,&mut y,&times,&mut out,&c.o,&mut vec![T::ZERO;solve::work_len(tb.stages(),size)])
                });
                let mut got=core(got.map(|_|Vec::new())); got.native_only=true;
                return Ok(vec![(7,head,got)]);
            }
            return one::<T>(7, &head);
        }
        "solve_event" => { head.push(fl(p)); (9, [vec![c.t0.to_f64(),c.t1.to_f64()],c.ov(),vec![n]].concat()) }
        "rosenbrock23_step" => { head = vec![fl(p),fl(p)]; (26, vec![c.t0.to_f64(),(c.t1-c.t0).to_f64(),n]) }
        "rosenbrock23" => { head = vec![fl(p),fl(p)]; (27,[vec![c.t0.to_f64(),c.t1.to_f64()],c.ov(),vec![n]].concat()) }
        _ => return Ok(Vec::new()),
    };
    head.extend(tail); head.extend(wide(&y));
    if c.variant.starts_with("short_") {
        let mut work = vec![T::ZERO; 64*y.len()-usize::from(c.variant == "short_work")];
        let mut pivots = vec![0;y.len()-usize::from(c.variant == "short_pivots")];
        let done = if function == 27 {
            work.truncate(ricemath_ode::rosenbrock23_work_len(y.len())-usize::from(c.variant == "short_work"));
            ricemath_ode::rosenbrock23(|t,y,dy| rhs(p,t,y,dy),|_,_,_,_| {},c.t0,c.t1,&mut y,&c.o,&mut work,&mut pivots)
        } else {
            with_tableau!(c.m.unwrap_or(0), |tb| {
                work.truncate(solve::work_len(tb.stages(),y.len())-usize::from(c.variant == "short_work"));
                if function == 11 {
                    ricemath_ode::solve_fixed(tb,|t,y,dy| rhs(p,t,y,dy),c.t0,c.t1,c.extra.parse::<u32>().unwrap_or(0),&mut y,&mut work)
                } else {
                    let times = c.list(); let mut out = vec![T::ZERO; y.len()*times.len()-1];
                    ricemath_ode::solve_dense(tb,|t,y,dy| rhs(p,t,y,dy),c.t0,&mut y,&times,&mut out,&c.o,&mut work)
                }
            })
        };
        let mut got = core(done.map(|_| Vec::new())); got.native_only = true;
        return Ok(vec![(function,head,got)]);
    }
    one::<T>(function, &head)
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
        _ => other_case(&c),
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
    let mut emitted = std::collections::BTreeSet::new();
    for (number, line) in text.lines().enumerate().filter(|(_, l)| !l.starts_with('#')).skip(1) {
        let mut f = line.split('\t').collect::<Vec<_>>();
        let times = if col(&f,0)=="solve_dense" && col(&f,8)=="-" {
            text.lines().map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r|
                col(r,0)=="solve_dense" && col(r,1)==col(&f,1) && col(r,2)==col(&f,2) &&
                col(r,6)==col(&f,6) && col(r,7)==col(&f,7) && col(r,9)=="0" && col(r,10)=="-")
                .map(|r|col(&r,5).to_string()).collect::<Vec<_>>().join(",")
        } else {String::new()};
        if !times.is_empty() {if let Some(extra)=f.get_mut(8){*extra=&times;}}
        let lines = rows::<T>(&f)?;
        if let Some((_, _, last)) = lines.last() {
            check(&f, last).map_err(|e| format!("{name}:{}: {e}", number + 1))?;
        }
        for (function, args, got) in lines {
            if !got.native_only && !emitted.insert((function,hex(&args))) { continue; }
            let field = if got.field.is_empty() { "-" } else { &got.field };
            let tag = if got.native_only { "N" } else { "R" };
            let line = format!("{tag}\t{ty}\t{function}\t{name}:{}\t{}\t{}\t{}\t{field}", number + 1, hex(&args), hex(&got.out), got.code);
            let line = format!("{line}\t{}",got.detail);
            writeln!(w, "{line}").map_err(|e| e.to_string())?;
            if got.native_only { continue; }
            *count += 1;
            if let Some(s) = seen.get_mut(usize::try_from(function).unwrap_or(usize::MAX)) { *s = true; }
        }
    }
    Ok(())
}
#[rustfmt::skip]
fn integral_rows<T: Float>(f: &[&str], m: usize, p: usize, y: &[f64]) -> Result<Vec<Line>,String> {
    let opts = |rtol,atol| vec![rtol,atol,0.0,f64::INFINITY,100_000.0];
    let parts = (3..11).map(|i| col(f,i).split(';').collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut rows = Vec::new();
    for i in 0..parts.first().map_or(0,Vec::len) {
        let get = |j:usize| parts.get(j).and_then(|p| p.get(i)).copied().unwrap_or("-");
        let what=get(0); let mut yy=y.to_vec(); let mut t0=0.0;let mut t1=num(get(1));let mut o=opts(num(get(2)),num(get(3)));
        match what {
            "t0"=>t0=f64::NAN,"t1"=>t1=f64::INFINITY,"empty"=>yy.clear(),
            "nonfinite"=>{if let Some(v)=yy.first_mut(){*v=f64::NAN;}},
            "rtol"=>{if let Some(v)=o.first_mut(){*v = -1.0;}},
            "steps"=>{if let Some(v)=o.last_mut(){*v=1.0;}},_=>{}
        }
        let args=[vec![fl(m),fl(p),t0,t1],o,vec![fl(yy.len())],yy,vec![0.0;y.len()]].concat();
        if what=="integral" || what=="work" {
            let mut yy=start::<T>(p);let mut integral=vec![T::ZERO;if what=="integral"{0}else{yy.len()}];
            let mut options=Options::default();options.rtol=T::from_f64(num(get(2)));options.atol=T::from_f64(num(get(3)));
            let done=with_tableau!(m,|tb|ricemath_ode::dense::solve_integral(tb,|t,y,dy|rhs(p,t,y,dy),T::ZERO,T::from_f64(t1),&mut yy,&mut integral,&options,&mut vec![T::ZERO;if what=="work"{0}else{64}]));
            let mut got=core(done.map(|_|Vec::new()));got.native_only=true;rows.push((8,args,got));
        } else {
            let mut args=args;
            if what=="empty" {args.pop();}
            rows.extend(one::<T>(8,&args)?);
        }
    } Ok(rows)
}
#[rustfmt::skip]
fn linalg_rows<T: Float>(name: &str, f: &[&str]) -> Result<Vec<Line>,String> {
    let list = |s: &str| s.split([',',';']).filter_map(|x| x.parse::<f64>().ok()).map(|v| T::from_f64(v).to_f64()).collect::<Vec<_>>();
    let v = |i| num(col(f,i));
    let n = col(f,3).parse::<usize>().map_err(|e| e.to_string())?;
    let band = name == "band_lu" || col(f,0) == "band_lu_det";
    let matrix = list(col(f,if name == "lu_rcond" {4} else {6}));
    let mut head = vec![fl(n)];
    if name=="lu_extras" && col(f,9)=="SingularMatrix" {
        return one::<T>(20,&[head,matrix,vec![0.0;n],list(col(f,7))].concat());
    }
    let data = if band {
        let kl = col(f,4).parse::<usize>().map_err(|e| e.to_string())?;
        let ku = col(f,5).parse::<usize>().map_err(|e| e.to_string())?;
        head.extend([fl(kl),fl(ku)]);
        let width = 2*kl+ku+1;
        let mut ab = vec![f64::NAN;n*width];
        for r in 0..n { for c in r.saturating_sub(kl)..n.min(r+ku+1) {
            if let (Some(to),Some(from)) = (ab.get_mut(kl+ku+r-c+c*width),matrix.get(r*n+c)) { *to = *from; }
        }} ab
    } else { matrix.clone() };
    if col(f,0) == "matrix_norm1" { return one::<T>(22,&[head,data].concat()); }
    let factor_args = [head.clone(),data].concat();
    let factor = via_call::<T>(if band {17} else {14},&factor_args)?;
    let mut rows = vec![(if band {17} else {14},factor_args,factor)];
    if !band { rows.extend(one::<T>(22,&[vec![fl(n)],matrix].concat())?); }
    let Some((_,_,factor)) = rows.first() else { return Ok(rows) };
    if factor.code != 0 { return Ok(rows); }
    let function = match col(f,0) { "lu_det"=>19,"lu_solve_transpose"=>20,"band_lu_det"=>21,"lu_rcond1"=>23,_=>18 };
    if function == 23 { head.push(v(5)); }
    head.extend(factor.out.clone());
    if function == 18 || function == 20 { head.extend(list(col(f,7))); }
    rows.extend(one::<T>(function,&head)?); Ok(rows)
}
/// Expand each supplementary fixture row into the ABI's argument layout.
#[rustfmt::skip]
fn extra<T: Float>(name: &str, f: &[&str]) -> Result<Vec<Line>, String> {
    let list = |s: &str| s.split([',',';']).filter_map(|x| x.parse::<f64>().ok()).map(|v| T::from_f64(v).to_f64()).collect::<Vec<_>>();
    let v = |i| num(col(f,i));
    let p = PROBLEMS.iter().position(|p| *p == col(f,2)).unwrap_or(0);
    let m = METHODS.iter().position(|m| *m == col(f,1)).unwrap_or(0);
    let mut y = wide(&start::<T>(p));
    let opts = |rtol,atol| vec![rtol,atol,0.0,f64::INFINITY,100_000.0];
    match name {
        "fixed_tableaus" | "fixed_richardson" => {
            if col(f,9) == "error" {
                let what = col(f,5);
                let bad = ricemath_ode::Tableau::new("bad",[[0.0]],[1.0],[0.0],[0.0],0,0,false);
                let steps = if what=="steps" {u32::MAX} else {4};
                let mut yy=vec![T::ONE]; let mut er=vec![T::ZERO;usize::from(what!="err")];
                let mut work=vec![T::ZERO;ricemath_ode::fixed::richardson_work_len(4,1)-usize::from(what=="work")];
                let done = if what=="tableau" {
                    ricemath_ode::fixed::solve_fixed_richardson(&bad,|_,y,dy|rhs(0,T::ZERO,y,dy),T::ZERO,T::ONE,steps,&mut yy,&mut er,&mut work)
                } else {
                    ricemath_ode::fixed::solve_fixed_richardson(&RK4,|_,y,dy|rhs(0,T::ZERO,y,dy),T::ZERO,T::ONE,steps,&mut yy,&mut er,&mut work)
                };
                let mut got=core(done.map(|_|Vec::new()));
                if got.field!=what {return Err(format!("Richardson {what}: {}",got.field));}
                got.native_only=true; return Ok(vec![(13,vec![fl(m),f64::from(steps)],got)]);
            }
            if p == 2 { y = vec![T::from_f64(0.25).to_f64()]; }
            one::<T>(if name == "fixed_tableaus" {11} else {13}, &[vec![fl(m),fl(p),0.0,1.0,v(3),fl(y.len())],y].concat())
        }
        "event_dir" => one::<T>(10,&[vec![fl(m),fl(p),fl(p),v(6),v(7)],opts(v(8),v(9)),vec![v(3),fl(y.len())],y].concat()),
        "rosenbrock23_fd" => {
            let args=[vec![fl(p),0.0,v(3)],opts(v(4),v(5)),vec![fl(y.len())],y].concat();
            let field=col(f,7);
            if field=="InvalidInput:work" || field=="InvalidInput:pivots" {
                let mut yy=start::<T>(p); let n=yy.len(); let mut o=Options::default();o.rtol=T::from_f64(v(4));o.atol=T::from_f64(v(5));
                let done=ricemath_ode::rosenbrock23::rosenbrock23_fd(|t,y,dy|rhs(p,t,y,dy),T::ZERO,T::from_f64(v(3)),&mut yy,&o,&mut vec![T::ZERO;ricemath_ode::rosenbrock23::rosenbrock23_fd_work_len(n)-usize::from(field=="InvalidInput:work")],&mut vec![0;n-usize::from(field=="InvalidInput:pivots")]);
                let mut got=core(done.map(|_|Vec::new()));got.native_only=true;return Ok(vec![(29,args,got)]);
            }
            one::<T>(29,&args)
        },
        "fd_jacobian" => {
            y = list(col(f,4));
            let yy = y.iter().map(|v| T::from_f64(*v)).collect::<Vec<_>>();
            let mut f0 = vec![T::ZERO;y.len()]; rhs(p,T::from_f64(v(3)),&yy,&mut f0);
            let args = [vec![fl(p),v(3),fl(y.len())],y,wide(&f0)].concat();
            if col(f,1) == "E" {
                let n = yy.len(); let (mut jy,mut jt,mut work)=(vec![T::ZERO;n*n],vec![T::ZERO;n],vec![T::ZERO;2*n]);
                let mut got = core(ricemath_ode::rosenbrock23::fd_jacobian(&mut |t,y,dy| rhs(p,t,y,dy),T::from_f64(v(3)),&yy,&[],&mut jy,&mut jt,&mut work).map(|()|Vec::new()));
                got.native_only=true; return Ok(vec![(25,args,got)]);
            }
            one::<T>(25,&args)
        }
        "band_lu" | "lu_extras" | "lu_rcond" => linalg_rows::<T>(name,f),
        "solve_integral" => integral_rows::<T>(f,m,p,&y),
        _ => Err(format!("unknown fixture {name}")),
    }
}
#[rustfmt::skip]
fn extra_file<T: Float>(text: &str, name: &str, w: &mut impl Write, seen: &mut [bool], count: &mut usize) -> Result<(),String> {
    let ty = if T::MANTISSA_DIGITS == 53 {"f64"} else {"f32"};
    let mut emitted = std::collections::BTreeSet::new();
    for (line, row) in text.lines().enumerate().filter(|(_,l)| !l.starts_with('#')).skip(1) {
        let fields = row.split('\t').collect::<Vec<_>>();
        for (function,args,got) in extra::<T>(name,&fields).map_err(|e| format!("{name}:{}: {e}",line+1))? {
            if !got.native_only && !emitted.insert((function,hex(&args))) { continue; }
            let field = if got.field.is_empty() {"-"} else {&got.field};
            let tag = if got.native_only {"N"} else {"R"};
            let suffix = if ty == "f32" {"_f32"} else {""};
            writeln!(w,"{tag}\t{ty}\t{function}\t{name}{suffix}.tsv:{}\t{}\t{}\t{}\t{field}\t{}",line+1,hex(&args),hex(&got.out),got.code,got.detail).map_err(|e| e.to_string())?;
            if got.native_only { continue; }
            *count += 1; if let Some(s)=seen.get_mut(usize::try_from(function).unwrap_or(usize::MAX)) {*s=true;}
        }
    } Ok(())
}
#[rustfmt::skip]
fn run(w: &mut impl Write) -> Result<(), String> {
    let (mut seen, mut count) = (vec![false; FUNCTION_NAMES.len()], 0);
    file::<f64>(include_str!("../../tests/fixtures/cases.tsv"), "cases.tsv", w, &mut seen, &mut count)?;
    file::<f32>(include_str!("../../tests/fixtures/cases_f32.tsv"), "cases_f32.tsv", w, &mut seen, &mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/band_lu.tsv"),"band_lu",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/band_lu_f32.tsv"),"band_lu",w,&mut seen,&mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/event_dir.tsv"),"event_dir",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/event_dir_f32.tsv"),"event_dir",w,&mut seen,&mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/fd_jacobian.tsv"),"fd_jacobian",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/fd_jacobian_f32.tsv"),"fd_jacobian",w,&mut seen,&mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/fixed_richardson.tsv"),"fixed_richardson",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/fixed_richardson_f32.tsv"),"fixed_richardson",w,&mut seen,&mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/fixed_tableaus.tsv"),"fixed_tableaus",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/fixed_tableaus_f32.tsv"),"fixed_tableaus",w,&mut seen,&mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/lu_extras.tsv"),"lu_extras",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/lu_extras_f32.tsv"),"lu_extras",w,&mut seen,&mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/lu_rcond.tsv"),"lu_rcond",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/lu_rcond_f32.tsv"),"lu_rcond",w,&mut seen,&mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/rosenbrock23_fd.tsv"),"rosenbrock23_fd",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/rosenbrock23_fd_f32.tsv"),"rosenbrock23_fd",w,&mut seen,&mut count)?;
    extra_file::<f64>(include_str!("../../tests/data/solve_integral.tsv"),"solve_integral",w,&mut seen,&mut count)?;
    extra_file::<f32>(include_str!("../../tests/data/solve_integral_f32.tsv"),"solve_integral",w,&mut seen,&mut count)?;
    for (function,args) in [(4,vec![4.0,1.0]),(12,vec![4.0,1.0]),(16,vec![1.0,0.0,0.0]),(24,vec![1.0]),(28,vec![1.0])] {
        let got = via_call::<f64>(function,&args)?;
        writeln!(w,"R\tf64\t{function}\tlength\t{}\t{}\t0\t-",hex(&args),hex(&got.out)).map_err(|e| e.to_string())?;
        *seen.get_mut(usize::try_from(function).unwrap_or(0)).ok_or("function")? = true; count += 1;
    }
    TRIG.with(|table| {
        for (t,(sin,cos)) in table.borrow().iter() {
            writeln!(w,"T\t{t:016x}\t{:016x}\t{:016x}",sin.to_bits(),cos.to_bits()).map_err(|e|e.to_string())?;
        } Ok::<(),String>(())
    })?;
    // dop853 has no C binding; wasm/tests/dop853.mjs replays tests/data/dop853.tsv for those names.
    // wasm/tests/stiff.mjs replays the radau5 and bdf names from tests/data.
    let open = seen.iter().enumerate().filter(|(i, s)| !**s && !FUNCTION_NAMES.get(*i).is_some_and(|n| n.to_bytes().starts_with(b"dop853_") || n.to_bytes().starts_with(b"radau5") || n.to_bytes().starts_with(b"bdf") || n.to_bytes().starts_with(b"dae"))).map(|(i, _)| i.to_string()).collect::<Vec<_>>();
    writeln!(w, "UNCOVERED {}\nEND {count}", open.join(",")).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}
#[rustfmt::skip]
fn main() -> ExitCode {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    run(&mut out).map_or_else(|e| { drop(writeln!(std::io::stderr(), "fixture_results: {e}")); ExitCode::FAILURE }, |()| ExitCode::SUCCESS)
}
