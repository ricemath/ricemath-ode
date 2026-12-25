Start: check what remains of 9 Ada/6 Fortran functions vs coverage tests and pages; run focused tests.
Plan: 12 of 15 done earlier; try Ada bdf_fixed (Bdf package + test vs Rust test at tests/bdf.rs:150); radau5_mass(_fd) stay open -> PARTIAL.
wrote Ada Bdf_Fixed in bdf.ads/adb; next: test in fixture_checks Stiff_Rows, coverage test, docs
bdf_fixed builds, ODE fixtures test passes; Linalg test errors at linalg.adb:394 overflow (investigating)
bdf_fixed done+tested+documented; running check_pages/gnatcheck, then commit. radau5_mass(_fd) left open
