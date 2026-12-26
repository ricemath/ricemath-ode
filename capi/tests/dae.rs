//! The DAE exports replay `tests/data/dae_reference.tab` (Robertson, relative error 1e-5 as in
//! `tests/dae.rs`) through C callbacks and check one invalid input and a repaired start.
#![cfg(test)]
use core::ffi::c_void;
use core::ptr;
use ricemath_ode_capi::*;

const DATA: &str = include_str!("../../tests/data/dae_reference.tab");

fn get(p: *const f64, i: usize) -> f64 {
    // SAFETY: the callers pass pointers that the library gave out with at least i + 1 live values.
    unsafe { p.wrapping_add(i).read() }
}
fn put(p: *mut f64, i: usize, v: f64) {
    // SAFETY: the callers pass pointers that the library gave out with at least i + 1 writable values.
    unsafe { p.wrapping_add(i).write(v) }
}
unsafe extern "C" fn res(
    _t: f64,
    y: *const f64,
    yp: *const f64,
    out: *mut f64,
    _n: usize,
    _c: *mut c_void,
) {
    let (y0, y1, y2) = (get(y, 0), get(y, 1), get(y, 2));
    put(out, 0, get(yp, 0) + 0.04 * y0 - 1e4 * y1 * y2);
    put(
        out,
        1,
        get(yp, 1) - 0.04 * y0 + 1e4 * y1 * y2 + 3e7 * y1 * y1,
    );
    put(out, 2, y0 + y1 + y2 - 1.0);
}
unsafe extern "C" fn jac(
    _t: f64,
    y: *const f64,
    _yp: *const f64,
    c: f64,
    out: *mut f64,
    _n: usize,
    _ctx: *mut c_void,
) {
    let (y1, y2) = (get(y, 1), get(y, 2));
    let m = [
        0.04 + c,
        -1e4 * y2,
        -1e4 * y1,
        -0.04,
        1e4 * y2 + 6e7 * y1 + c,
        1e4 * y1,
        1.0,
        1.0,
        1.0,
    ];
    for (i, v) in m.iter().enumerate() {
        put(out, i, *v);
    }
}
unsafe extern "C" fn count(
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
fn options() -> RmOdeOptions<f64> {
    let mut o = RmOdeOptions {
        rtol: 0.0,
        atol: 0.0,
        first_step: 0.0,
        max_step: 0.0,
        max_steps: 0,
    };
    // SAFETY: `o` is writable and aligned; the null detail is allowed.
    let code = unsafe { rm_ode_default_options(&raw mut o, ptr::null_mut()) };
    assert_eq!(code, 0);
    o.rtol = 1e-8;
    o.atol = 1e-12;
    o
}

fn reference() -> Vec<(f64, usize, f64)> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            (p.len() == 6 && p[2] == "robertson").then(|| {
                (
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                    p[5].parse().unwrap(),
                )
            })
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Kind {
    Plain,
    Fd,
    Observe,
    Differential,
}

struct Bufs {
    y: [f64; 3],
    yp: [f64; 3],
    work: Vec<f64>,
    piv: [usize; 3],
    o: RmOdeOptions<f64>,
    st: RmOdeStats,
    count_n: u32,
    t1: f64,
}

fn plain(b: &mut Bufs) -> i32 {
    let wl = b.work.len();
    // SAFETY: every pointer is live for its stated length; the callbacks follow the contract.
    unsafe {
        rm_ode_dae(
            Some(res),
            Some(jac),
            ptr::null_mut(),
            0.0,
            b.t1,
            b.y.as_mut_ptr(),
            b.yp.as_mut_ptr(),
            3,
            &raw const b.o,
            b.work.as_mut_ptr(),
            wl,
            b.piv.as_mut_ptr(),
            3,
            &raw mut b.st,
            ptr::null_mut(),
        )
    }
}

fn fd(b: &mut Bufs) -> i32 {
    let wl = b.work.len();
    // SAFETY: every pointer is live for its stated length; the callbacks follow the contract.
    unsafe {
        rm_ode_dae_fd(
            Some(res),
            ptr::null_mut(),
            0.0,
            b.t1,
            b.y.as_mut_ptr(),
            b.yp.as_mut_ptr(),
            3,
            &raw const b.o,
            b.work.as_mut_ptr(),
            wl,
            b.piv.as_mut_ptr(),
            3,
            &raw mut b.st,
            ptr::null_mut(),
        )
    }
}

fn observe(b: &mut Bufs) -> i32 {
    let wl = b.work.len();
    let ctx = (&raw mut b.count_n).cast::<c_void>();
    // SAFETY: every pointer is live for its stated length; the callbacks follow the contract.
    unsafe {
        rm_ode_dae_observe(
            Some(res),
            Some(jac),
            Some(count),
            ctx,
            0.0,
            b.t1,
            b.y.as_mut_ptr(),
            b.yp.as_mut_ptr(),
            3,
            &raw const b.o,
            b.work.as_mut_ptr(),
            wl,
            b.piv.as_mut_ptr(),
            3,
            &raw mut b.st,
            ptr::null_mut(),
        )
    }
}

fn differential(b: &mut Bufs) -> i32 {
    let wl = b.work.len();
    let flags = [1u8, 1, 0];
    // SAFETY: every pointer is live for its stated length; the callbacks follow the contract.
    unsafe {
        rm_ode_dae_differential(
            Some(res),
            Some(jac),
            ptr::null_mut(),
            flags.as_ptr(),
            3,
            0.0,
            b.t1,
            b.y.as_mut_ptr(),
            b.yp.as_mut_ptr(),
            3,
            &raw const b.o,
            b.work.as_mut_ptr(),
            wl,
            b.piv.as_mut_ptr(),
            3,
            &raw mut b.st,
            ptr::null_mut(),
        )
    }
}

fn run(kind: Kind, t1: f64) -> ([f64; 3], u32) {
    let mut b = Bufs {
        y: [1.0, 0.0, 0.0],
        yp: [-0.04, 0.04, 0.0],
        work: vec![0.0; 3 * 3 + 24 * 3 + 12],
        piv: [0usize; 3],
        o: options(),
        st: RmOdeStats::default(),
        count_n: 0,
        t1,
    };
    let code = match kind {
        Kind::Plain => plain(&mut b),
        Kind::Fd => fd(&mut b),
        Kind::Observe => observe(&mut b),
        Kind::Differential => differential(&mut b),
    };
    assert_eq!(code, 0);
    assert!(b.st.steps > 0);
    (b.y, b.count_n)
}

fn work_len(which: usize) -> usize {
    let mut len = 0usize;
    let p = &raw mut len;
    let d = ptr::null_mut();
    let code = match which {
        // SAFETY: the output is a live `usize`; the null detail is allowed.
        0 => unsafe { rm_ode_dae_work_len(3, p, d) },
        // SAFETY: the output is a live `usize`; the null detail is allowed.
        1 => unsafe { rm_ode_dae_fd_work_len(3, p, d) },
        // SAFETY: the output is a live `usize`; the null detail is allowed.
        2 => unsafe { rm_ode_dae_band_work_len(3, 1, 1, p, d) },
        // SAFETY: the output is a live `usize`; the null detail is allowed.
        3 => unsafe { rm_ode_dae_consistent_start_work_len(3, p, d) },
        // SAFETY: the output is a live `usize`; the null detail is allowed.
        _ => unsafe { rm_ode_dae_consistent_start_fd_work_len(3, p, d) },
    };
    assert_eq!(code, 0);
    len
}

#[test]
fn dae_replays_reference_values() {
    let lens: Vec<usize> = (0..5).map(work_len).collect();
    assert_eq!(
        (lens[0], lens[1], lens[3], lens[4]),
        (9 + 72, 9 + 72 + 12, 18 + 18, 18 + 18 + 12)
    );
    let rows = reference();
    assert!(rows.len() > 1);
    for kind in [Kind::Plain, Kind::Fd, Kind::Observe, Kind::Differential] {
        for &(t, i, v) in &rows {
            let (y, steps_seen) = run(kind, t);
            if matches!(kind, Kind::Observe) {
                assert!(steps_seen > 0);
            }
            assert!(
                (y[i] - v).abs() / v.abs() < 1e-5,
                "t = {t}, i = {i}: {} vs {v}",
                y[i]
            );
        }
    }
}

#[test]
fn dae_consistent_start_repairs_yp() {
    let (mut y, mut yp) = ([1.0, 0.0, 0.0], [0.0; 3]);
    let (mut work, mut piv) = (vec![0.0; 2 * 9 + 18], [0usize; 3]);
    let (o, mut st) = (options(), RmOdeStats::default());
    let flags = [1u8, 1, 0];
    // SAFETY: every pointer is live for its stated length; the callbacks follow the contract.
    let code = unsafe {
        rm_ode_dae_consistent_start(
            Some(res),
            Some(jac),
            ptr::null_mut(),
            0.0,
            y.as_mut_ptr(),
            yp.as_mut_ptr(),
            3,
            flags.as_ptr(),
            3,
            &raw const o,
            work.as_mut_ptr(),
            work.len(),
            piv.as_mut_ptr(),
            3,
            &raw mut st,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert!((yp[0] + 0.04).abs() < 1e-8 && (yp[1] - 0.04).abs() < 1e-8);
}

#[test]
fn dae_invalid_input_gives_a_status() {
    let mut yp = [-0.04, 0.04, 0.0];
    let (mut work, mut piv) = (vec![0.0; 100], [0usize; 3]);
    let (o, mut st) = (options(), RmOdeStats::default());
    // SAFETY: the null `y` is the invalid input; the other pointers are live.
    let code = unsafe {
        rm_ode_dae(
            Some(res),
            Some(jac),
            ptr::null_mut(),
            0.0,
            1.0,
            ptr::null_mut(),
            yp.as_mut_ptr(),
            3,
            &raw const o,
            work.as_mut_ptr(),
            100,
            piv.as_mut_ptr(),
            3,
            &raw mut st,
            ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, 6);
    assert_eq!(code >> 8, 6);
}
