# Methods: `batch`

Generated sections are written by hand from the code of `src/batch.rs`; the form is in `docs/bibliography/README.md`.

## batch_kernel


**What it calculates.** The name of the implementation that the batch functions use.

**Definition.** The result is `"avx2"` or `"neon"` when the feature `simd` is on and `simd::available()` is true on the running machine (`"neon"` on aarch64, else `"avx2"`), and `"scalar"` in every other case.

**Steps in the code.** One feature test, one call of `simd::available()`, one target test.

**Range and errors.** None.

