//! The Radau IIA and BDF exports replay `tests/data/radau5.tsv` and `tests/data/bdf_reference.tab`
//! through C callbacks (same tolerances as the Rust tests) and check one invalid input per solver.
#![cfg(test)]
use core::ffi::c_void;
use core::ptr;
use ricemath_ode_capi::*;

const RADAU: &str = include_str!("../../tests/data/radau5.tsv");
const BDF: &str = include_str!("../../tests/data/bdf_reference.tab");

fn get(p: *const f64, i: usize) -> f64 {
    // SAFETY: the callers pass pointers that the library gave out with at least i + 1 live values.
    unsafe { p.wrapping_add(i).read() }
}
fn put(p: *mut f64, i: usize, v: f64) {
    // SAFETY: the callers pass pointers that the library gave out with at least i + 1 writable values.
    unsafe { p.wrapping_add(i).write(v) }
}
unsafe extern "C" fn rob(_t: f64, y: *const f64, dy: *mut f64, _n: usize, _c: *mut c_void) {
    let (r1, r2, r3) = (
        0.04 * get(y, 0),
        1e4 * get(y, 1) * get(y, 2),
        3e7 * get(y, 1) * get(y, 1),
    );
    put(dy, 0, -r1 + r2);
    put(dy, 1, r1 - r2 - r3);
    put(dy, 2, r3);
}
unsafe extern "C" fn rob_jac(_t: f64, y: *const f64, j: *mut f64, _n: usize, _c: *mut c_void) {
    let (y1, y2) = (get(y, 1), get(y, 2));
    let m = [
        -0.04,
        1e4 * y2,
        1e4 * y1,
        0.04,
        -1e4 * y2 - 6e7 * y1,
        -1e4 * y1,
        0.0,
        6e7 * y1,
        0.0,
    ];
    for (i, v) in m.iter().enumerate() {
        put(j, i, *v);
    }
}
unsafe extern "C" fn count_radau(
    _t0: f64,
    _t1: f64,
    _y0: *const f64,
    z: *const f64,
    n: usize,
    c: *mut c_void,
) {
    assert!(n == 3 && get(z, 0).is_finite());
    // SAFETY: the test passes a live `u32` as context.
    unsafe { *c.cast::<u32>() += 1 };
}
unsafe extern "C" fn count_bdf(
    _t0: f64,
    _t1: f64,
    order: usize,
    d: *const f64,
    n: usize,
    c: *mut c_void,
) {
    assert!((1..=5).contains(&order) && n == 3 && get(d, 0).is_finite());
    // SAFETY: the test passes a live `u32` as context.
    unsafe { *c.cast::<u32>() += 1 };
}

fn idx(x: f64) -> usize {
    format!("{x}").parse().unwrap_or(usize::MAX)
}
fn rows(data: &str, problem: &str) -> Vec<(f64, usize, f64)> {
    data.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            (p.len() == 6 && p[2] == problem).then(|| {
                (
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                    p[5].parse().unwrap(),
                )
            })
        })
        .collect()
}
fn options(rtol: f64, atol: f64) -> RmOdeOptions<f64> {
    let mut o = RmOdeOptions {
        rtol,
        atol,
        first_step: 0.0,
        max_step: 0.0,
        max_steps: 0,
    };
    // SAFETY: `o` is writable and aligned.
    assert_eq!(
        // SAFETY: the pointers are live and the null detail is allowed.
        unsafe { rm_ode_default_options(&raw mut o, ptr::null_mut()) },
        0
    );
    o.rtol = rtol;
    o.atol = atol;
    o
}
fn close(got: f64, want: f64, rel: f64, abs: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs() + abs,
        "{got} vs {want}"
    );
}

#[test]
fn radau5_replays_reference_values() {
    let (mut c, mut a) = ([0.0; 3], [0.0; 9]);
    // SAFETY: both buffers have the documented 3 and 9 entries.
    assert_eq!(
        // SAFETY: the pointers are live and the null detail is allowed.
        unsafe { rm_ode_radau5_tableau(c.as_mut_ptr(), a.as_mut_ptr(), ptr::null_mut()) },
        0
    );
    for (t, _, v) in rows(RADAU, "node") {
        close(c[idx(t)], v, 1e-14, 1e-15);
    }
    for (t, j, v) in rows(RADAU, "matrix") {
        close(a[3 * idx(t) + j], v, 1e-13, 1e-14);
    }
    let mut len = 0usize;
    // SAFETY: `len` is writable.
    assert_eq!(
        // SAFETY: the pointers are live and the null detail is allowed.
        unsafe { rm_ode_radau5_work_len(3, &raw mut len, ptr::null_mut()) },
        0
    );
    assert_eq!(len, 6 * 9 + 16 * 3);
    for (t, i, v) in rows(RADAU, "robertson") {
        let (y, _) = run_radau(t, 1e-10, 1e-14, false);
        close(y[i], v, 1e-6, 1e-12);
    }
    for (t, i, v) in rows(RADAU, "robertson_x") {
        let (y, _) = run_radau(t, 1e-9, 1e-13, false);
        close(y[i], v, 1e-5, 1e-11);
        assert!((y[0] + y[1] + y[2] - 1.0).abs() < 1e-8);
    }
}

fn run_radau(t1: f64, rtol: f64, atol: f64, observe: bool) -> ([f64; 3], u32) {
    let mut y = [1.0, 0.0, 0.0];
    let mut work = vec![0.0; 6 * 9 + 16 * 3];
    let mut pivots = [0usize; 9];
    let mut stats = RmOdeStats::default();
    let mut detail = core::mem::MaybeUninit::<RmOdeErrorDetail>::zeroed();
    let mut calls = 0u32;
    let o = options(rtol, atol);
    let ctx = (&raw mut calls).cast::<c_void>();
    let code = if observe {
        // SAFETY: all buffers are live with the stated lengths; callbacks follow the contract.
        unsafe {
            rm_ode_radau5_observe(
                Some(rob),
                Some(rob_jac),
                Some(count_radau),
                ctx,
                0.0,
                t1,
                y.as_mut_ptr(),
                3,
                &raw const o,
                work.as_mut_ptr(),
                work.len(),
                pivots.as_mut_ptr(),
                9,
                &raw mut stats,
                detail.as_mut_ptr(),
            )
        }
    } else {
        // SAFETY: all buffers are live with the stated lengths; callbacks follow the contract.
        unsafe {
            rm_ode_radau5(
                Some(rob),
                Some(rob_jac),
                ptr::null_mut(),
                0.0,
                t1,
                y.as_mut_ptr(),
                3,
                &raw const o,
                work.as_mut_ptr(),
                work.len(),
                pivots.as_mut_ptr(),
                9,
                &raw mut stats,
                detail.as_mut_ptr(),
            )
        }
    };
    assert_eq!(code, 0);
    (y, if observe { calls } else { stats.accepted })
}

#[test]
fn radau5_observer_sees_each_accepted_step_and_fd_agrees() {
    let (y, calls) = run_radau(0.4, 1e-10, 1e-14, true);
    let (plain, accepted) = run_radau(0.4, 1e-10, 1e-14, false);
    assert_eq!(y, plain);
    assert_eq!(calls, accepted);
    let mut yf = [1.0, 0.0, 0.0];
    let mut work = vec![0.0; 6 * 9 + 16 * 3 + 9];
    let (mut pivots, mut stats, o) = ([0usize; 9], RmOdeStats::default(), options(1e-10, 1e-14));
    // SAFETY: buffers are live with the stated lengths.
    let code = unsafe {
        rm_ode_radau5_fd(
            Some(rob),
            ptr::null_mut(),
            0.0,
            0.4,
            yf.as_mut_ptr(),
            3,
            &raw const o,
            work.as_mut_ptr(),
            work.len(),
            pivots.as_mut_ptr(),
            9,
            &raw mut stats,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    for (v, w) in yf.iter().zip(y) {
        close(*v, w, 1e-6, 1e-12);
    }
}

#[test]
fn bdf_replays_reference_values() {
    let mut len = 0usize;
    // SAFETY: `len` is writable.
    assert_eq!(
        // SAFETY: the pointers are live and the null detail is allowed.
        unsafe { rm_ode_bdf_work_len(3, &raw mut len, ptr::null_mut()) },
        0
    );
    assert_eq!(len, 2 * 9 + 23 * 3);
    let cases = [
        (0.4, "robertson", 1e-5, 1e-10),
        (40.0, "robertson_x", 1e-4, 1e-9),
    ];
    for (t, problem, rel, abs) in cases {
        for (_, i, v) in rows(BDF, problem) {
            let mut y = [1.0, 0.0, 0.0];
            let mut work = vec![0.0; len];
            let (mut pivots, mut stats, o) =
                ([0usize; 3], RmOdeStats::default(), options(1e-8, 1e-12));
            let mut calls = 0u32;
            // SAFETY: buffers are live with the stated lengths.
            let code = unsafe {
                rm_ode_bdf_observe(
                    Some(rob),
                    Some(rob_jac),
                    Some(count_bdf),
                    (&raw mut calls).cast(),
                    0.0,
                    t,
                    y.as_mut_ptr(),
                    3,
                    &raw const o,
                    work.as_mut_ptr(),
                    len,
                    pivots.as_mut_ptr(),
                    3,
                    &raw mut stats,
                    ptr::null_mut(),
                )
            };
            assert_eq!(code, 0);
            assert_eq!(calls, stats.accepted);
            close(y[i], v, rel, abs);
        }
    }
}

#[test]
fn invalid_inputs_are_reported() {
    let mut y = [1.0, 0.0, 0.0];
    let mut work = vec![0.0; 6 * 9 + 16 * 3];
    let (mut pivots, mut stats) = ([0usize; 9], RmOdeStats::default());
    let bad = options(-1.0, 1e-12);
    let mut detail = core::mem::MaybeUninit::<RmOdeErrorDetail>::zeroed();
    // SAFETY: buffers are live with the stated lengths; the invalid option is rejected before any callback runs.
    let code = unsafe {
        rm_ode_radau5(
            Some(rob),
            Some(rob_jac),
            ptr::null_mut(),
            0.0,
            1.0,
            y.as_mut_ptr(),
            3,
            &raw const bad,
            work.as_mut_ptr(),
            work.len(),
            pivots.as_mut_ptr(),
            9,
            &raw mut stats,
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, RM_ODE_INVALID_INPUT + 256 * 8);
    // SAFETY: as above.
    let code = unsafe {
        rm_ode_bdf(
            Some(rob),
            Some(rob_jac),
            ptr::null_mut(),
            0.0,
            1.0,
            y.as_mut_ptr(),
            3,
            &raw const bad,
            work.as_mut_ptr(),
            work.len(),
            pivots.as_mut_ptr(),
            3,
            &raw mut stats,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ODE_INVALID_INPUT + 256 * 8);
    // SAFETY: a null callback is rejected before use.
    let code = unsafe {
        rm_ode_bdf(
            Some(rob),
            None,
            ptr::null_mut(),
            0.0,
            1.0,
            y.as_mut_ptr(),
            3,
            &raw const bad,
            work.as_mut_ptr(),
            work.len(),
            pivots.as_mut_ptr(),
            3,
            &raw mut stats,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ODE_NULL_POINTER + 256 * 2);
}
