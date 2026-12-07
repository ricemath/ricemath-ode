//! Replays every row of the fixtures through the exported C functions with C callbacks and compares
//! the codes, the details and the bits with the Rust core.
#![cfg(test)]
#[path = "../../tests/common/problems.rs"]
mod problems;
#[rustfmt::skip]
mod suite {
use core::ffi::{c_char, c_void};
use crate::problems::Problem;
use ricemath_ode::{BS23, CASH_KARP, DOPRI5, Error, Float, Options, RK4, RKF45, Accepted};
use ricemath_ode_capi::{RmOdeAccepted, RmOdeErrorDetail, RmOdeEvent, RmOdeStats, error_code, fault_of, method_stages, options_to, stats_to};
use std::collections::BTreeMap;
use core::{ptr, slice};
const COLUMNS: &str = "function\tmethod\tproblem\tvariant\tt0\tt1\trtol\tatol\textra\tindex\terror\to\to_dec\tunit\tscale\tk\tx\tsteps";
type Bits = Vec<u64>; type CRes = (i32, Bits, Bits, Bits);
const MARK: RmOdeStats = RmOdeStats { steps: 7_777, accepted: 7_777, rejected: 7_777, evaluations: 7_777, jacobians: 7_777 };
const MARK_T: f64 = 12_345.0;
struct Row { function: String, method: String, problem: String, variant: String, t0: f64, t1: f64, rtol: f64, atol: f64, extra: String, error: String, times: Vec<f64> }
fn num(s: &str) -> f64 { if s == "-" { f64::NAN } else { s.parse().unwrap() } }
fn rows(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head = lines.next().unwrap();
    assert_eq!(head, COLUMNS);
    let col = |n: &str| COLUMNS.split('\t').position(|c| c == n).unwrap();
    let mut all: Vec<Row> = lines.map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        let g = |n: &str| f[col(n)];
        Row { function: g("function").into(), method: g("method").into(), problem: g("problem").into(), variant: g("variant").into(), t0: num(g("t0")), t1: num(g("t1")),
            rtol: num(g("rtol")), atol: num(g("atol")), extra: g("extra").into(), error: g("error").into(), times: Vec::new() }
    }).collect();
    let key = |r: &Row| format!("{} {} {} {}", r.method, r.problem, r.rtol, r.atol);
    let mut groups: Vec<(String, Vec<f64>)> = Vec::new();
    for r in all.iter().filter(|r| r.function == "solve_dense" && r.error == "-") {
        let t = num(&r.extra);
        match groups.iter_mut().find(|(k, _)| *k == key(r)) {
            Some((_, v)) if v.last().is_some_and(|l| l.to_bits() == t.to_bits()) => {}
            Some((_, v)) => v.push(t),
            None => groups.push((key(r), vec![t])),
        }
    }
    for r in all.iter_mut().filter(|r| r.function == "solve_dense" && r.error == "-") {
        r.times = groups.iter().find(|(k, _)| *k == key(r)).map(|(_, v)| v.clone()).unwrap();
    }
    all
}
impl Row {
    fn t0<T: Float>(&self) -> T { T::from_f64(self.t0) }
    fn t1<T: Float>(&self) -> T { T::from_f64(self.t1) }
    fn options<T: Float>(&self) -> Options<T> {
        let mut o = Options::default();
        o.rtol = T::from_f64(self.rtol);
        o.atol = T::from_f64(self.atol);
        if self.function == "solve" { if let Ok(m) = self.extra.parse::<u32>() { o.max_steps = m; } }
        o
    }
    fn count(&self) -> u32 { self.extra.parse().unwrap_or(0) }
    fn list<T: Float>(&self) -> Vec<T> { self.extra.split(',').map(|v| v.parse::<f64>().map(T::from_f64)).collect::<Result<Vec<T>, _>>().unwrap_or_default() }
    fn lu<T: Float>(&self) -> (usize, Vec<T>, Vec<T>) {
        let parse = |s: &str| -> Vec<T> { s.split(',').filter_map(|v| v.parse::<f64>().ok().map(T::from_f64)).collect() };
        match self.extra.split(';').collect::<Vec<_>>().as_slice() { [n, a, b] => (n.parse().unwrap_or(0), parse(a), parse(b)), _ => (0, vec![], vec![]) }
    }
    fn t_out<T: Float>(&self) -> Vec<T> { if self.times.is_empty() { self.list() } else { self.times.iter().map(|v| T::from_f64(*v)).collect() } }
    fn problem(&self) -> Problem { Problem::parse(&self.problem).unwrap() }
    fn code(&self) -> i32 { ["bs23", "dopri5", "rkf45", "cash_karp", "rk4", "euler", "midpoint", "heun", "ralston", "ssprk3", "rk38"].iter().position(|m| *m == self.method).map_or(0, |k| i32::try_from(k).unwrap()) }
    fn short(&self, what: &str) -> usize { usize::from(self.variant == what) }
}
// The C callbacks: ctx points to the Problem of the row.
fn prob(ctx: *mut c_void) -> Problem {
    // SAFETY: ctx is the address of a live Problem of the calling test.
    unsafe { *ctx.cast::<Problem>() } }
fn ctx(p: &Problem) -> *mut c_void { ptr::from_ref(p).cast_mut().cast() }
fn view<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: the library passes n live values.
    unsafe { slice::from_raw_parts(p, n) } }
fn view_mut<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: the library passes n live writable values.
    unsafe { slice::from_raw_parts_mut(p, n) } }
unsafe extern "C" fn rhs<T: Float>(t: T, y: *const T, dy: *mut T, n: usize, c: *mut c_void) { prob(c).rhs(t, view(y, n), view_mut(dy, n)); }
unsafe extern "C" fn jac<T: Float>(t: T, y: *const T, jy: *mut T, jt: *mut T, n: usize, c: *mut c_void) { prob(c).jac(t, view(y, n), view_mut(jy, n * n), view_mut(jt, n)); }
unsafe extern "C" fn event<T: Float>(t: T, y: *const T, n: usize, c: *mut c_void) -> T { prob(c).event(t, view(y, n)) }
unsafe extern "C" fn observe<T>(_step: *const RmOdeAccepted<T>, _c: *mut c_void) -> i32 { 0 }
unsafe extern "C" fn cubic<T: Float>(t: T, _y: *const T, dy: *mut T, n: usize, _c: *mut c_void) { view_mut(dy, n)[0] = T::from_f64(3.0) * t * t; }
unsafe extern "C" fn directed_event<T: Float>(t: T, y: *const T, n: usize, c: *mut c_void) -> T {
    if prob(c) == Problem::Kepler { view(y, n)[1] } else { prob(c).event(t, view(y, n)) }
}
fn bits<T: Float>(v: &[T]) -> Bits { v.iter().map(|x| x.to_f64().to_bits()).collect() }
fn sb(s: &RmOdeStats) -> Bits { [s.steps, s.accepted, s.rejected, s.evaluations, s.jacobians].map(u64::from).to_vec() }
fn eb<T: Float>(t: T, found: i32, s: &RmOdeStats) -> Bits { [vec![t.to_f64().to_bits(), u64::from(found.unsigned_abs())], sb(s)].concat() }
fn pb(p: &[usize]) -> Bits { p.iter().map(|x| u64::try_from(*x).unwrap()).collect() }
fn detail_of(code: i32, set: u32, byte: c_char) -> RmOdeErrorDetail {
    RmOdeErrorDetail { code, set, expected: 9, found: 9, index: 9, expected_value: 9.0, found_value: 9.0, field: [byte; 32], reason: [byte; 128] }
}
fn zero_detail() -> RmOdeErrorDetail { RmOdeErrorDetail { expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, ..detail_of(0, 0, 0) } }
fn expected_code(want: &str, names: &[&str]) -> Option<i32> {
    match want.strip_prefix("InvalidInput:") {
        Some(n) => {
            let n = match n { "rtol" | "atol" | "first_step" | "max_step" | "max_steps" => "options", "tableau" => "method", o => o };
            names.iter().position(|x| *x == n).map(|k| 1 + 256 * (i32::try_from(k).unwrap() + 1))
        }
        None => match want { "StepSizeTooSmall" => Some(2), "TooManySteps" => Some(3), "NonFiniteValue" => Some(4), "SingularMatrix" => Some(5), _ => None },
    }
}
/// Runs the core and the C function (with a filled and with a null detail) and lists the differences.
fn check<T: Float>(r: &Row, names: &[&str], rust: impl Fn() -> (Result<Bits, Error<T>>, Bits), call: impl Fn(*mut RmOdeErrorDetail) -> CRes) -> Vec<String> {
    let (res, want) = rust();
    let mut d = detail_of(99, 31, 1);
    let (code, bufs, out, untouched) = call(&raw mut d);
    let mut bad = Vec::new();
    let mut note = |s: String| bad.push(format!("{} {} {} {} t1={}: {s}", r.function, r.method, r.problem, r.variant, r.t1));
    if bufs != want { note("buffer bits differ".into()); }
    match &res {
        Ok(o) => {
            if code != 0 || out != *o || d != zero_detail() { note(format!("success differs: code {code}")); }
            if r.error != "-" { note(format!("the core gave no {}", r.error)); }
        }
        Err(e) => {
            if code != error_code(e, names) || out != untouched || d != fault_of(e, names).detail() { note(format!("error differs: code {code}, {e:?}")); }
            let again = call(ptr::null_mut());
            if again.0 != code || again.1 != bufs { note(format!("null detail gives code {}", again.0)); }
            if expected_code(&r.error, names) != Some(code) { note(format!("column error {} but code {code}", r.error)); }
        }
    }
    bad
}
macro_rules! with_tab {
    ($m:expr, |$tb:ident| $body:expr) => {
        match $m { 0 => { let $tb = &BS23; $body } 1 => { let $tb = &DOPRI5; $body } 2 => { let $tb = &RKF45; $body } 3 => { let $tb = &CASH_KARP; $body } 4 => { let $tb = &RK4; $body } 5 => { let $tb = &ricemath_ode::fixed::EULER; $body } 6 => { let $tb = &ricemath_ode::fixed::MIDPOINT; $body } 7 => { let $tb = &ricemath_ode::fixed::HEUN; $body } 8 => { let $tb = &ricemath_ode::fixed::RALSTON; $body } 9 => { let $tb = &ricemath_ode::fixed::SSPRK3; $body } _ => { let $tb = &ricemath_ode::fixed::RK38; $body } }
    };
}
fn data_row(function: &str, error: &str) -> Row {
    Row { function: function.into(), method: "-".into(), problem: "-".into(), variant: "-".into(), t0: 0.0, t1: 1.0, rtol: 1e-3, atol: 1e-6, extra: String::new(), error: error.into(), times: vec![] }
}
fn records(text: &str) -> Vec<Vec<&str>> {
    text.lines().filter(|l| !l.starts_with('#')).skip(1).map(|l| l.split('\t').collect()).collect()
}
fn assert_replay(bad: &[String]) { assert!(bad.is_empty(), "{}", bad.join("\n")); }
macro_rules! body {
    ($t:ty) => {
        type T = $t;
        fn z(n: usize) -> Vec<T> { vec![T::ZERO; n] }         fn rb(r: Result<RmOdeStats, Error<T>>) -> Result<Bits, Error<T>> { r.map(|s| sb(&s)) }
        fn start(r: &Row) -> (Problem, Vec<T>, usize, usize) {
            let p = r.problem();
            let y = if r.variant == "empty_y" { vec![] } else { p.y0::<T>() };
            let n = y.len();
            (p, y, n, method_stages(r.code()).unwrap())
        }
        fn row_step(r: &Row) -> Vec<String> {
            let (p, y, n, s) = start(r);
            let (m, t, h) = (r.code(), r.t0::<T>(), r.t1::<T>() - r.t0::<T>());
            let init = || { let mut k = z(s * n); p.rhs(t, &y, &mut k[..n]); (k, z(n), z(n)) };
            let core = || { let (mut k, mut yn, mut e) = init(); let res = with_tab!(m, |tb| ricemath_ode::step(tb, &mut |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy), t, h, &y, &mut k, &mut yn, &mut e)); (res.map(|()| vec![]), bits(&[k, yn, e].concat())) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut k, mut yn, mut e) = init(); let code = unsafe { c_step(m, Some(rhs::<T>), ctx(&p), t, h, y.as_ptr(), n, k.as_mut_ptr(), k.len(), yn.as_mut_ptr(), e.as_mut_ptr(), d) }; (code, bits(&[k, yn, e].concat()), vec![], vec![]) };
            check(r, &["method", "f", "ctx", "t", "h", "y", "n", "k", "k_len", "y_new", "err"], core, call)
        }
        fn row_solve(r: &Row) -> Vec<String> {
            let (p, y0, n, s) = start(r);
            let (m, t0, t1, o, with) = (r.code(), r.t0::<T>(), r.t1::<T>(), r.options::<T>(), r.function == "solve_with");
            let (co, wl) = (options_to(&o), ricemath_ode::work_len(s, n) - r.short("short_work"));
            let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
            let core = || { let (mut y, mut w) = (y0.clone(), z(wl)); let res = with_tab!(m, |tb| if with { ricemath_ode::solve_with(tb, f, t0, t1, &mut y, &o, &mut w, |_: &Accepted<'_, T>| false) } else { ricemath_ode::solve(tb, f, t0, t1, &mut y, &o, &mut w) }); (rb(res.map(|s| stats_to(&s))), bits(&y)) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut y, mut w, mut out) = (y0.clone(), z(wl), MARK); let code = unsafe { if with { c_with(m, Some(rhs::<T>), Some(observe::<T>), ctx(&p), t0, t1, y.as_mut_ptr(), n, &raw const co, w.as_mut_ptr(), wl, &raw mut out, d) } else { c_solve(m, Some(rhs::<T>), ctx(&p), t0, t1, y.as_mut_ptr(), n, &raw const co, w.as_mut_ptr(), wl, &raw mut out, d) } }; (code, bits(&y), sb(&out), sb(&MARK)) };
            let names: &[&str] = if with { &["method", "f", "observe", "ctx", "t0", "t1", "y", "n", "options", "work", "work_len", "out"] } else { &["method", "f", "ctx", "t0", "t1", "y", "n", "options", "work", "work_len", "out"] };
            check(r, names, core, call)
        }
        fn row_fixed(r: &Row) -> Vec<String> {
            let (p, y0, n, s) = start(r);
            let (m, t0, t1, steps) = (r.code(), r.t0::<T>(), r.t1::<T>(), r.count());
            let wl = ricemath_ode::work_len(s, n) - r.short("short_work");
            let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
            let core = || { let (mut y, mut w) = (y0.clone(), z(wl)); let res = with_tab!(m, |tb| ricemath_ode::solve_fixed(tb, f, t0, t1, steps, &mut y, &mut w)); (rb(res.map(|s| stats_to(&s))), bits(&y)) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut y, mut w, mut out) = (y0.clone(), z(wl), MARK); let code = unsafe { c_fixed(m, Some(rhs::<T>), ctx(&p), t0, t1, steps, y.as_mut_ptr(), n, w.as_mut_ptr(), wl, &raw mut out, d) }; (code, bits(&y), sb(&out), sb(&MARK)) };
            check(r, &["method", "f", "ctx", "t0", "t1", "steps", "y", "n", "work", "work_len", "out"], core, call)
        }
        fn row_dense(r: &Row) -> Vec<String> {
            let (p, y0, n, s) = start(r);
            let (m, t0, o, times) = (r.code(), r.t0::<T>(), r.options::<T>(), r.t_out::<T>());
            let (co, wl, yl) = (options_to(&o), ricemath_ode::work_len(s, n), (n * times.len()).saturating_sub(r.short("short_y_out")));
            let f = |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy);
            let core = || { let (mut y, mut yo, mut w) = (y0.clone(), z(yl), z(wl)); let res = with_tab!(m, |tb| ricemath_ode::solve_dense(tb, f, t0, &mut y, &times, &mut yo, &o, &mut w)); (rb(res.map(|s| stats_to(&s))), bits(&[y, yo].concat())) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut y, mut yo, mut w, mut out) = (y0.clone(), z(yl), z(wl), MARK); let code = unsafe { c_dense(m, Some(rhs::<T>), ctx(&p), t0, y.as_mut_ptr(), n, times.as_ptr(), times.len(), yo.as_mut_ptr(), yl, &raw const co, w.as_mut_ptr(), wl, &raw mut out, d) }; (code, bits(&[y, yo].concat()), sb(&out), sb(&MARK)) };
            check(r, &["method", "f", "ctx", "t0", "y", "n", "t_out", "t_out_len", "y_out", "y_out_len", "options", "work", "work_len", "out"], core, call)
        }
        fn row_event(r: &Row) -> Vec<String> {
            let (p, y0, n, s) = start(r);
            let (m, t0, t1, o) = (r.code(), r.t0::<T>(), r.t1::<T>(), r.options::<T>());
            let (co, wl) = (options_to(&o), ricemath_ode::work_len(s, n) + n);
            let (f, g) = (|t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy), |t: T, y: &[T]| p.event(t, y));
            let core = || { let (mut y, mut w) = (y0.clone(), z(wl)); let res = with_tab!(m, |tb| ricemath_ode::solve_event(tb, f, g, t0, t1, &mut y, &o, &mut w)); (res.map(|e| eb(e.t, i32::from(e.found), &stats_to(&e.stats))), bits(&y)) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut y, mut w) = (y0.clone(), z(wl)); let mut out = RmOdeEvent { t: T::from_f64(MARK_T), found: 7, stats: MARK }; let code = unsafe { c_event(m, Some(rhs::<T>), Some(event::<T>), ctx(&p), t0, t1, y.as_mut_ptr(), n, &raw const co, w.as_mut_ptr(), wl, &raw mut out, d) }; (code, bits(&y), eb(out.t, out.found, &out.stats), eb(T::from_f64(MARK_T), 7, &MARK)) };
            check(r, &["method", "f", "g", "ctx", "t0", "t1", "y", "n", "options", "work", "work_len", "out"], core, call)
        }
        fn row_ros_step(r: &Row) -> Vec<String> {
            let (p, y, n, _) = start(r);
            let (t, h, wl) = (r.t0::<T>(), r.t1::<T>() - r.t0::<T>(), ricemath_ode::rosenbrock23_work_len(n));
            let core = || { let (mut out, mut w, mut pv) = (z(2 * n), z(wl), vec![0; n]); let res = ricemath_ode::rosenbrock23_step(&mut |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy), &mut |t: T, y: &[T], a: &mut [T], b: &mut [T]| p.jac(t, y, a, b), t, h, &y, &mut out, &mut w, &mut pv); (res.map(|()| vec![]), bits(&out)) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut out, mut w, mut pv) = (z(2 * n), z(wl), vec![0; n]); let code = unsafe { c_rstep(Some(rhs::<T>), Some(jac::<T>), ctx(&p), t, h, y.as_ptr(), n, out.as_mut_ptr(), 2 * n, w.as_mut_ptr(), wl, pv.as_mut_ptr(), n, d) }; (code, bits(&out), vec![], vec![]) };
            check(r, &["f", "jac", "ctx", "t", "h", "y", "n", "out", "out_len", "work", "work_len", "pivots", "pivots_len"], core, call)
        }
        fn row_ros(r: &Row) -> Vec<String> {
            let (p, y0, n, _) = start(r);
            let (t0, t1, o) = (r.t0::<T>(), r.t1::<T>(), r.options::<T>());
            let (co, wl, np) = (options_to(&o), ricemath_ode::rosenbrock23_work_len(n) - r.short("short_work"), n - r.short("short_pivots"));
            let core = || { let (mut y, mut w, mut pv) = (y0.clone(), z(wl), vec![0; np]); let res = ricemath_ode::rosenbrock23(|t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy), |t: T, y: &[T], a: &mut [T], b: &mut [T]| p.jac(t, y, a, b), t0, t1, &mut y, &o, &mut w, &mut pv); (rb(res.map(|s| stats_to(&s))), [bits(&y), pb(&pv)].concat()) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut y, mut w, mut pv, mut out) = (y0.clone(), z(wl), vec![0; np], MARK); let code = unsafe { c_ros(Some(rhs::<T>), Some(jac::<T>), ctx(&p), t0, t1, y.as_mut_ptr(), n, &raw const co, w.as_mut_ptr(), wl, pv.as_mut_ptr(), np, &raw mut out, d) }; (code, [bits(&y), pb(&pv)].concat(), sb(&out), sb(&MARK)) };
            check(r, &["f", "jac", "ctx", "t0", "t1", "y", "n", "options", "work", "work_len", "pivots", "pivots_len", "out"], core, call)
        }
        fn row_initial(r: &Row) -> Vec<String> {
            let (p, y, n, _) = start(r);
            let (t0, t1, o) = (r.t0::<T>(), r.t1::<T>(), r.options::<T>());
            let (co, short) = (options_to(&o), r.variant == "short_work");
            let q: u32 = if short { 2 } else { r.variant.parse().unwrap() };
            let wl = 2 * n - usize::from(short);
            let mut f0 = z(n);
            p.rhs(t0, &y, &mut f0);
            let core = || (ricemath_ode::initial_step(&mut |t: T, y: &[T], dy: &mut [T]| p.rhs(t, y, dy), t0, t1, &y, &f0, q, &o, &mut z(wl)).map(|h| bits(&[h])), vec![]);
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut w, mut out) = (z(wl), T::from_f64(MARK_T)); let code = unsafe { c_init(Some(rhs::<T>), ctx(&p), t0, t1, y.as_ptr(), f0.as_ptr(), n, q, &raw const co, w.as_mut_ptr(), wl, &raw mut out, d) }; (code, vec![], bits(&[out]), bits(&[T::from_f64(MARK_T)])) };
            check(r, &["f", "ctx", "t0", "t1", "y", "f0", "n", "q", "options", "work", "work_len", "out"], core, call)
        }
        fn row_norm(r: &Row) -> Vec<String> {
            let (v, o) = (r.list::<T>(), r.options::<T>());
            let core = || (Ok(bits(&[ricemath_ode::error_norm(&v[0..2], &v[2..4], &v[4..6], o.atol, o.rtol)])), vec![]);
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let mut out = T::from_f64(MARK_T); let code = unsafe { c_norm(v[0..2].as_ptr(), v[2..4].as_ptr(), v[4..6].as_ptr(), 2, o.atol, o.rtol, &raw mut out, d) }; (code, vec![], bits(&[out]), vec![]) };
            check::<T>(r, &[], core, call)
        }
        fn row_hermite(r: &Row) -> Vec<String> {
            let (v, t0, t1) = (r.list::<T>(), r.t0::<T>(), r.t1::<T>());
            let core = || { let mut out = z(1); ricemath_ode::hermite(&Accepted { t0, t1, y0: &v[0..1], y1: &v[1..2], f0: &v[2..3], f1: &v[3..4] }, v[4], &mut out); (Ok(vec![]), bits(&out)) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut out, one) = (z(1), |i: usize| v[i..=i].as_ptr()); let step = RmOdeAccepted { t0, t1, y0: one(0), y1: one(1), f0: one(2), f1: one(3), n: 1 }; let code = unsafe { c_hermite(&raw const step, v[4], out.as_mut_ptr(), 1, d) }; (code, bits(&out), vec![], vec![]) };
            check::<T>(r, &[], core, call)
        }
        fn row_lu(r: &Row) -> Vec<String> {
            let (n, a0, b0) = r.lu::<T>();
            let core = || { let (mut a, mut b, mut pv) = (a0.clone(), b0.clone(), vec![0; n]); let res = ricemath_ode::lu_factor(&mut a, n, &mut pv).and_then(|()| ricemath_ode::lu_solve(&a, n, &pv, &mut b)); (res.map(|()| vec![]), [bits(&a), pb(&pv), bits(&b)].concat()) };
            // SAFETY: live disjoint buffers of the stated lengths.
            let call = |d| { let (mut a, mut b, mut pv) = (a0.clone(), b0.clone(), vec![0; n]); let mut code = unsafe { c_factor(a.as_mut_ptr(), a.len(), n, pv.as_mut_ptr(), n, d) }; if code == 0 { code = unsafe { c_lu(a.as_ptr(), a.len(), n, pv.as_ptr(), n, b.as_mut_ptr(), b.len(), d) }; } (code, [bits(&a), pb(&pv), bits(&b)].concat(), vec![], vec![]) };
            check(r, &["a", "a_len", "n", "pivots", "pivots_len", "b", "b_len"], core, call)
        }
        fn list(s: &str, separator: char) -> Vec<T> { s.split(separator).map(|v| T::from_f64(num(v))).collect() }
        pub(crate) fn matrices(text: &str) {
            for c in records(text) {
                let [n, kl, ku] = [3, 4, 5].map(|i| c[i].parse::<usize>().unwrap());
                let (original, b0) = (list(c[6], ','), list(c[7], ','));
                let band = c[0].starts_with("band_");
                let mut a0 = original.clone();
                if band {
                    a0 = vec![T::from_f64(f64::NAN); ricemath_ode::band_len(n, kl, ku)];
                    for i in 0..n { for j in i.saturating_sub(kl)..n.min(i + ku + 1) {
                        a0[j * (2 * kl + ku + 1) + kl + ku + i - j] = original[i * n + j];
                    } }
                    let mut len = 0;
                    // SAFETY: len is a live writable output.
                    assert_eq!(unsafe { c_band_len(n, kl, ku, &raw mut len, ptr::null_mut()) }, 0);
                    assert_eq!(len, a0.len());
                }
                let r = data_row(c[0], if c[9] == "SingularMatrix" { "SingularMatrix" } else { "-" });
                let init = || (a0.clone(), b0.clone(), vec![0; n]);
                let core = || {
                    let (mut a, mut b, mut pv) = init();
                    let res = if band { ricemath_ode::band_lu_factor(&mut a, n, kl, ku, &mut pv) }
                        else if r.error == "-" { ricemath_ode::lu_factor(&mut a, n, &mut pv) } else { Ok(()) };
                    let res = res.and_then(|()| match c[0] {
                        "band_lu_solve" => ricemath_ode::band_lu_solve(&a, n, kl, ku, &pv, &mut b).map(|()| vec![]),
                        "band_lu_det" => ricemath_ode::band_lu_det(&a, n, kl, ku, &pv).map(|v| bits(&[v])),
                        "lu_det" => ricemath_ode::lu_det(&a, n, &pv).map(|v| bits(&[v])),
                        _ => ricemath_ode::lu_solve_transpose(&a, n, &pv, &mut b).map(|()| vec![]),
                    });
                    (res, [bits(&a), bits(&b), pb(&pv)].concat())
                };
                // SAFETY: all pointers refer to live disjoint buffers with the stated lengths.
                let call = |d| {
                    let (mut a, mut b, mut pv) = init(); let mut out = T::from_f64(MARK_T);
                    // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                    let mut code = if band { unsafe { c_bfactor(a.as_mut_ptr(), a.len(), n, kl, ku, pv.as_mut_ptr(), n, d) } }
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        else if r.error == "-" { unsafe { c_factor(a.as_mut_ptr(), a.len(), n, pv.as_mut_ptr(), n, d) } } else { 0 };
                    if code == 0 { code = match c[0] {
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        "band_lu_solve" => unsafe { c_bsolve(a.as_ptr(), a.len(), n, kl, ku, pv.as_ptr(), n, b.as_mut_ptr(), b.len(), d) },
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        "band_lu_det" => unsafe { c_bdet(a.as_ptr(), a.len(), n, kl, ku, pv.as_ptr(), n, &raw mut out, d) },
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        "lu_det" => unsafe { c_det(a.as_ptr(), a.len(), n, pv.as_ptr(), n, &raw mut out, d) },
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        _ => unsafe { c_transpose(a.as_ptr(), a.len(), n, pv.as_ptr(), n, b.as_mut_ptr(), b.len(), d) },
                    }; }
                    let scalar = c[0].ends_with("det");
                    (code, [bits(&a), bits(&b), pb(&pv)].concat(), if scalar { bits(&[out]) } else { vec![] }, if scalar { bits(&[T::from_f64(MARK_T)]) } else { vec![] })
                };
                let names: &[&str] = if band { &["ab", "ab_len", "n", "kl", "ku", "pivots", "pivots_len", "b", "b_len"] }
                    else { &["a", "a_len", "n", "pivots", "pivots_len", "b", "b_len"] };
                assert_replay(&check(&r, names, core, call));
            }
        }
        pub(crate) fn condition(text: &str) {
            for c in records(text) {
                let n = c[3].parse::<usize>().unwrap(); let mut a = list(c[4], ',');
                let anorm = T::from_f64(num(c[5])); let mut pv = vec![0; n];
                let error = if c[7] == "-" { format!("InvalidInput:{}", c[6]) } else { "-".into() };
                let r = data_row(c[0], &error);
                if error == "-" {
                    let norm = ricemath_ode::matrix_norm1(&a, n).unwrap(); let mut out = T::ZERO;
                    // SAFETY: a and out are live buffers of the stated lengths.
                    assert_eq!(unsafe { c_matrix_norm(a.as_ptr(), a.len(), n, &raw mut out, ptr::null_mut()) }, 0);
                    assert_eq!(bits(&[out]), bits(&[norm]));
                    ricemath_ode::lu_factor(&mut a, n, &mut pv).unwrap();
                }
                if c[2] == "pivots" { pv.fill(n); }
                let wl = if c[2] == "work" { 0 } else { 2 * n };
                let core = || (ricemath_ode::lu_rcond1(&a, n, &pv, anorm, &mut z(wl)).map(|v| bits(&[v])), vec![]);
                // SAFETY: all pointers refer to live buffers of the stated lengths.
                let call = |d| { let mut out = T::from_f64(MARK_T); let mut w = z(wl);
                    // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                    let code = unsafe { c_rcond(a.as_ptr(), a.len(), n, pv.as_ptr(), pv.len(), anorm, w.as_mut_ptr(), wl, &raw mut out, d) };
                    (code, vec![], bits(&[out]), bits(&[T::from_f64(MARK_T)])) };
                assert_replay(&check(&r, &["a", "a_len", "n", "pivots", "pivots_len", "anorm", "work", "work_len", "out"], core, call));
            }
        }
        pub(crate) fn extensions(text: &str) {
            for c in records(text) {
                let integral = c[0] == "solve_integral"; let directed = c[0] == "solve_event_dir";
                let runs = if integral { c[3].split(';').count() } else { 1 };
                for run in 0..runs {
                    let field = |i: usize| if integral && i >= 3 { c[i].split(';').nth(run).unwrap() } else { c[i] };
                    let mut r = data_row(c[0], "-"); r.method = c[1].into();
                    r.problem = if c[2] == "cubic" { "decay" } else { c[2] }.into();
                    if integral {
                        r.variant = field(3).into(); r.t1 = num(field(4)); r.rtol = num(field(5)); r.atol = num(field(6));
                        if r.variant != "-" { r.error = match r.variant.as_str() { "empty" | "nonfinite" => "InvalidInput:y".into(), "steps" => "TooManySteps".into(), name => format!("InvalidInput:{name}") }; }
                    } else if directed {
                        r.t0 = num(c[6]); r.t1 = num(c[7]); r.rtol = num(c[8]); r.atol = num(c[9]); r.error = if c[4] == "error" { "InvalidInput:direction" } else { c[5] }.into();
                    } else {
                        r.extra = c[3].into();
                        if c[9] == "error" { r.error = format!("InvalidInput:{}", c[5]); r.variant = c[5].into(); }
                    }
                    let (p, mut y0, _, stages) = start(&r);
                    if c[2] == "cubic" { y0.fill(T::ZERO); }
                    if !integral && !directed && c[2] == "logistic" { y0.fill(T::from_f64(0.25)); }
                    let n = y0.len(); let mut o = r.options::<T>(); let mut t0 = r.t0::<T>(); let mut t1 = r.t1::<T>();
                    let mut wl = if !integral && !directed { ricemath_ode::richardson_work_len(stages, n) } else { ricemath_ode::work_len(stages, n) };
                    if directed { wl += n; }
                    let mut output_len = n;
                    match r.variant.as_str() {
                        "t0" => t0 = T::from_f64(f64::NAN), "t1" => t1 = T::from_f64(f64::INFINITY),
                        "empty" => y0.clear(), "nonfinite" => y0[0] = T::from_f64(f64::NAN),
                        "integral" | "err" => output_len = 0, "rtol" => o.rtol = -T::ONE,
                        "work" => wl = wl.saturating_sub(1), "steps" if integral => o.max_steps = 1, _ => (),
                    }
                    let n = y0.len(); let co = options_to(&o);
                    let steps = if r.variant == "steps" { u32::MAX } else { r.count() };
                    let direction: i32 = if directed { c[3].parse().unwrap() } else { 0 };
                    let f = |t: T, y: &[T], dy: &mut [T]| if c[2] == "cubic" { dy[0] = T::from_f64(3.0) * t * t; } else { p.rhs(t, y, dy); };
                    let g = |t: T, y: &[T]| if p == Problem::Kepler { y[1] } else { p.event(t, y) };
                    let init = || (y0.clone(), z(output_len), z(wl));
                    let core = || {
                        let (mut y, mut output, mut w) = init();
                        let res = with_tab!(r.code(), |tb| if integral {
                            ricemath_ode::solve_integral(tb, f, t0, t1, &mut y, &mut output, &o, &mut w).map(|st| sb(&stats_to(&st)))
                        } else if directed {
                            ricemath_ode::solve_event_dir(tb, f, g, t0, t1, &mut y, &ricemath_ode::EventOptions::new(&o).with_direction(i8::try_from(direction).unwrap()), &mut w).map(|ev| eb(ev.t, i32::from(ev.found), &stats_to(&ev.stats)))
                        } else if r.variant == "tableau" {
                            let bad = ricemath_ode::Tableau::new("bad", [[0.0]], [1.0], [0.0], [0.0], 0, 0, false);
                            ricemath_ode::solve_fixed_richardson(&bad, f, t0, t1, steps, &mut y, &mut output, &mut w).map(|st| sb(&stats_to(&st)))
                        } else { ricemath_ode::solve_fixed_richardson(tb, f, t0, t1, steps, &mut y, &mut output, &mut w).map(|st| sb(&stats_to(&st))) });
                        (res, [bits(&y), bits(&output)].concat())
                    };
                    // SAFETY: callbacks and all buffers remain live for the entire call.
                    let call = |d| {
                        let (mut y, mut output, mut w) = init(); let mut st = MARK;
                        let mut ev = RmOdeEvent { t: T::from_f64(MARK_T), found: 7, stats: MARK };
                        let cb = if c[2] == "cubic" { cubic::<T> } else { rhs::<T> };
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        let code = if integral { unsafe { c_integral(r.code(), Some(cb), ctx(&p), t0, t1, y.as_mut_ptr(), n, output.as_mut_ptr(), output.len(), &raw const co, w.as_mut_ptr(), wl, &raw mut st, d) } }
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        else if directed { unsafe { c_dir(r.code(), Some(cb), Some(directed_event::<T>), ctx(&p), t0, t1, y.as_mut_ptr(), n, &raw const co, direction, w.as_mut_ptr(), wl, &raw mut ev, d) } }
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        else { unsafe { c_rich(if r.variant == "tableau" { -1 } else { r.code() }, Some(cb), ctx(&p), t0, t1, steps, y.as_mut_ptr(), n, output.as_mut_ptr(), output.len(), w.as_mut_ptr(), wl, &raw mut st, d) } };
                        (code, [bits(&y), bits(&output)].concat(), if directed { eb(ev.t, ev.found, &ev.stats) } else { sb(&st) }, if directed { eb(T::from_f64(MARK_T), 7, &MARK) } else { sb(&MARK) })
                    };
                    let names: &[&str] = if integral { &["method", "f", "ctx", "t0", "t1", "y", "n", "integral", "integral_len", "options", "work", "work_len", "out"] }
                        else if directed { &["method", "f", "g", "ctx", "t0", "t1", "y", "n", "options", "direction", "work", "work_len", "out"] }
                        else { &["method", "f", "ctx", "t0", "t1", "steps", "y", "n", "err", "err_len", "work", "work_len", "out"] };
                    if r.variant == "tableau" {
                        // The C equivalent of a custom invalid tableau is an invalid method code.
                        let mut d = zero_detail(); let got = call(&raw mut d);
                        assert_eq!(got.0, 257); assert_eq!(got.2, got.3);
                        assert_eq!(d.code, 257);
                        assert_eq!(d.field.iter().take(6).copied().collect::<Vec<_>>(), b"method".iter().map(|b| c_char::try_from(*b).unwrap()).collect::<Vec<_>>());
                    } else { assert_replay(&check(&r, names, core, call)); }
                }
            }
        }
        pub(crate) fn differences(text: &str) {
            for c in records(text) {
                let driver = c[0] == "rosenbrock23_fd";
                let p = Problem::parse(c[2]).unwrap_or(Problem::Decay);
                let y0 = if driver { p.y0::<T>() } else { list(c[4], ';') }; let n = y0.len();
                let t = T::from_f64(num(c[3])); let mut o = Options::default();
                if driver { o.rtol = T::from_f64(num(c[4])); o.atol = T::from_f64(num(c[5])); }
                let co = options_to(&o);
                let error = if c[1] == "E" { if driver { c[7] } else { "InvalidInput:f0" } } else { "-" };
                let r = data_row(c[0], error);
                let mut wl = if driver { ricemath_ode::rosenbrock23_fd_work_len(n) } else { 2 * n };
                let np = n - usize::from(error == "InvalidInput:pivots");
                wl -= usize::from(error == "InvalidInput:work");
                let mut f0 = z(n); p.rhs(t, &y0, &mut f0);
                if error == "InvalidInput:f0" { f0.clear(); }
                let init = || (y0.clone(), z(n * n), z(n), z(wl), vec![0; np]);
                let core = || {
                    let (mut y, mut jy, mut jt, mut w, mut pv) = init();
                    let f = |tt: T, yy: &[T], dy: &mut [T]| p.rhs(tt, yy, dy);
                    let res = if driver { ricemath_ode::rosenbrock23_fd(f, T::ZERO, t, &mut y, &o, &mut w, &mut pv).map(|s| sb(&stats_to(&s))) }
                        else { ricemath_ode::fd_jacobian(&mut {f}, t, &y, &f0, &mut jy, &mut jt, &mut w).map(|()| vec![]) };
                    (res, [bits(&y), bits(&jy), bits(&jt), bits(&w), pb(&pv)].concat())
                };
                // SAFETY: all callbacks and buffers remain live and disjoint during the call.
                let call = |d| {
                    let (mut y, mut jy, mut jt, mut w, mut pv) = init(); let mut st = MARK;
                    // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                    let code = if driver { unsafe { c_ros_fd(Some(rhs::<T>), ctx(&p), T::ZERO, t, y.as_mut_ptr(), n, &raw const co, w.as_mut_ptr(), wl, pv.as_mut_ptr(), np, &raw mut st, d) } }
                        // SAFETY: caller-owned buffers and outputs are live, disjoint and have the lengths passed here.
                        else { unsafe { c_fd(Some(rhs::<T>), ctx(&p), t, y.as_ptr(), n, f0.as_ptr(), f0.len(), jy.as_mut_ptr(), jy.len(), jt.as_mut_ptr(), jt.len(), w.as_mut_ptr(), wl, d) } };
                    (code, [bits(&y), bits(&jy), bits(&jt), bits(&w), pb(&pv)].concat(), if driver { sb(&st) } else { vec![] }, if driver { sb(&MARK) } else { vec![] })
                };
                let names: &[&str] = if driver { &["f", "ctx", "t0", "t1", "y", "n", "options", "work", "work_len", "pivots", "pivots_len", "out"] }
                    else { &["f", "ctx", "t", "y", "n", "f0", "f0_len", "jy", "jy_len", "jt", "jt_len", "work", "work_len"] };
                assert_replay(&check(&r, names, core, call));
            }
        }
        pub(crate) fn helpers(text: &str) {
            for r in rows(text) {
                let n = Problem::parse(&r.problem).map_or_else(|| r.lu::<T>().0.max(1), |p| p.y0::<T>().len()); let stages = method_stages(r.code()).unwrap();
                let mut len = 0; let mut d = detail_of(99, 31, 1);
                // SAFETY: len and detail are live outputs.
                assert_eq!(unsafe { ricemath_ode_capi::rm_ode_method_stages(r.code(), &raw mut len, &raw mut d) }, 0);
                assert_eq!((len, d), (stages, zero_detail()));
                // SAFETY: len is a live output; null detail is supported.
                assert_eq!(unsafe { ricemath_ode_capi::rm_ode_work_len(stages, n, &raw mut len, ptr::null_mut()) }, 0);
                assert_eq!(len, ricemath_ode::work_len(stages, n));
                // SAFETY: len is a live output; null detail is supported.
                assert_eq!(unsafe { ricemath_ode_capi::rm_ode_richardson_work_len(stages, n, &raw mut len, ptr::null_mut()) }, 0);
                assert_eq!(len, ricemath_ode::richardson_work_len(stages, n));
                // SAFETY: len is a live output; null detail is supported.
                assert_eq!(unsafe { c_ros_len(n, &raw mut len, ptr::null_mut()) }, 0);
                assert_eq!(len, ricemath_ode::rosenbrock23_work_len(n));
                // SAFETY: len is a live output; null detail is supported.
                assert_eq!(unsafe { c_fd_len(n, &raw mut len, ptr::null_mut()) }, 0);
                assert_eq!(len, ricemath_ode::rosenbrock23_fd_work_len(n));
                let mut co = options_to(&Options::<T>::default());
                // SAFETY: options and detail are live outputs.
                assert_eq!(unsafe { c_default(&raw mut co, &raw mut d) }, 0);
                assert_eq!(co, options_to(&Options::<T>::default())); assert_eq!(d, zero_detail());
                co = options_to(&r.options::<T>());
                let want = r.options::<T>().validate();
                // SAFETY: options and detail remain live during validation.
                let code = unsafe { c_validate(&raw const co, &raw mut d) };
                match want { Ok(()) => assert_eq!((code, d), (0, zero_detail())), Err(e) => assert_eq!((code, d), (error_code(&e, &["options"]), fault_of(&e, &["options"]).detail())) }
                assert_eq!(ricemath_ode_capi::rm_ode_error_kind(code), code % 256);
                // SAFETY: both metadata functions return static NUL-terminated strings.
                assert!(!unsafe { core::ffi::CStr::from_ptr(ricemath_ode_capi::rm_ode_error_kind_name(code)) }.to_bytes().is_empty());
                // SAFETY: version returns a static NUL-terminated string.
                assert_eq!(unsafe { core::ffi::CStr::from_ptr(ricemath_ode_capi::rm_ode_version()) }.to_str().unwrap(), ricemath_ode::VERSION);
            }
        }
        pub(crate) fn run(r: &Row) -> Vec<String> {
            match r.function.as_str() {
                "step" => row_step(r), "solve" | "solve_with" => row_solve(r), "solve_fixed" => row_fixed(r), "solve_dense" => row_dense(r), "solve_event" => row_event(r),
                "rosenbrock23_step" => row_ros_step(r), "rosenbrock23" => row_ros(r), "initial_step" => row_initial(r), "error_norm" => row_norm(r),
                "hermite" => row_hermite(r), "lu_solve" => row_lu(r), other => vec![format!("unknown function {other}")],
            }
        }
    };
}
mod double {
    use super::*;
    use ricemath_ode_capi::{rm_ode_error_norm as c_norm, rm_ode_hermite as c_hermite, rm_ode_initial_step as c_init, rm_ode_lu_factor as c_factor, rm_ode_lu_solve as c_lu}; use ricemath_ode_capi::{rm_ode_rosenbrock23 as c_ros, rm_ode_rosenbrock23_step as c_rstep, rm_ode_solve as c_solve, rm_ode_solve_dense as c_dense, rm_ode_solve_event as c_event}; use ricemath_ode_capi::{rm_ode_solve_fixed as c_fixed, rm_ode_solve_with as c_with, rm_ode_step as c_step};
    use ricemath_ode_capi::{rm_ode_solve_integral as c_integral, rm_ode_solve_event_dir as c_dir, rm_ode_solve_fixed_richardson as c_rich, rm_ode_band_len as c_band_len, rm_ode_band_lu_factor as c_bfactor, rm_ode_band_lu_solve as c_bsolve, rm_ode_band_lu_det as c_bdet, rm_ode_lu_det as c_det, rm_ode_lu_solve_transpose as c_transpose, rm_ode_matrix_norm1 as c_matrix_norm, rm_ode_lu_rcond1 as c_rcond, rm_ode_fd_jacobian as c_fd, rm_ode_rosenbrock23_fd as c_ros_fd, rm_ode_rosenbrock23_fd_work_len as c_fd_len, rm_ode_rosenbrock23_work_len as c_ros_len, rm_ode_default_options as c_default, rm_ode_validate_options as c_validate};
    body!(f64);
}
mod single {
    use super::*;
    use ricemath_ode_capi::{rm_ode_error_norm_f32 as c_norm, rm_ode_hermite_f32 as c_hermite, rm_ode_initial_step_f32 as c_init, rm_ode_lu_factor_f32 as c_factor, rm_ode_lu_solve_f32 as c_lu}; use ricemath_ode_capi::{rm_ode_rosenbrock23_f32 as c_ros, rm_ode_rosenbrock23_step_f32 as c_rstep, rm_ode_solve_dense_f32 as c_dense, rm_ode_solve_event_f32 as c_event, rm_ode_solve_f32 as c_solve}; use ricemath_ode_capi::{rm_ode_solve_fixed_f32 as c_fixed, rm_ode_solve_with_f32 as c_with, rm_ode_step_f32 as c_step};
    use ricemath_ode_capi::{rm_ode_solve_integral_f32 as c_integral, rm_ode_solve_event_dir_f32 as c_dir, rm_ode_solve_fixed_richardson_f32 as c_rich, rm_ode_band_len_f32 as c_band_len, rm_ode_band_lu_factor_f32 as c_bfactor, rm_ode_band_lu_solve_f32 as c_bsolve, rm_ode_band_lu_det_f32 as c_bdet, rm_ode_lu_det_f32 as c_det, rm_ode_lu_solve_transpose_f32 as c_transpose, rm_ode_matrix_norm1_f32 as c_matrix_norm, rm_ode_lu_rcond1_f32 as c_rcond, rm_ode_fd_jacobian_f32 as c_fd, rm_ode_rosenbrock23_fd_f32 as c_ros_fd, rm_ode_rosenbrock23_fd_work_len_f32 as c_fd_len, rm_ode_rosenbrock23_work_len_f32 as c_ros_len, rm_ode_default_options_f32 as c_default, rm_ode_validate_options_f32 as c_validate};
    body!(f32);
}
const NAMES: [&str; 12] = ["step", "solve", "solve_with", "solve_dense", "solve_event", "solve_fixed", "rosenbrock23", "rosenbrock23_step", "initial_step", "error_norm", "hermite", "lu_solve"];
fn replay(file: &str, text: &str, run: fn(&Row) -> Vec<String>, total: usize, want: [usize; 12]) {
    let all = rows(text);
    let (mut count, mut kinds, mut bad) = (BTreeMap::new(), BTreeMap::new(), Vec::new());
    for r in &all {
        *count.entry(r.function.clone()).or_insert(0_usize) += 1;
        if r.error != "-" { *kinds.entry(r.error.split(':').next().unwrap().to_string()).or_insert(0_usize) += 1; }
        bad.extend(run(r));
    }
    println!("{file}: {} rows replayed, errors {kinds:?}, per function {count:?}", all.len());
    assert_eq!(all.len(), total);
    assert_eq!(NAMES.map(|n| count.get(n).copied().unwrap_or(0)), want);
    assert_eq!((kinds.get("InvalidInput"), kinds.get("TooManySteps"), kinds.get("SingularMatrix"), kinds.values().sum::<usize>()), (Some(&40), Some(&4), Some(&1), 45));
    assert!(bad.is_empty(), "{} differences:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}
#[test] fn replay_f64() { replay("cases.tsv", include_str!("../../tests/fixtures/cases.tsv"), double::run, 1559, [396, 164, 9, 615, 76, 60, 31, 64, 74, 23, 30, 17]); }
#[test] fn replay_f32() { replay("cases_f32.tsv", include_str!("../../tests/fixtures/cases_f32.tsv"), single::run, 1503, [396, 120, 6, 615, 76, 60, 22, 64, 74, 23, 30, 17]); }
#[test] fn band_lu_f64() { double::matrices(include_str!("../../tests/data/band_lu.tsv")); }
#[test] fn lu_extras_f64() { double::matrices(include_str!("../../tests/data/lu_extras.tsv")); }
#[test] fn lu_rcond_f64() { double::condition(include_str!("../../tests/data/lu_rcond.tsv")); }
#[test] fn band_lu_f32() { single::matrices(include_str!("../../tests/data/band_lu_f32.tsv")); }
#[test] fn lu_extras_f32() { single::matrices(include_str!("../../tests/data/lu_extras_f32.tsv")); }
#[test] fn lu_rcond_f32() { single::condition(include_str!("../../tests/data/lu_rcond_f32.tsv")); }
#[test] fn solve_integral_f64() { double::extensions(include_str!("../../tests/data/solve_integral.tsv")); }
#[test] fn event_dir_f64() { double::extensions(include_str!("../../tests/data/event_dir.tsv")); }
#[test] fn fixed_richardson_f64() { double::extensions(include_str!("../../tests/data/fixed_richardson.tsv")); }
#[test] fn solve_integral_f32() { single::extensions(include_str!("../../tests/data/solve_integral_f32.tsv")); }
#[test] fn event_dir_f32() { single::extensions(include_str!("../../tests/data/event_dir_f32.tsv")); }
#[test] fn fixed_richardson_f32() { single::extensions(include_str!("../../tests/data/fixed_richardson_f32.tsv")); }
#[test] fn fd_jacobian_f64() { double::differences(include_str!("../../tests/data/fd_jacobian.tsv")); }
#[test] fn rosenbrock23_fd_f64() { double::differences(include_str!("../../tests/data/rosenbrock23_fd.tsv")); }
#[test] fn helpers_f64() { double::helpers(include_str!("../../tests/fixtures/cases.tsv")); }
#[test] fn fd_jacobian_f32() { single::differences(include_str!("../../tests/data/fd_jacobian_f32.tsv")); }
#[test] fn rosenbrock23_fd_f32() { single::differences(include_str!("../../tests/data/rosenbrock23_fd_f32.tsv")); }
#[test] fn helpers_f32() { single::helpers(include_str!("../../tests/fixtures/cases_f32.tsv")); }
}
