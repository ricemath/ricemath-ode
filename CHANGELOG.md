# Changelog

## Unreleased

- Repository seeded (gate with lint standard v1, rules, licences, plan).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, `Options`, `Stats`, `Accepted`,
  `Event`, the `Tableau` type and the Bogacki-Shampine 3(2) pair `BS23`.
- `step` (one step of any explicit tableau), `solve` and `solve_with` (the adaptive driver),
  `error_norm`, `initial_step` and `hermite`, with unit tests and the replay of every fixture row (f64
  and f32).
- Stub modules and specs for the Dormand-Prince 5(4), Fehlberg 4(5) and Cash-Karp 5(4) pairs, fixed-step
  RK4, dense output, event location, the LU solve and the Rosenbrock 2(3) method; fixtures for all of
  them from an mpmath oracle (exact solutions and exact-arithmetic steps), an independent mpmath route
  and scipy values; fixture, spec and lint checks in the gate.
