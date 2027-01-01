# Ada ODE functions

The native generic packages accept `Float` or `Long_Float`, return errors as
values, and need GNAT Ada 2022. See the [Ada guide](../docs/ada.md) for those
packages and their examples.

`Ricemath_Ode.C_Api` is an optional double-precision binding to the existing C
library. It supplies the following functions, with the C argument order and
Ada names. Each function returns `Status`: `Ok` (zero) means success.

| Function | Purpose |
| --- | --- |
| `Bdf_Band` | Adaptive BDF with a banded Jacobian. |
| `Bdf_Fd` | Adaptive BDF with an estimated Jacobian. |
| `Bdf_Observe` | Adaptive BDF with a callback for each accepted step. |
| `Dae_Band` | Implicit equations with a banded combined Jacobian. |
| `Dae_Consistent_Start` | Repair initial states and rates using a Jacobian. |
| `Dae_Consistent_Start_Fd` | Repair initial states and rates without a Jacobian. |
| `Dae_Differential` | Test errors only for differential variables. |
| `Dae_Fd` | Implicit equations with an estimated combined Jacobian. |
| `Dae_Observe` | Implicit equations with an accepted-step callback. |
| `Dop853_Error_Norm` | Combine the two DOP853 error estimates. |
| `Dop853_Solve` | Adaptive DOP853 integration. |
| `Dop853_Solve_Dense` | DOP853 output at caller-selected times. |
| `Dop853_Solve_Event` | Stop at the first event crossing. |
| `Dop853_Work_Len` | Required DOP853 scalar work entries. |
| `Method_Stages` | Stage count for a C method code. |
| `Radau5_Fd` | Adaptive Radau IIA with an estimated Jacobian. |
| `Radau5_Mass` | Radau IIA with a constant mass matrix. |
| `Radau5_Mass_Fd` | Constant mass matrix and estimated Jacobian. |
| `Radau5_Observe` | Radau IIA with an accepted-step callback. |
| `Radau5_Tableau` | The three nodes and nine row-major coefficients. |
| `Rosenbrock23_Fd` | Adaptive Rosenbrock with an estimated Jacobian. |

## Link and call

Build the C library before linking a program that uses `C_Api`:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-ode-capi
gprbuild -P your_program.gpr -largs path/to/libricemath_ode_capi.a -ldl -lpthread -lm
```

The existing native generic packages have no C library dependency. The Ada test
project links the release archive to exercise the optional binding as well.

Use `Scalar` (`Interfaces.C.double`), `Count` (`Interfaces.C.size_t`), `Vector`,
`Pivots`, `Mask`, `Options`, `Counters`, `Event` and `Detail` from `C_Api`.
The records have C layout. Buffers are passed by `'Address`; lengths count
entries, not bytes. A pointer does not carry an Ada array bound: the caller
must supply enough storage for every buffer, including the outputs.

```ada
with Ricemath_Ode.C_Api;
with System;
procedure Query_Work is
   use Ricemath_Ode.C_Api;
   use type Status;
   Needed : Count := 0;
   Fault : Detail;
   Code : Status;
begin
   Code := Dop853_Work_Len (2, Needed'Address, Fault'Address);
   pragma Assert (Code = Ok);
   --  Allocate Needed scalar entries before calling a DOP853 driver.
   Code := Method_Stages (1, Needed'Address, System.Null_Address);
   pragma Assert (Code = Ok);
end Query_Work;
```

All fallible calls take the address of a caller-owned `Detail` last; null is
allowed for this argument. On failure, inspect `Code`, `Field`, `Reason` and the
presence bits in `Bits` (1 expected count, 2 found count, 4 index, 8 expected
value, 16 found value). Successful outputs are written only on success;
solver states can retain progress after a solver error. Status codes and the
method codes are described in the [C guide](../docs/c-api.md).

Callbacks use `Convention => C` and the declared access-to-subprogram types.
They borrow C-layout arrays for the duration of the call and must not keep
addresses or let an exception escape. `Ctx` is passed unchanged; keep its
storage alive until the call returns. Rates have state/time units and combined
DAE Jacobians are `dF/dy + c*dF/dy'`. Dense Jacobians and mass matrices are
row-major. A band uses column-major storage with leading dimension
`2*kl+ku+1`, entry `(kl+ku+i-j)+j*(2*kl+ku+1)` for zero-based row `i`, column `j`.

BDF and DAE observers receive `(order+1)*n` backward differences at the step
end. Radau observers receive `n` start values and `3*n` stage increments.
They report every accepted step and cannot request early termination.
`Differential` uses bytes 0 (algebraic) and 1 (differential), with `n` entries.
The work sizes are available from the native `Bdf`, `Dae`, `Radau5` and
`Rosenbrock23` packages. BDF, DAE and Rosenbrock need `n` pivot entries;
Radau needs `3*n`. The mass matrix needs `n*n` entries. DOP853 dense output
needs `n*t_out_len` output entries; output times may repeat. The error norm
reads `n` entries from each input. `Radau5_Tableau` requires three node and
nine matrix entries because its C signature has no length arguments.

## Validation

`tests/src/c_api_checks.adb` replays the generated reference data in
`tests/data/` through every binding. It also checks callback counts, repeated
dense times, repaired DAE starts, null detail, invalid methods and null outputs.
The existing AUnit runner includes these checks. Build and run it from the
repository root with the C archive present, as the Ada steps of the gate do.
