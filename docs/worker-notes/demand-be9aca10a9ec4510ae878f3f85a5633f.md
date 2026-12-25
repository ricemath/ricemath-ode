start: check fortran/matlab/xll vs C header for missing ode fns; add coverage tests first.
found: fortran/matlab/xll code done; todo fortran README stale + fortran coverage test (tools/fortran_check.sh)
fortran coverage test added+passes; test_ode.f90 has 58 failures (radau/bdf replay) - debugging
fixed radau pivots 3n, order-0 test, added coverage test; fortran_check green. next: README fortran docs, commit
docs committed; XLL/MATLAB tests not run here (no matlab/wine run)
