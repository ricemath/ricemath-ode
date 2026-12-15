//! Given scalar fixture rows, batches preserve every lane and reject lengths before writes.
mod common;

use common::{Case, Outcome};
use ricemath_ode::{
    Accepted, BatchError, Float, batch_kernel, error_norm, error_norm_batch, hermite, hermite_batch,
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

fn norms<T: Lane>(c: &Case) -> Outcome<T> {
    let v = c.list::<T>();
    let o = c.options::<T>();
    let expected = error_norm(&v[0..2], &v[2..4], &v[4..6], o.atol, o.rtol);
    for n in [0, 1, 63, 64, 65, 200] {
        let (e, a, b) = (vec![&v[0..2]; n], vec![&v[2..4]; n], vec![&v[4..6]; n]);
        let mut out = vec![T::ZERO; n];
        error_norm_batch(&e, &a, &b, &vec![o.atol; n], &vec![o.rtol; n], &mut out).unwrap();
        assert!(out.iter().all(|x| x.bits() == expected.bits()));
    }
    Outcome {
        values: vec![expected],
        steps: None,
    }
}

fn cubics<T: Lane>(c: &Case) -> Outcome<T> {
    let v = c.list::<T>();
    let s = Accepted {
        t0: c.t0(),
        t1: c.t1(),
        y0: &v[0..1],
        y1: &v[1..2],
        f0: &v[2..3],
        f1: &v[3..4],
    };
    let mut expected = [T::ZERO];
    hermite(&s, v[4], &mut expected);
    for n in [0, 1, 63, 64, 65, 200] {
        let steps: Vec<_> = (0..n).map(|_| Accepted { ..s }).collect();
        let mut values = vec![[T::ZERO]; n];
        let mut out: Vec<_> = values.iter_mut().map(<[_; 1]>::as_mut_slice).collect();
        hermite_batch(&steps, &vec![v[4]; n], &mut out).unwrap();
        assert!(values.iter().all(|x| x[0].bits() == expected[0].bits()));
    }
    Outcome {
        values: expected.to_vec(),
        steps: None,
    }
}

#[test]
fn fixture_lanes_both_precisions() {
    assert_eq!(batch_kernel(), "scalar");
    assert_eq!(
        common::replay::<f64, _>("error_norm", "-", |c| Ok(norms(c))).rows,
        23
    );
    assert_eq!(
        common::replay::<f32, _>("error_norm", "-", |c| Ok(norms(c))).rows,
        23
    );
    assert_eq!(
        common::replay::<f64, _>("hermite", "-", |c| Ok(cubics(c))).rows,
        30
    );
    assert_eq!(
        common::replay::<f32, _>("hermite", "-", |c| Ok(cubics(c))).rows,
        30
    );
}

fn special<T: Lane>() {
    for bad in [T::from_f64(f64::NAN), T::from_f64(f64::INFINITY), T::ZERO] {
        let mut t = [T::HALF; 65];
        t[63] = bad;
        let s = Accepted {
            t0: T::ZERO,
            t1: T::ONE,
            y0: &[T::ONE, -T::ZERO],
            y1: &[T::TWO],
            f0: &[T::ONE],
            f1: &[T::ZERO],
        };
        let steps: Vec<_> = (0..65)
            .map(|i| Accepted {
                t1: if i == 63 && bad == T::ZERO {
                    T::ZERO
                } else {
                    T::ONE
                },
                ..s
            })
            .collect();
        let mut values = [[T::TWO; 3]; 65];
        let mut out: Vec<_> = values.iter_mut().map(<[_; 3]>::as_mut_slice).collect();
        hermite_batch(&steps, &t, &mut out).unwrap();
        for ((step, time), got) in steps.iter().zip(t).zip(values) {
            let mut expected = [T::TWO; 3];
            hermite(step, time, &mut expected);
            assert_eq!(got.map(Lane::bits), expected.map(Lane::bits));
        }
        let mut err = [[T::ONE, -T::ZERO]; 65];
        err[63][0] = bad;
        let e: Vec<_> = err.iter().map(<[_; 2]>::as_slice).collect();
        let state = [T::ONE, T::TWO];
        let states = [&state[..]; 65];
        let mut atol = [T::ONE; 65];
        if bad == T::ZERO {
            atol[63] = T::ZERO;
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
            assert_eq!(
                error,
                Err(BatchError {
                    name: field,
                    expected: 1,
                    found: n
                })
            );
            assert_eq!(out, vec![7.0; out.len()]);
        }
    }
    let s = Accepted {
        t0: 0.0,
        t1: 1.0,
        y0: &[1.0],
        y1: &[2.0],
        f0: &[0.0],
        f1: &[0.0],
    };
    for field in ["t", "out"] {
        for n in [0, 2] {
            let mut values = vec![[7.0]; if field == "out" { n } else { 1 }];
            let mut out: Vec<_> = values.iter_mut().map(<[f64; 1]>::as_mut_slice).collect();
            let times = vec![0.5; if field == "t" { n } else { 1 }];
            assert_eq!(
                hermite_batch(&[s], &times, &mut out),
                Err(BatchError {
                    name: field,
                    expected: 1,
                    found: n
                })
            );
            assert!(values.iter().all(|a| a[0].to_bits() == 7.0_f64.to_bits()));
        }
    }
}
