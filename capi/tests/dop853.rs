//! The DOP853 exports replay `tests/data/dop853.tsv` (mpmath values) through C callbacks and check
//! one invalid input for each shape.
#![cfg(test)]
use core::ffi::c_void;
use core::ptr;
use ricemath_ode_capi::*;

const DATA: &str = include_str!("../../tests/data/dop853.tsv");
const TOL: f64 = 1e-11;
type Rhs = unsafe extern "C" fn(f64, *const f64, *mut f64, usize, *mut c_void);

fn get(p: *const f64, i: usize) -> f64 {
    // SAFETY: the callers pass pointers that the library gave out with at least i + 1 live values.
    unsafe { p.wrapping_add(i).read() }
}
fn put(p: *mut f64, i: usize, v: f64) {
    // SAFETY: the callers pass pointers that the library gave out with at least i + 1 writable values.
    unsafe { p.wrapping_add(i).write(v) }
}
unsafe extern "C" fn decay(_t: f64, y: *const f64, dy: *mut f64, _n: usize, _c: *mut c_void) {
    put(dy, 0, -get(y, 0));
}
unsafe extern "C" fn oscillator(_t: f64, y: *const f64, dy: *mut f64, _n: usize, _c: *mut c_void) {
    put(dy, 0, get(y, 1));
    put(dy, 1, -get(y, 0));
}
unsafe extern "C" fn cosine(_t: f64, y: *const f64, _n: usize, _c: *mut c_void) -> f64 {
    get(y, 0)
}

fn rows() -> Vec<(String, f64, usize, f64)> {
    DATA.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            (
                p[2].to_string(),
                p[3].parse().unwrap(),
                p[4].parse().unwrap(),
                p[5].parse().unwrap(),
            )
        })
        .collect()
}

fn tight() -> RmOdeOptions<f64> {
    let mut o = RmOdeOptions {
        rtol: 0.0,
        atol: 0.0,
        first_step: 0.0,
        max_step: 0.0,
        max_steps: 0,
    };
    // SAFETY: `o` is writable and aligned.
    let code = unsafe { rm_ode_default_options(&raw mut o, ptr::null_mut()) };
    assert_eq!(code, 0);
    o.rtol = 1e-13;
    o.atol = 1e-15;
    o
}

#[test]
fn c_solve_matches_mpmath_values() {
    let mut len = 0usize;
    // SAFETY: `len` is writable.
    let code = unsafe { rm_ode_dop853_work_len(2, &raw mut len, ptr::null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(len, 52);
    let data = rows();
    assert_eq!(data.len(), 18);
    for (problem, t, index, value) in data {
        let (mut y, f): (Vec<f64>, Rhs) = if problem == "decay" {
            (vec![1.0], decay)
        } else {
            (vec![1.0, 0.0], oscillator)
        };
        let n = y.len();
        let mut work = vec![0.0; 26 * n];
        let mut stats = RmOdeStats::default();
        let o = tight();
        // SAFETY: all buffers are live and sized as documented.
        let code = unsafe {
            rm_ode_dop853_solve(
                Some(f),
                ptr::null_mut(),
                0.0,
                t,
                y.as_mut_ptr(),
                n,
                &raw const o,
                work.as_mut_ptr(),
                work.len(),
                &raw mut stats,
                ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!((y[index] - value).abs() < TOL, "{problem} t={t}");
    }
}

#[test]
fn c_dense_and_event_run() {
    let data: Vec<_> = rows()
        .into_iter()
        .filter(|r| r.0 == "oscillator" && r.2 == 0)
        .collect();
    let t_out: Vec<f64> = data.iter().map(|r| r.1).collect();
    let mut y = [1.0, 0.0];
    let mut out = vec![0.0; 2 * t_out.len()];
    let mut work = vec![0.0; 52];
    let mut o = tight();
    o.rtol = 1e-12;
    let mut stats = RmOdeStats::default();
    // SAFETY: all buffers are live and sized as documented.
    let code = unsafe {
        rm_ode_dop853_solve_dense(
            Some(oscillator),
            ptr::null_mut(),
            0.0,
            y.as_mut_ptr(),
            2,
            t_out.as_ptr(),
            t_out.len(),
            out.as_mut_ptr(),
            out.len(),
            &raw const o,
            work.as_mut_ptr(),
            work.len(),
            &raw mut stats,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    for (i, r) in data.iter().enumerate() {
        assert!((out[2 * i] - r.3).abs() < 1e-9, "t={}", r.1);
    }
    let mut y = [1.0, 0.0];
    let mut work = vec![0.0; 78];
    let o = tight();
    let mut ev = RmOdeEvent {
        t: 0.0,
        found: 0,
        stats: RmOdeStats::default(),
    };
    // SAFETY: all buffers are live and sized as documented.
    let code = unsafe {
        rm_ode_dop853_solve_event(
            Some(oscillator),
            Some(cosine),
            ptr::null_mut(),
            0.0,
            3.0,
            y.as_mut_ptr(),
            2,
            &raw const o,
            work.as_mut_ptr(),
            work.len(),
            &raw mut ev,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(ev.found, 1);
    assert!((ev.t - core::f64::consts::FRAC_PI_2).abs() < 1e-9);
}

#[test]
fn c_step_dense_and_norm_agree_with_the_exact_decay() {
    let (mut k, mut y_new, mut e5, mut e3) = ([0.0; 16], [0.0], [0.0], [0.0]);
    k[0] = -1.0;
    let (mut rc, mut out) = ([0.0; 7], [0.0]);
    let one = [1.0];
    let call = |code: i32| assert_eq!(code, 0);
    // SAFETY: all buffers are live and sized as documented.
    call(unsafe {
        rm_ode_dop853_step(
            Some(decay),
            ptr::null_mut(),
            0.0,
            0.2,
            one.as_ptr(),
            1,
            k.as_mut_ptr(),
            16,
            y_new.as_mut_ptr(),
            e5.as_mut_ptr(),
            e3.as_mut_ptr(),
            ptr::null_mut(),
        )
    });
    // SAFETY: as above.
    call(unsafe {
        rm_ode_dop853_dense_prepare(
            Some(decay),
            ptr::null_mut(),
            0.0,
            0.2,
            one.as_ptr(),
            1,
            y_new.as_ptr(),
            k.as_mut_ptr(),
            16,
            rc.as_mut_ptr(),
            7,
            ptr::null_mut(),
        )
    });
    // SAFETY: as above.
    call(unsafe {
        rm_ode_dop853_dense_eval(
            0.0,
            0.2,
            one.as_ptr(),
            1,
            rc.as_ptr(),
            7,
            0.1,
            out.as_mut_ptr(),
            1,
            ptr::null_mut(),
        )
    });
    assert!((out[0] - (-0.1_f64).exp()).abs() < 1e-10);
    let mut norm = 0.0;
    // SAFETY: as above.
    call(unsafe {
        rm_ode_dop853_error_norm(
            e5.as_ptr(),
            e3.as_ptr(),
            one.as_ptr(),
            y_new.as_ptr(),
            1,
            1e-10,
            1e-10,
            &raw mut norm,
            ptr::null_mut(),
        )
    });
    assert!(norm.is_finite() && norm >= 0.0);
}

#[test]
fn c_invalid_input_names_the_argument() {
    let mut y = [1.0];
    let mut work = [0.0; 26];
    let mut stats = RmOdeStats::default();
    let mut o = tight();
    o.rtol = -1.0;
    // SAFETY: all buffers are live; the call must reject the options.
    let code = unsafe {
        rm_ode_dop853_solve(
            Some(decay),
            ptr::null_mut(),
            0.0,
            1.0,
            y.as_mut_ptr(),
            1,
            &raw const o,
            work.as_mut_ptr(),
            26,
            &raw mut stats,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 1 + 256 * 7);
    // SAFETY: a null callback is rejected before any use.
    let code = unsafe {
        rm_ode_dop853_solve(
            None,
            ptr::null_mut(),
            0.0,
            1.0,
            y.as_mut_ptr(),
            1,
            &raw const o,
            work.as_mut_ptr(),
            26,
            &raw mut stats,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ODE_NULL_POINTER + 256);
    let (mut rc, mut out) = ([0.0; 3], [0.0]);
    let one = [1.0];
    // SAFETY: buffers live; rc is too short and is rejected.
    let code = unsafe {
        rm_ode_dop853_dense_eval(
            0.0,
            0.2,
            one.as_ptr(),
            1,
            rc.as_mut_ptr(),
            3,
            0.1,
            out.as_mut_ptr(),
            1,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 1 + 256 * 5);
}
