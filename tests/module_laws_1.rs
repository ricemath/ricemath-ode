//! Fixed-seed algebraic laws for the stiff solvers, DOP853 building blocks and drivers.
#![cfg(test)]

const MODULES: [&str; 8] = [
    "bdf",
    "dae",
    "dense",
    "dop853",
    "dop853_solve",
    "event",
    "radau5",
    "rosenbrock23",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}

mod common;

use ricemath_ode::bdf::bdf_interp;
use ricemath_ode::dae::{dae_consistent_start, dae_consistent_start_work_len};
use ricemath_ode::dop853::{
    dop853_dense_eval, dop853_dense_prepare, dop853_error_norm, dop853_solve, dop853_solve_dense,
    dop853_step, dop853_work_len,
};
use ricemath_ode::radau5::{radau5_interp, radau5_tableau};
use ricemath_ode::{Error, Options, rosenbrock23_step, rosenbrock23_work_len};

// law elsewhere: dense | tests/sverif.rs::d4_10_dense_output_is_observer_step_hermite_both_precisions
// law elsewhere: event | tests/sverif.rs::d4_15_event_time_monotone_under_root_shift_both_precisions

/// Xorshift64, with a separate fixed seed in each law.
struct Random(u64);

impl Random {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    fn number(&mut self) -> f64 {
        2.0 * f64::from(self.word()) / 4_294_967_296.0 - 1.0
    }
}

/// Finite inputs in [-1, 1), state lengths 1..=8 and integer orders 1..=5.
fn law(seed: u64, check: impl Fn([f64; 32], usize, usize)) {
    let mut random = Random(seed);
    for case in 0..2000 {
        let values = core::array::from_fn(|_| random.number());
        let n = usize::try_from(random.word() % 8 + 1).unwrap();
        let order = usize::try_from(random.word() % 5 + 1).unwrap();
        let result =
            std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| check(values, n, order)));
        assert!(
            result.is_ok(),
            "seed={seed}, case={case}, n={n}, order={order}, input={values:?}"
        );
    }
}

fn near(got: f64, want: f64, bound: f64) {
    assert!(
        (got - want).abs() <= bound,
        "got={got:e}, want={want:e}, bound={bound:e}"
    );
}

fn polynomial(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |sum, a| sum * x + a)
}

// Tolerance source: docs/methods/bdf.md#bdf_interp, an exact polynomial of degree order.
// PLAN.md D12 uses epsilon for algebraic evaluation. With |c_i| <= 1, nodes in [-5,0]
// and order <= 5, 2^5 differences and five polynomial powers bound rounding by
// 2^5 * 5^5 * 64 epsilon (including formation of the differences), without truncation error.
#[test]
fn bdf_backward_differences_reproduce_polynomials() {
    law(0xBDF1, |v, n, order| {
        let s = (v[31] - 1.0) / 2.0;
        let mut d = vec![0.0; (order + 1) * n];
        let mut want = vec![0.0; n];
        for i in 0..n {
            let c: Vec<f64> = (0..=order).map(|j| v[(i + j) % 30]).collect();
            let mut samples: Vec<f64> = (0..=order)
                .map(|j| polynomial(&c, -f64::from(u32::try_from(j).unwrap())))
                .collect();
            for j in 0..=order {
                d[j * n + i] = samples[0];
                for k in 0..order - j {
                    samples[k] -= samples[k + 1];
                }
            }
            want[i] = polynomial(&c, s);
        }
        let mut out = vec![0.0; n];
        bdf_interp(s, order, &d, &mut out).unwrap();
        for (got, expected) in out.iter().zip(&want) {
            near(*got, *expected, 32.0 * 3125.0 * 64.0 * f64::EPSILON);
        }
        bdf_interp(0.0, order, &d, &mut out).unwrap();
        for (got, expected) in out.iter().zip(&d) {
            assert_eq!(got.to_bits(), expected.to_bits());
        }
    });
}

// Tolerance source: dae_consistent_start's rustdoc: residual <=
// (atol + rtol) max(1, |y|, |yp|). Here |y| <= 2, |yp| <= 2 after repair.
// The residual equations have unit coefficients on the repaired variables, so the
// same bound applies to their closed forms. Fixed components must stay bit-identical.
#[test]
fn dae_consistent_start_projects_onto_the_constraint() {
    law(0xDAE1, |v, pairs, _| {
        let n = 2 * pairs;
        let rate = v[30];
        let scale = 2.0 * v[31];
        let mut y = v[..n].to_vec();
        let mut yp = v[16..16 + n].to_vec();
        let (before, before_p) = (y.clone(), yp.clone());
        let differential: Vec<bool> = (0..n).map(|i| i % 2 == 0).collect();
        let mut options = Options::default();
        (options.rtol, options.atol) = (1e-10, 1e-12);
        let res = |_: f64, y: &[f64], yp: &[f64], f: &mut [f64]| {
            for i in (0..n).step_by(2) {
                f[i] = yp[i] + rate * y[i];
                f[i + 1] = y[i + 1] - scale * y[i];
            }
        };
        let jac = |_: f64, _: &[f64], _: &[f64], c: f64, j: &mut [f64]| {
            j.fill(0.0);
            for i in (0..n).step_by(2) {
                j[i * n + i] = rate + c;
                j[(i + 1) * n + i] = -scale;
                j[(i + 1) * n + i + 1] = 1.0;
            }
        };
        dae_consistent_start(
            res,
            jac,
            v[29],
            (&mut y, &mut yp),
            &differential,
            &options,
            (
                &mut vec![0.0; dae_consistent_start_work_len(n)],
                &mut vec![0; n],
            ),
        )
        .unwrap();
        let bound = 2.0 * (options.atol + options.rtol);
        for i in (0..n).step_by(2) {
            assert_eq!(y[i].to_bits(), before[i].to_bits());
            assert_eq!(yp[i + 1].to_bits(), before_p[i + 1].to_bits());
            near(yp[i], -rate * before[i], bound);
            near(y[i + 1], scale * before[i], bound);
        }
        let repaired = (y.clone(), yp.clone());
        dae_consistent_start(
            res,
            jac,
            v[29],
            (&mut y, &mut yp),
            &differential,
            &options,
            (
                &mut vec![0.0; dae_consistent_start_work_len(n)],
                &mut vec![0; n],
            ),
        )
        .unwrap();
        assert_eq!(y, repaired.0, "projection is idempotent");
        assert_eq!(yp, repaired.1, "projection is idempotent");
    });
}

// Tolerance source: docs/methods/dop853.md#dop853_error_norm. Its sums of squares
// give sign symmetry, homogeneity in both errors, and invariance when state, errors
// and atol scale together. PLAN.md D12's epsilon scale applies; 128 epsilon covers
// eight components, two sums, the square root and the final division.
#[test]
fn dop853_error_norm_has_sign_and_scale_symmetry() {
    law(0x00D0_8531, |v, n, _| {
        let a = v[..n].to_vec();
        let b = v[8..8 + n].to_vec();
        let y0 = v[16..16 + n].to_vec();
        let y1 = v[24..24 + n].to_vec();
        let scale = 0.25 + 4.0 * v[31].abs();
        let mul = |s: &[f64], k: f64| s.iter().map(|x| x * k).collect::<Vec<_>>();
        let base = dop853_error_norm(&a, &b, &y0, &y1, 0.01, 0.1);
        let sign = dop853_error_norm(&mul(&a, -1.0), &mul(&b, -1.0), &y0, &y1, 0.01, 0.1);
        assert_eq!(sign.to_bits(), base.to_bits());
        let scaled = dop853_error_norm(
            &mul(&a, scale),
            &mul(&b, scale),
            &mul(&y0, scale),
            &mul(&y1, scale),
            0.01 * scale,
            0.1,
        );
        near(scaled, base, 128.0 * f64::EPSILON * base);
        let homogeneous = dop853_error_norm(&mul(&a, scale), &mul(&b, scale), &y0, &y1, 0.01, 0.1);
        near(
            homogeneous,
            scale * base,
            128.0 * f64::EPSILON * scale * base,
        );
        near(
            dop853_error_norm(&vec![0.0; n], &vec![0.0; n], &y0, &y1, 0.01, 0.1),
            0.0,
            0.0,
        );
    });
}

// Tolerance source: docs/methods/dop853.md: step order 8, dense order 7 and its
// nested polynomial. Constant forcing has a linear exact solution, so both have
// zero truncation error. PLAN.md D12 uses epsilon for a single step; 128 epsilon
// covers the 16-stage weighted sums and seven dense coefficients on |y|, |f| <= 1.
#[test]
fn dop853_step_and_dense_output_reproduce_linear_motion() {
    law(0x00D0_8532, |v, n, _| {
        let y = &v[..n];
        let slopes = &v[8..8 + n];
        let h = 0.01 + v[30].abs();
        let t = v[31];
        let mut f = |_: f64, _: &[f64], dy: &mut [f64]| dy.copy_from_slice(slopes);
        let mut k = vec![0.0; 16 * n];
        k[..n].copy_from_slice(slopes);
        let (mut end, mut e5, mut e3) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        dop853_step(&mut f, t, h, y, &mut k, &mut end, &mut e5, &mut e3).unwrap();
        let mut rc = vec![0.0; 7 * n];
        dop853_dense_prepare(&mut f, t, h, y, &end, &mut k, &mut rc).unwrap();
        let mut out = vec![0.0; n];
        for theta in [0.0, f64::midpoint(v[29], 1.0), 1.0] {
            let at = t + theta * h;
            dop853_dense_eval(t, h, y, &rc, at, &mut out);
            for i in 0..n {
                near(out[i], y[i] + (at - t) * slopes[i], 128.0 * f64::EPSILON);
                near(end[i], y[i] + h * slopes[i], 128.0 * f64::EPSILON);
            }
        }
    });
}

// Tolerance source: docs/methods/dop853_solve.md#dop853_solve_dense: output at
// t0 is the input state and the final state is that of dop853_solve. These are
// exact identities for stored states, including repeats and backward runs. The dense
// polynomial evaluated at its right endpoint adds/subtracts its coefficients;
// 16 epsilon (PLAN.md D12) covers that final floating-point evaluation.
#[test]
fn dop853_solve_dense_endpoints_equal_the_plain_solver() {
    law(0x00D0_8533, |v, n, _| {
        let initial = v[..n].to_vec();
        let rates: Vec<f64> = v[8..8 + n].iter().map(|x| 0.25 + x.abs()).collect();
        let t0 = v[30];
        let span = if v[31] < 0.0 { -0.5 } else { 0.5 };
        let end = t0 + span;
        let mut times: Vec<f64> = (0..n)
            .map(|i| t0 + span * (v[16 + i] + 1.0) / 2.0)
            .collect();
        times.sort_by(|a, b| {
            if span > 0.0 {
                a.total_cmp(b)
            } else {
                b.total_cmp(a)
            }
        });
        times.insert(0, t0);
        times.insert(0, t0);
        times.extend([end, end]);
        let f = |_: f64, y: &[f64], dy: &mut [f64]| {
            for ((d, y), rate) in dy.iter_mut().zip(y).zip(&rates) {
                *d = -rate * y;
            }
        };
        let mut options = Options::default();
        (options.rtol, options.atol) = (1e-9, 1e-12);
        let (mut plain, mut dense) = (initial.clone(), initial.clone());
        let mut work = vec![0.0; dop853_work_len(n)];
        dop853_solve(f, t0, end, &mut plain, &options, &mut work).unwrap();
        let mut out = vec![0.0; n * times.len()];
        dop853_solve_dense(f, t0, &mut dense, &times, &mut out, &options, &mut work).unwrap();
        assert_eq!(
            plain, dense,
            "dense preparation must preserve the trajectory"
        );
        for (j, time) in times.iter().enumerate() {
            if time.to_bits() == t0.to_bits() {
                assert_eq!(&out[j * n..(j + 1) * n], initial);
            }
            if time.to_bits() == end.to_bits() {
                for i in 0..n {
                    near(
                        out[j * n + i],
                        plain[i],
                        16.0 * f64::EPSILON * plain[i].abs().max(1.0),
                    );
                }
            }
        }
    });
}

// Tolerance source: docs/methods/radau5.md#radau5_interp: interpolation is a cubic
// through 0 and the three tableau nodes. There is no truncation error for cubics.
// PLAN.md D12 uses epsilon for algebraic evaluation; 128 epsilon covers three
// bounded Lagrange weights and Horner evaluation for |coefficients| <= 1, theta in [0,1].
#[test]
fn radau5_collocation_interpolation_reproduces_cubics() {
    law(0x00AD_A051, |v, n, _| {
        let (nodes, _) = radau5_tableau::<f64>();
        let theta = f64::midpoint(v[31], 1.0);
        let y0 = v[..n].to_vec();
        let mut z = vec![0.0; 3 * n];
        for (j, node) in nodes.iter().enumerate() {
            for i in 0..n {
                z[j * n + i] = polynomial(&[0.0, v[8 + i], v[16 + i], v[24 + i]], *node);
            }
        }
        let mut out = vec![0.0; n];
        for at in [0.0, theta, nodes[0], nodes[1], 1.0] {
            radau5_interp(at, &y0, &z, &mut out).unwrap();
            for i in 0..n {
                let want = polynomial(&[y0[i], v[8 + i], v[16 + i], v[24 + i]], at);
                near(out[i], want, 128.0 * f64::EPSILON);
            }
        }
    });
}

// Tolerance source: spec/rosenbrock23.yaml, the order-2 step formula and PLAN.md
// D12's epsilon bound for a single step. For y' = a + b t the method integrates
// the quadratic solution exactly; 64 epsilon covers the three stages with W = I.
#[test]
fn rosenbrock23_step_is_exact_for_time_affine_forcing() {
    law(0x0002_05E1, |v, n, _| {
        let y = &v[..n];
        let a = &v[8..8 + n];
        let b = &v[16..16 + n];
        let t = v[30];
        let h = v[31];
        let mut f = |time: f64, _: &[f64], dy: &mut [f64]| {
            for i in 0..n {
                dy[i] = a[i] + b[i] * time;
            }
        };
        let mut jac = |_: f64, _: &[f64], j: &mut [f64], jt: &mut [f64]| {
            j.fill(0.0);
            jt.copy_from_slice(b);
        };
        let mut out = vec![0.0; 2 * n];
        rosenbrock23_step(
            &mut f,
            &mut jac,
            t,
            h,
            y,
            &mut out,
            &mut vec![0.0; rosenbrock23_work_len(n)],
            &mut vec![0; n],
        )
        .unwrap();
        for i in 0..n {
            near(
                out[i],
                y[i] + h * (a[i] + b[i] * (t + h / 2.0)),
                64.0 * f64::EPSILON,
            );
            near(out[n + i], 0.0, 64.0 * f64::EPSILON);
        }
    });
}

/// Keep the fixture replay route available as required for repository test modules.
#[test]
fn replay_error_norm() {
    let report = common::replay::<f64, _>("error_norm", "-", |c| {
        let v = c.list::<f64>();
        if v.len() != 6 {
            return Err(Error::InvalidInput {
                name: "extra",
                reason: "six values required",
            });
        }
        let options = c.options::<f64>();
        Ok(common::Outcome {
            values: vec![ricemath_ode::error_norm(
                &v[..2],
                &v[2..4],
                &v[4..6],
                options.atol,
                options.rtol,
            )],
            steps: None,
        })
    });
    assert!(report.rows > 0);
}
