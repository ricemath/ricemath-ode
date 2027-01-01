# Excel XLL add-in

This private add-in supports 64-bit Excel for Windows desktop. Read the
[XLL guide](../docs/excel-xll.md) for installation, all registered functions,
argument units, error handling and a checked worksheet example.

The following functions expose C API metadata and numeric helpers:

| Worksheet function | Result |
| --- | --- |
| `ODE.DOP853_WORK_LEN(n)` | DOP853 workspace element count. |
| `ODE.RADAU5_WORK_LEN(n)` | Radau IIA 5 workspace element count. |
| `ODE.RADAU5_FD_WORK_LEN(n)` | Finite-difference Radau IIA 5 workspace element count. |
| `ODE.METHOD_STAGES(method)` | Stage count for C method IDs 0 through 10. |
| `ODE.RADAU5_TABLEAU()` | Horizontal array: three nodes followed by nine row-major coefficients. |
| `ODE.VALIDATE_OPTIONS(rtol,atol,first_step,max_step,max_steps)` | Zero for valid scalar options; a worksheet error otherwise. |
| `ODE.VERSION()` | Linked core library version as Excel text. |

Counts are dimensionless integers from 0 through 16777216. Validation requires
finite nonnegative tolerances with a positive sum, a finite nonnegative initial
step, a finite positive maximum step, and an integer step limit from 1 through
16777216. Step sizes have time units; absolute tolerance has state units.

A worksheet cell cannot pass a native function pointer. The callback APIs are
therefore excluded with individual reasons in
[Language coverage](../docs/language-coverage.md). Use the C API for those calls.

The C harness in `tests/harness.c` checks registrations and documentation,
replays generated data through the XLL, and checks invalid inputs. Its
`language_gaps_2.h` checks the seven functions above. Build and Wine commands are
in the XLL guide; the repository gate includes these checks.
