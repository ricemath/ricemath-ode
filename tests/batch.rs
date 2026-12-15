//! Given scalar fixture rows, batches preserve every lane and reject lengths before writes.
mod common;
use common::{Case, Outcome};
use ricemath_ode::{
    Accepted, Float, batch_kernel, error_norm, error_norm_batch, hermite, hermite_batch,
};
trait Lane: Float {
    fn bits(self) -> u64;
}
impl Lane for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Lane for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}
fn fixture<T: Lane>(c: &Case) -> Outcome<T> {
    let v = c.list::<T>();
    let o = c.options::<T>();
    let norm = c.function == "error_norm";
    let s = accepted(&v, c.t0(), c.t1());
    let mut expected = [T::ZERO];
    if norm {
        expected[0] = error_norm(&v[0..2], &v[2..4], &v[4..6], o.atol, o.rtol);
    } else {
        hermite(&s, v[4], &mut expected);
    }
    for n in [0, 1, 63, 64, 65, 200] {
        let mut values = vec![T::ZERO; n];
        if norm {
            let (e, a, b) = (vec![&v[0..2]; n], vec![&v[2..4]; n], vec![&v[4..6]; n]);
            error_norm_batch(&e, &a, &b, &vec![o.atol; n], &vec![o.rtol; n], &mut values).unwrap();
        } else {
            let steps: Vec<_> = (0..n).map(|_| Accepted { ..s }).collect();
            let mut out: Vec<_> = values.chunks_mut(1).collect();
            hermite_batch(&steps, &vec![v[4]; n], &mut out).unwrap();
        }
        assert!(values.iter().all(|x| x.bits() == expected[0].bits()));
    }
    Outcome {
        values: expected.to_vec(),
        steps: None,
    }
}
#[test]
fn fixture_lanes_both_precisions() {
    #[cfg(not(any(
        all(feature = "simd", feature = "std", target_arch = "x86_64"),
        all(feature = "simd", target_arch = "aarch64")
    )))]
    let expected = "scalar";
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let mut expected = "scalar";
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        expected = "avx2";
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let expected = "neon";
    assert_eq!(batch_kernel(), expected);
    for (name, count) in [("error_norm", 23), ("hermite", 30)] {
        for rows in [
            common::replay::<f64, _>(name, "-", |c| Ok(fixture(c))).rows,
            common::replay::<f32, _>(name, "-", |c| Ok(fixture(c))).rows,
        ] {
            assert_eq!(rows, count);
        }
    }
}
fn special<T: Lane>() {
    for bad in [T::NAN, T::INFINITY, T::ZERO] {
        let mut t: [_; 65] =
            core::array::from_fn(|i| T::from_u32(u32::try_from(i).unwrap()) / T::from_u32(64));
        t[63] = bad;
        let v = [T::ONE, T::TWO, T::ONE, T::ZERO];
        let s = accepted(&v, T::ZERO, T::ONE);
        let mut steps: Vec<_> = (0..65).map(|_| Accepted { ..s }).collect();
        if bad == T::ZERO {
            steps[63].t1 = T::ZERO;
        }
        let mut values = [[T::TWO; 3]; 65];
        let mut out: Vec<_> = values.iter_mut().map(<[_; 3]>::as_mut_slice).collect();
        hermite_batch(&steps, &t, &mut out).unwrap();
        for ((step, time), got) in steps.iter().zip(t).zip(values) {
            let mut expected = [T::TWO; 3];
            hermite(step, time, &mut expected);
            assert_eq!(got.map(Lane::bits), expected.map(Lane::bits));
        }
        let mut err: [[T; 2]; 65] =
            core::array::from_fn(|i| [T::from_u32(u32::try_from(i).unwrap()), -T::ZERO]);
        err[62][0] = bad;
        let e: Vec<_> = err.iter().enumerate().map(|(i, a)| &a[..i % 3]).collect();
        let state = [T::ONE, T::TWO];
        let states: [&[T]; 65] = core::array::from_fn(|i| &state[..(i + 2) % 3]);
        let mut atol = [T::ONE; 65];
        if bad == T::ZERO {
            atol[62] = T::ZERO;
        }
        let mut got = [T::ZERO; 65];
        error_norm_batch(&e, &states, &states, &atol, &[T::ZERO; 65], &mut got).unwrap();
        for i in 0..65 {
            assert_eq!(
                got[i].bits(),
                error_norm(e[i], states[i], states[i], atol[i], T::ZERO).bits()
            );
        }
    }
    let mut out = [T::ONE];
    error_norm_batch(&[&[]], &[&[]], &[&[]], &[T::ZERO], &[T::ZERO], &mut out).unwrap();
    assert_eq!(out[0].bits(), T::ZERO.bits());
    varied::<T>();
}
fn varied<T: Lane>() {
    // Distinct, ragged lanes exercise gathers, component sums, and scalar tails.
    let data: [[T; 4]; 17] = core::array::from_fn(|i| {
        [
            -T::ZERO,
            T::MIN_POSITIVE * T::EPSILON,
            T::from_u32(u32::try_from(i).unwrap()) / T::from_f64(-3.0),
            T::TWO,
        ]
    });
    let states: Vec<_> = data.iter().enumerate().map(|(i, v)| &v[..i % 5]).collect();
    let errors: Vec<_> = data.iter().map(<[_; 4]>::as_slice).collect();
    let mut norms = [T::ZERO; 17];
    let tol = &[T::ONE; 17];
    error_norm_batch(&errors, &states, &errors, tol, tol, &mut norms).unwrap();
    for i in 0..17 {
        assert_eq!(
            norms[i].bits(),
            error_norm(errors[i], states[i], errors[i], T::ONE, T::ONE).bits()
        );
    }
    let steps: Vec<_> = data
        .iter()
        .enumerate()
        .map(|(i, v)| Accepted {
            t0: T::ZERO,
            t1: T::from_u32(u32::try_from(i + 1).unwrap()),
            y0: v,
            y1: &v[..i % 5],
            f0: &v[..(i + 2) % 5],
            f1: v,
        })
        .collect();
    let mut values = [[T::TWO; 5]; 17];
    let mut outputs: Vec<_> = values.iter_mut().map(<[_; 5]>::as_mut_slice).collect();
    hermite_batch(&steps, &[T::HALF; 17], &mut outputs).unwrap();
    for (s, got) in steps.iter().zip(values) {
        let mut expected = [T::TWO; 5];
        hermite(s, T::HALF, &mut expected);
        assert_eq!(got.map(Lane::bits), expected.map(Lane::bits));
    }
}
#[test]
fn isolated_special_lanes() {
    special::<f64>();
    special::<f32>();
}
#[test]
fn all_length_errors_write_nothing() {
    for field in ["y0", "y1", "atol", "rtol", "out"] {
        for n in [0, 2] {
            let s = [&[1.0][..]];
            let other = vec![&[1.0][..]; n];
            let tolerances = vec![1.0; n];
            let mut out = vec![7.0; if field == "out" { n } else { 1 }];
            let error = error_norm_batch(
                &s,
                if field == "y0" { &other } else { &s },
                if field == "y1" { &other } else { &s },
                if field == "atol" { &tolerances } else { &[1.0] },
                if field == "rtol" { &tolerances } else { &[1.0] },
                &mut out,
            );
            let error = error.unwrap_err();
            assert_eq!((error.name, error.expected, error.found), (field, 1, n));
            assert_eq!(out, vec![7.0; out.len()]);
        }
    }
    let s = accepted(&[1.0, 2.0, 0.0, 0.0], 0.0, 1.0);
    for field in ["t", "out"] {
        for n in [0, 2] {
            let mut values = vec![[7.0]; if field == "out" { n } else { 1 }];
            let mut out: Vec<_> = values.iter_mut().map(<[f64; 1]>::as_mut_slice).collect();
            let times = vec![0.5; if field == "t" { n } else { 1 }];
            let error = hermite_batch(&[s], &times, &mut out).unwrap_err();
            assert_eq!((error.name, error.expected, error.found), (field, 1, n));
            assert!(values.iter().all(|a| a[0].to_bits() == 7.0_f64.to_bits()));
        }
    }
}
fn accepted<T: Float>(v: &[T], t0: T, t1: T) -> Accepted<'_, T> {
    Accepted {
        t0,
        t1,
        y0: &v[0..1],
        y1: &v[1..2],
        f0: &v[2..3],
        f1: &v[3..4],
    }
}

#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn forced_scalar_fixture_lanes() {
    ricemath_ode::batch::FORCE_SCALAR_FOR_TESTS(true);
    assert_eq!(batch_kernel(), "scalar");
    for name in ["error_norm", "hermite"] {
        common::replay::<f64, _>(name, "-", |c| Ok(fixture(c)));
        common::replay::<f32, _>(name, "-", |c| Ok(fixture(c)));
    }
    isolated_special_lanes();
    all_length_errors_write_nothing();
    ricemath_ode::batch::FORCE_SCALAR_FOR_TESTS(false);
}

// Given ARM64, when SIMD runs, then both precisions retain scalar bits, including tails.
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
#[test]
fn neon_scalar_bits_and_tails() {
    assert_eq!(batch_kernel(), "neon");
    varied::<f64>();
    varied::<f32>();
    special::<f64>();
    special::<f32>();
    for name in ["error_norm", "hermite"] {
        common::replay::<f64, _>(name, "-", |c| Ok(fixture(c)));
        common::replay::<f32, _>(name, "-", |c| Ok(fixture(c)));
    }
}
