      *> The accepted step that a solver gives to an observer (rm_ode_accepted). Copy it into
      *> the LINKAGE SECTION of the observer program: the library owns the memory.
      *> The pointers hold the addresses of n values each.
       01 RM-ODE-ACCEPTED.
          05 RM-ACC-T0   COMP-2.
          05 RM-ACC-T1   COMP-2.
          05 RM-ACC-Y0   USAGE POINTER.
          05 RM-ACC-Y1   USAGE POINTER.
          05 RM-ACC-F0   USAGE POINTER.
          05 RM-ACC-F1   USAGE POINTER.
          05 RM-ACC-N    BINARY-C-LONG UNSIGNED.
