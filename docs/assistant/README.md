# Assistant function catalogue

`functions.json` describes the 23 base functions exported by `pyrmathode`.
Each `_f32` form is listed under its base function. `questions.tsv` exercises the
same weighted word search as the assistant checker, with 32 questions across all groups.

The inputs, units and examples follow `python/README.md`, the function descriptions
in `docs/pages/functions.md`, and the corresponding `spec/` files. Units are
symbolic because callers choose consistent matrix, state and time units. `1` means
a dimensionless value or count. Spreadsheet aliases follow `excel/src/functions.ts`.
Factors mix matrix entries and dimensionless
multipliers, as described in `docs/methods/linalg.md`.

`source` names the key already recorded in `docs/bibliography/functions.toml`.
`definition` identifies the storage sizes and matrix norm; `derivation` identifies
the determinant, transpose solve and the locally described finite difference
quotient in `docs/methods/rosenbrock23.md`. A source key does not claim its text was
read: the bibliography's `read` values and missing-citation register remain authoritative.

An example's arguments are fresh inputs, including already factored matrices when
the function requires them. Linear callback objects contain `matrix`, meaning
`f(t, y) = matrix * y`; the Jacobian callback writes that matrix and zero time
derivatives. Options are objects of their documented fields. The solver examples
use a finite maximum step of one time unit. Other arguments follow the page examples.
For an in-place function, the result object contains the named public output lists;
for a solver it also contains the returned statistics record. Scratch arrays are
not reported as answers. Scalar-returning functions store their scalar result.

Regenerate both byte-identical catalogues with:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathode --write
```

Run the checker with no option to verify every example and question, or with
`--self-test` to prove missing entries, wrong results and missed searches are rejected.
The wheel test reads the installed file through `importlib.resources.files` and
compares it with the documentation. No solver API changes are needed.

Non-finite float fields in returned records use strings (`"inf"`, `"-inf"`, `"nan"`) so
the generated catalogue remains valid JSON.
