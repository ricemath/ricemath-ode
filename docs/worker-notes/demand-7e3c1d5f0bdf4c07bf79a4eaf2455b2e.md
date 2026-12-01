Fix: the doc lint on this branch fails for public functions that came in with the dev-001 merge (src/linalg.rs).
Plan: run the checker, add the missing rustdoc sections only (no code change), run fn_docs test and gate.
Done: sections added to band_len, band_lu_factor, band_lu_solve. cargo test, clippy, fmt check, doc lint, spec check and lint check pass.
Not run: tools/gate.sh as a whole and cargo doc with -D warnings (both needed a permission approval).
