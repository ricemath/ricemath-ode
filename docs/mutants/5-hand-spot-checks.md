# Hand mutation spot checks (D7.10, recheck 3)

Date 2026-12-07. Each mutation was made by hand in a scratch copy (`git archive HEAD` into
`target/mutscratch`, its own `CARGO_TARGET_DIR`), built with `cargo test --offline --locked -j 2`, and
undone. The checkout was not changed. The same tests pass on the unmutated scratch copy.

| Location | Mutation | Killed by | Result |
|---|---|---|---|
| `src/options.rs:85` (`Options::validate`) | `<= T::ZERO` to `< T::ZERO` | `tests/mutants_2_dense_options.rs::tolerance_boundaries` | killed (panic at line 58) |
| `src/linalg.rs:467` (`lu_det`) | `-det` to `det` on a row swap | `tests/sverif.rs::d4_13_lu_det_changes_sign_with_row_swap` | killed (panic at line 561) |
| `src/control.rs:63` (`error_norm`) | `.sqrt()` removed | `tests/sverif.rs::replay_error_norm_f64_and_f32` | killed (replay bound in tests/common) |
