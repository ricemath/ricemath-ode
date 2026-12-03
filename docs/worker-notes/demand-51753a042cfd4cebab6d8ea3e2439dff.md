Plan: write Error.pm, FFI.pm (loader, records, closures, one marshalling routine), Ode.pm (one table, loop), t/02-part2.t.
All 14 C exports already exist in capi/ (rm_ode_step too), so no C change is needed.
perl, prove, cargo and perltidy need an approval prompt in this session, so nothing was run: files are written blind.
Tests check the callback functions against closed forms of y' = -y, not against Rust bits (no Rust run possible here).
