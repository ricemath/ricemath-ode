# Benchmarks of the batch functions

This page shows the time of each batch function. The numbers are measured, not estimated.

## Setup

- Processor family: Intel Broadwell-EP (x86-64-v3, AVX2).
- Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.
- Type: `f64`. Each element has 4 state components.
- Kernel in use for the SIMD column: `avx2`.
- Unit: nanoseconds per element, best of five runs.

## Command

```
cargo bench --features simd --bench batch
```

The program prints the table below. The scalar kernel column forces the scalar kernel.

## Results

| function | elements | scalar loop (ns/element) | batch, scalar kernel (ns/element) | batch, SIMD kernel (ns/element) |
| --- | ---: | ---: | ---: | ---: |
| error_norm_batch | 64 | 20.39 | 23.02 | 122.87 |
| error_norm_batch | 1000 | 19.33 | 18.56 | 110.98 |
| error_norm_batch | 100000 | 12.66 | 19.26 | 123.76 |
| hermite_batch | 64 | 22.52 | 15.65 | 266.83 |
| hermite_batch | 1000 | 12.94 | 18.03 | 315.71 |
| hermite_batch | 100000 | 12.49 | 13.08 | 302.05 |

## Finding

The SIMD kernel is slower than the scalar loop on this processor. It is 5 to 25 times slower.
There is no gain. The kernel keeps the scalar operation order in each lane, with no fused multiply-add
and no reordered sum. The cost of this rule is larger than the gain of the wide registers.
Results have the same bits in all three columns.
Do not turn on `simd` for speed until a kernel is faster than the scalar loop in this table.
