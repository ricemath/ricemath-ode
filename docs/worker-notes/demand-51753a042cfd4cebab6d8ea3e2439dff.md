Bloat fix: rewrote the four Perl files to cut the added lines (790 before, about 490 now).
Result and stats outputs read through a packed buffer, so the three extra record packages are gone.
POD of Ode.pm is one paragraph of argument names; the test is one table-driven loop.
Not run here: cargo, perl, perltidy and perlcritic were not available or not allowed, so nothing was executed.
Still over 400 lines; the gate must run prove, perltidy and perlcritic on the next attempt.
