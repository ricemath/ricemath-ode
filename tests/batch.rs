//! Batch lanes preserve scalar bits, including chunk tails and non-finite inputs.
mod common;
use common::{Case, Outcome};
use ricemath_ode::{
    Accepted, BatchError, Float, batch_kernel, error_norm, error_norm_batch, hermite, hermite_batch,
};

fn hermite_row<T: Float>(c: &Case) -> Outcome<T> {
    let v = c.list::<T>();
    let step = Accepted {
        t0: c.t0(),
        t1: c.t1(),
        y0: &v[0..1],
        y1: &v[1..2],
        f0: &v[2..3],
        f1: &v[3..4],
    };
    for n in [0, 1, 63, 64, 65, 200] {
        let steps: Vec<_> = (0..n).map(|_| Accepted { ..step }).collect();
        let mut outputs = vec![[T::ZERO]; n];
        let mut refs: Vec<_> = outputs.iter_mut().map(<[T; 1]>::as_mut_slice).collect();
        hermite_batch(&steps, &vec![v[4]; n], &mut refs).unwrap();
        let mut scalar = [T::ZERO];
        hermite(&step, v[4], &mut scalar);
        for out in outputs {
            assert_eq!(out[0].to_f64().to_bits(), scalar[0].to_f64().to_bits());
        }
    }
    let mut out = [T::ZERO];
    hermite_batch(&[step], &[v[4]], &mut [&mut out]).unwrap();
    Outcome {
        values: out.to_vec(),
        steps: None,
    }
}
fn norm_row<T: Float>(c: &Case) -> Outcome<T> {
    let v = c.list::<T>();
    let o = c.options::<T>();
    let expected = error_norm(&v[0..2], &v[2..4], &v[4..6], o.atol, o.rtol);
    for n in [0, 1, 63, 64, 65, 200] {
        let mut out = vec![T::ZERO; n];
        error_norm_batch(
            &vec![&v[0..2]; n],
            &vec![&v[2..4]; n],
            &vec![&v[4..6]; n],
            &vec![o.atol; n],
            &vec![o.rtol; n],
            &mut out,
        )
        .unwrap();
        for value in out {
            assert_eq!(value.to_f64().to_bits(), expected.to_f64().to_bits());
        }
    }
    Outcome {
        values: vec![expected],
        steps: None,
    }
}
#[test]
fn fixture_lanes() {
    assert_eq!(batch_kernel(), "scalar");
    common::replay::<f64, _>("hermite", "-", |c| Ok(hermite_row(c)));
    common::replay::<f32, _>("hermite", "-", |c| Ok(hermite_row(c)));
    common::replay::<f64, _>("error_norm", "-", |c| Ok(norm_row(c)));
    common::replay::<f32, _>("error_norm", "-", |c| Ok(norm_row(c)));
}

macro_rules! exceptional {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            for bad in [<$t>::NAN, <$t>::INFINITY, 0.0] {
                let values = [1.0, bad, 2.0];
                let slices: Vec<_> = values.iter().map(core::slice::from_ref).collect();
                let mut out = [0.0; 3];
                error_norm_batch(
                    &slices,
                    &slices,
                    &slices,
                    &[0.0; 3],
                    &[1.0, 0.0, 1.0],
                    &mut out,
                )
                .unwrap();
                for i in 0..3 {
                    assert_eq!(
                        out[i].to_bits(),
                        error_norm(slices[i], slices[i], slices[i], 0.0, [1.0, 0.0, 1.0][i])
                            .to_bits()
                    );
                }
                let steps: Vec<_> = values
                    .iter()
                    .map(|x| Accepted {
                        t0: 0.0,
                        t1: *x,
                        y0: &[1.0],
                        y1: &[2.0],
                        f0: &[0.0],
                        f1: &[1.0],
                    })
                    .collect();
                let mut actual = [[0.0]; 3];
                let mut refs: Vec<_> = actual.iter_mut().map(|x| x.as_mut_slice()).collect();
                hermite_batch(&steps, &[0.5; 3], &mut refs).unwrap();
                for i in 0..3 {
                    let mut expected = [0.0];
                    hermite(&steps[i], 0.5, &mut expected);
                    assert_eq!(actual[i][0].to_bits(), expected[0].to_bits());
                }
            }
        }
    };
}
exceptional!(exceptional_f64, f64);
exceptional!(exceptional_f32, f32);

#[test]
fn lengths_write_nothing() {
    let a: &[f64] = &[1.0];
    for slot in 0..5 {
        for length in [0, 2] {
            let mut args = core::array::from_fn::<_, 3, _>(|_| vec![a]);
            let mut atol = vec![1.0];
            let mut rtol = vec![1.0];
            let mut out = vec![42.0];
            match slot {
                0..=1 => args[slot + 1] = vec![a; length],
                2 => atol.resize(length, 1.0),
                3 => rtol.resize(length, 1.0),
                _ => out.resize(length, 42.0),
            }
            let result = error_norm_batch(&args[0], &args[1], &args[2], &atol, &rtol, &mut out);
            assert_eq!(
                result,
                Err(BatchError {
                    name: ["y0", "y1", "atol", "rtol", "out"][slot],
                    expected: 1,
                    found: length
                })
            );
            assert!(out.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
        }
    }
    let step = Accepted {
        t0: 0.0,
        t1: 1.0,
        y0: a,
        y1: a,
        f0: a,
        f1: a,
    };
    for slot in 0..2 {
        for length in [0, 2] {
            let mut first = [42.0_f64];
            let mut second = [42.0_f64];
            let mut out = vec![first.as_mut_slice(), second.as_mut_slice()];
            out.truncate(if slot == 0 { 1 } else { length });
            let times = vec![0.0; if slot == 0 { length } else { 1 }];
            assert_eq!(
                hermite_batch(&[step], &times, &mut out),
                Err(BatchError {
                    name: ["t", "out"][slot],
                    expected: 1,
                    found: length
                })
            );
            assert_eq!(first[0].to_bits(), 42.0_f64.to_bits());
            assert_eq!(second[0].to_bits(), 42.0_f64.to_bits());
        }
    }
}
