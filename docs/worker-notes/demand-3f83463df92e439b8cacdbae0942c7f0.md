Plan: measure simd vs loop; likely the per-op call cost (cause a/b/c). Try a direct kernel for hermite/error_norm if time; else make batch use scalar kernel (rule 3) and document.
