# C library

The C API uses caller-owned arrays and buffers and returns status codes. See the C user page in `docs/c-api.md` for installation, function declarations and examples.

## Number types

`double` is f64 (about 15 decimal digits). `float` is f32 (about 7 decimal digits). The `_f32` functions take and return `float`, including their arrays, callbacks and options. They use the native f32 method. For example, this matrix norm is 6 in both forms:

```c
#include <ricemath_ode.h>
#include <stdio.h>
int main(void) {
    double a[] = {1.0, -2.0, 3.0, 4.0}, wide;
    float b[] = {1.0f, -2.0f, 3.0f, 4.0f}, single;
    if (rm_ode_matrix_norm1(a, 4, 2, &wide, NULL) != 0) return 1;
    if (rm_ode_matrix_norm1_f32(b, 4, 2, &single, NULL) != 0) return 1;
    printf("double %.0f; float %.0f\n", wide, (double)single);
    return 0;
}
```

Output:

```text
double 6; float 6
```

Check a value before changing it to `float`: a value above `FLT_MAX` does not fit. The C functions take values already in their declared type. They cannot recover digits lost by a conversion at the call site.

The shared index in `docs/number-forms.tsv` disables every ratio and integer form for this release. There are no `_ratio` or `_i64` C functions and no ratio result or denominator to pass. All functions therefore lack these forms. The reasons are recorded by function in the generated `docs/c-number-forms.tsv`; they include mutable arrays, callbacks and solver structures that the current exact-number interface cannot carry. No allocation is added to supply a missing form. When the index enables a form, the coverage check requires its C export before it can pass.

C silently changes an `int64_t` to `double`, including integers above 2^53. For example, 9007199254740993 cannot be held exactly by `double`. Until the index enables `_i64`, check that conversion in the calling program. An `int32_t` fits exactly in `double`. Integer and ratio examples cannot be called in this release because these forms are disabled.

The indexed `error_norm_batch` and `hermite_batch` functions have no C forms: their inputs are slices of slices or lists of accepted steps. The current C binding has no caller buffer API for these inputs. The other indexed f32 forms are present. Existing native solver forms remain available even where the index marks automatic generation as unavailable.
