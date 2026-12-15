//! Times the batch functions: a loop over the scalar function, the scalar batch and the SIMD batch.
//! Run: `cargo bench --features simd --bench batch`. Output is a Markdown table.
use core::hint::black_box;
use ricemath_ode::{Accepted, error_norm, error_norm_batch, hermite, hermite_batch};
use std::io::Write;
use std::time::Instant;

const DIM: usize = 4;
const SIZES: [usize; 3] = [64, 1_000, 100_000];

/// Nanoseconds per element: best of five runs of about 4 million element calls each.
fn time(n: usize, mut run: impl FnMut()) -> f64 {
    let reps = (4_000_000 / n).max(1);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        best = best.min(ns / f64::from(u32::try_from(reps * n).unwrap_or(u32::MAX)));
    }
    best
}

fn data(n: usize) -> Vec<f64> {
    (0..n * DIM)
        .map(|i| 1.0 + f64::from(u8::try_from(i % 17).unwrap_or(0)) * 0.125)
        .collect()
}

fn row(out: &mut impl Write, name: &str, n: usize, cells: [f64; 3]) -> std::io::Result<()> {
    let [a, b, c] = cells;
    writeln!(out, "| {name} | {n} | {a:.2} | {b:.2} | {c:.2} |")
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    writeln!(out, "kernel in use: {}", ricemath_ode::batch_kernel())?;
    writeln!(
        out,
        "| function | elements | scalar loop (ns/element) | batch, scalar kernel (ns/element) | batch, SIMD kernel (ns/element) |"
    )?;
    writeln!(out, "| --- | ---: | ---: | ---: | ---: |")?;
    for n in SIZES {
        let d = data(n);
        let lanes: Vec<&[f64]> = d.chunks(DIM).collect();
        let tol = vec![1e-6; n];
        let mut res = vec![0.0; n];
        let looped = time(n, || {
            for (i, r) in res.iter_mut().enumerate() {
                if let Some(l) = lanes.get(i).zip(tol.get(i)) {
                    *r = error_norm(black_box(l.0), l.0, l.0, *l.1, *l.1);
                }
            }
        });
        let mut batch = || {
            let _ = error_norm_batch(black_box(&lanes), &lanes, &lanes, &tol, &tol, &mut res);
        };
        ricemath_ode::batch::FORCE_SCALAR_FOR_TESTS(true);
        let scalar = time(n, &mut batch);
        ricemath_ode::batch::FORCE_SCALAR_FOR_TESTS(false);
        let simd = time(n, &mut batch);
        row(&mut out, "error_norm_batch", n, [looped, scalar, simd])?;
    }
    for n in SIZES {
        let d = data(n);
        let steps: Vec<Accepted<'_, f64>> = d
            .chunks(DIM)
            .map(|c| Accepted {
                t0: 0.0,
                t1: 1.0,
                y0: c,
                y1: c,
                f0: c,
                f1: c,
            })
            .collect();
        let t = vec![0.3; n];
        let mut store = vec![0.0; n * DIM];
        let looped = time(n, || {
            for ((s, tt), o) in steps.iter().zip(&t).zip(store.chunks_mut(DIM)) {
                hermite(black_box(s), *tt, o);
            }
        });
        let mut batch = || {
            let mut o: Vec<&mut [f64]> = store.chunks_mut(DIM).collect();
            let _ = hermite_batch(black_box(&steps), &t, &mut o);
        };
        ricemath_ode::batch::FORCE_SCALAR_FOR_TESTS(true);
        let scalar = time(n, &mut batch);
        ricemath_ode::batch::FORCE_SCALAR_FOR_TESTS(false);
        let simd = time(n, &mut batch);
        row(&mut out, "hermite_batch", n, [looped, scalar, simd])?;
    }
    Ok(())
}
