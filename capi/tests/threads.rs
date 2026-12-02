//! Four threads call the exported C functions on the `solve`, `solve_event`, `rosenbrock23` and `lu_solve` rows of the
//! fixtures; every call gives the code, the bits and the detail of the single-thread run.
#![cfg(test)]

#[path = "../../tests/common/problems.rs"]
mod problems;
#[rustfmt::skip]
mod suite {

use core::ffi::c_void;
use crate::problems::Problem;
use ricemath_ode::{Float, Options};
use ricemath_ode_capi::{RmOdeErrorDetail, RmOdeEvent, RmOdeStats, options_to};
use core::{ptr, slice};

type Sig = (i32, Vec<u64>, RmOdeErrorDetail);
struct Row { function: String, method: String, problem: String, t0: f64, t1: f64, rtol: f64, atol: f64, extra: String }

#[rustfmt::skip]
fn rows(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let num = |s: &str| if s == "-" { f64::NAN } else { s.parse().unwrap() };
    lines.filter_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        let g = |n: &str| f[head.iter().position(|c| *c == n).unwrap()];
        ["solve", "solve_event", "rosenbrock23", "lu_solve"].contains(&g("function")).then(|| Row { function: g("function").into(), method: g("method").into(), problem: g("problem").into(),
            t0: num(g("t0")), t1: num(g("t1")), rtol: num(g("rtol")), atol: num(g("atol")), extra: g("extra").into() })
    }).collect()
}
impl Row {
    fn options<T: Float>(&self) -> Options<T> {
        let mut o = Options::default();
        o.rtol = T::from_f64(self.rtol);
        o.atol = T::from_f64(self.atol);
        if self.function == "solve" { if let Ok(m) = self.extra.parse::<u32>() { o.max_steps = m; } }
        o
    }
    fn lu<T: Float>(&self) -> (usize, Vec<T>, Vec<T>) {
        let parse = |s: &str| -> Vec<T> { s.split(',').filter_map(|v| v.parse::<f64>().ok().map(T::from_f64)).collect() };
        match self.extra.split(';').collect::<Vec<_>>().as_slice() { [n, a, b] => (n.parse().unwrap_or(0), parse(a), parse(b)), _ => (0, vec![], vec![]) }
    }
}

fn prob(ctx: *mut c_void) -> Problem {
    // SAFETY: ctx is the address of a live Problem of the calling thread.
    unsafe { *ctx.cast::<Problem>() }
}
fn view<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: the library passes n live values.
    unsafe { slice::from_raw_parts(p, n) }
}
fn view_mut<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: the library passes n live writable values.
    unsafe { slice::from_raw_parts_mut(p, n) }
}
unsafe extern "C" fn rhs<T: Float>(t: T, y: *const T, dy: *mut T, n: usize, c: *mut c_void) { prob(c).rhs(t, view(y, n), view_mut(dy, n)); }
unsafe extern "C" fn jac<T: Float>(t: T, y: *const T, jy: *mut T, jt: *mut T, n: usize, c: *mut c_void) { prob(c).jac(t, view(y, n), view_mut(jy, n * n), view_mut(jt, n)); }
unsafe extern "C" fn event<T: Float>(t: T, y: *const T, n: usize, c: *mut c_void) -> T { prob(c).event(t, view(y, n)) }

fn bits<T: Float>(v: &[T]) -> Vec<u64> { v.iter().map(|x| x.to_f64().to_bits()).collect() }
fn sb(s: &RmOdeStats) -> Vec<u64> { [s.steps, s.accepted, s.rejected, s.evaluations, s.jacobians].map(u64::from).to_vec() }
fn pb(p: &[usize]) -> Vec<u64> { p.iter().map(|x| u64::try_from(*x).unwrap()).collect() }
fn empty() -> RmOdeErrorDetail {
    RmOdeErrorDetail { code: 99, set: 31, expected: 9, found: 9, index: 9, expected_value: 9.0, found_value: 9.0, field: [1; 32], reason: [1; 128] }
}

macro_rules! body {
    ($t:ty) => {
        type T = $t;
        /// One call of the row with its own buffers and detail: the code, the bits and the detail.
        pub(crate) fn job(r: &Row) -> Sig {
            let (mut d, p) = (empty(), Problem::parse(&r.problem));
            let c = p.as_ref().map_or(ptr::null_mut(), |p| ptr::from_ref(p).cast_mut().cast::<c_void>());
            let y0 = p.map_or(vec![], |p| p.y0::<T>());
            let (n, t0, t1) = (y0.len(), T::from_f64(r.t0), T::from_f64(r.t1));
            let o = options_to(&r.options::<T>());
            let m = i32::from(r.method == "dopri5") + 2 * i32::from(r.method == "rkf45") + 3 * i32::from(r.method == "cash_karp");
            let (mut y, mut out) = (y0, RmOdeStats::default());
            let (mut w, mut pv) = (vec![T::ZERO; 12 * n * n + 40], vec![0_usize; n]);
            let (wl, dp) = (w.len(), &raw mut d);
            // SAFETY: live disjoint buffers of the stated lengths; every call has its own detail.
            let (code, mut v) = unsafe { match r.function.as_str() {
                "solve" => (c_solve(m, Some(rhs::<T>), c, t0, t1, y.as_mut_ptr(), n, &raw const o, w.as_mut_ptr(), wl, &raw mut out, dp), sb(&out)),
                "solve_event" => {
                    let mut e = RmOdeEvent { t: T::ZERO, found: 7, stats: out };
                    let code = c_event(m, Some(rhs::<T>), Some(event::<T>), c, t0, t1, y.as_mut_ptr(), n, &raw const o, w.as_mut_ptr(), wl, &raw mut e, dp);
                    (code, [vec![e.t.to_f64().to_bits(), u64::from(e.found.unsigned_abs())], sb(&e.stats)].concat())
                }
                "rosenbrock23" => (c_ros(Some(rhs::<T>), Some(jac::<T>), c, t0, t1, y.as_mut_ptr(), n, &raw const o, w.as_mut_ptr(), wl, pv.as_mut_ptr(), n, &raw mut out, dp), sb(&out)),
                _ => (0, vec![]),
            } };
            let (code, v) = if r.function == "lu_solve" {
                let (k, mut a, mut b) = r.lu::<T>();
                pv = vec![0; k];
                // SAFETY: live disjoint buffers of the stated lengths.
                let mut code = unsafe { c_factor(a.as_mut_ptr(), a.len(), k, pv.as_mut_ptr(), k, dp) };
                if code == 0 {
                    // SAFETY: live disjoint buffers of the stated lengths.
                    code = unsafe { c_lu(a.as_ptr(), a.len(), k, pv.as_ptr(), k, b.as_mut_ptr(), b.len(), dp) };
                }
                (code, [bits(&a), pb(&pv), bits(&b)].concat())
            } else { v.extend(bits(&y)); (code, v) };
            (code, v, d)
        }
    };
}
mod double {
    use super::*;
    use ricemath_ode_capi::{rm_ode_lu_factor as c_factor, rm_ode_lu_solve as c_lu, rm_ode_rosenbrock23 as c_ros, rm_ode_solve as c_solve, rm_ode_solve_event as c_event};
    body!(f64);
}
mod single {
    use super::*;
    use ricemath_ode_capi::{rm_ode_lu_factor_f32 as c_factor, rm_ode_lu_solve_f32 as c_lu, rm_ode_rosenbrock23_f32 as c_ros, rm_ode_solve_event_f32 as c_event, rm_ode_solve_f32 as c_solve};
    body!(f32);
}

fn run(name: &str, text: &str, job: fn(&Row) -> Sig) {
    let all = rows(text);
    let n = all.len();
    let single: Vec<Sig> = all.iter().map(job).collect();
    std::thread::scope(|s| {
        for i in 0..4 {
            let (all, single) = (&all, &single);
            s.spawn(move || {
                for _ in 0..3 {
                    for j in 0..n {
                        let k = (i * n / 4 + j) % n;
                        let r = &all[k];
                        assert!(job(r) == single[k], "{name} thread {i} row {k}: {} {} {}", r.function, r.method, r.problem);
                    }
                }
            });
        }
    });
    println!("{name}: {n} rows, 4 threads, 3 rounds");
}

#[test]
fn threads_f64() { run("cases.tsv", include_str!("../../tests/fixtures/cases.tsv"), double::job); }
#[test]
fn threads_f32() { run("cases_f32.tsv", include_str!("../../tests/fixtures/cases_f32.tsv"), single::job); }
}
