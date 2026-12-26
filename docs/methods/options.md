# Methods: `options`

Generated sections are written by hand from the code of `src/options.rs`; the form is in `docs/bibliography/README.md`.

## Options::validate

**What it calculates.** Checks the tolerances and limits of an `Options` value.

**Definition.** The checks, in this order; the first that fails gives `InvalidInput` with the name of the field.
```text
rtol finite and >= 0;  atol finite and >= 0;  rtol + atol > 0
first_step finite and >= 0;  max_step not NaN and > 0;  max_steps >= 1
```

**Steps in the code.** Six `if` tests in the order above; no value is changed.

**Range and errors.** `InvalidInput { name, .. }` with `name` one of `rtol`, `atol` (also for a sum of 0), `first_step`, `max_step`, `max_steps`. An infinite `max_step` is valid.
