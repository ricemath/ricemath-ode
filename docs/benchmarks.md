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

Median of five runs of the command (each run is the best of five inner runs). The scalar loop column is the
same program as before. The last column is the batch after the repair: it runs the scalar kernel.
Before the repair, the SIMD column was 110 to 160 ns/element for `error_norm_batch` and 300 to 370
ns/element for `hermite_batch` (median of three runs at 1000 elements: 148.42 and 344.63; the
loop was 21.21 and 21.80).

| function | elements | scalar loop (ns/element) | batch, scalar kernel (ns/element) | batch, SIMD kernel (ns/element) |
| --- | ---: | ---: | ---: | ---: |
| error_norm_batch | 64 | 16.92 | 18.40 | 19.52 |
| error_norm_batch | 1000 | 20.54 | 19.01 | 16.37 |
| error_norm_batch | 100000 | 18.60 | 15.98 | 18.06 |
| hermite_batch | 64 | 21.89 | 20.54 | 17.44 |
| hermite_batch | 1000 | 23.47 | 21.02 | 20.78 |
| hermite_batch | 100000 | 25.44 | 23.43 | 23.92 |

## Finding

Cause (found by timing, with no disassembly of the loop): each batch lane reads its data through
slices of slices (`&[&[T]]`). The old kernel gathered each lane into an array of 8, ran one small
function with one intrinsic for each operator (`Add`, `Mul`, and so on, without
`#[target_feature(enable = "avx2")]`, so each operation was a call that passed the vector through
memory), and scattered the result. The arithmetic of one element is small, so the gather, the call
and the scatter cost more than the wide registers save (causes a and c). The kernel must also keep the
scalar operation order: no fused multiply-add and no reordered sum.

The repair, after the two tries allowed for a kernel: no kernel keeps an AVX2 or NEON path. Both batch
functions use the scalar kernel on every processor, so `simd` is never slower than the plain batch.
The two columns of the batch now run the same code; their differences are noise. `batch_kernel()` still
names the processor kernel that was detected, and the public functions and the feature stay.
Results have the same bits in all three columns.
