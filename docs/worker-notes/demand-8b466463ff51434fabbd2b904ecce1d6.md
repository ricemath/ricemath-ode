Repair attempt: fix reported Python type errors in the LU condition oracle generator.
Preserve numerical behavior, task scope, and existing fixture data.
Inspect local rules and typing conventions, then run focused Rust tests and the project gate.
The reported errors come from object annotations on callable and numeric inputs; replaced them with Sized, Callable, and dynamic numeric types.
Focused Rust tests pass (2 tests); Ruff passes after typing callable inputs and preserving the dynamic high-precision matrix boundary.
Next: Pyright, exact generator reproducibility, and the full project gate.
Full gate reached GATE GREEN. Refined the estimator signature to preserve the scalar callback return type without changing arithmetic.
Ruff passes; checking Pyright and byte-identical regeneration before final gate verification.
