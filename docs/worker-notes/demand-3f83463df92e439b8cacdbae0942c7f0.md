Plan: measure simd vs loop; likely the per-op call cost (cause a/b/c). Try a direct kernel for hermite/error_norm if time; else make batch use scalar kernel (rule 3) and document.
- 2026-12-28T01:46:24Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-3f83463df92e439b8cacdbae0942c7f0.md.
- 2026-12-28T01:48:25Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-3f83463df92e439b8cacdbae0942c7f0.md, src/batch.rs, src/batch/vector.rs, src/lib.rs, src/simd/aarch64.rs, src/simd/mod.rs, src/simd/x86_64.rs.
Measured simd 5-15x slower; removed AVX2/NEON kernels (rule 3), docs updated. Tests batch+benchmarks_doc green, clippy simd green.
