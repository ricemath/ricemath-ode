      *> The accepted step of the float functions (rm_ode_accepted_f32). Copy it into the
      *> LINKAGE SECTION of the observer program.
       01 RM-ODE-ACCEPTED-F32.
          05 RM-ACC32-T0   COMP-1.
          05 RM-ACC32-T1   COMP-1.
          05 RM-ACC32-Y0   USAGE POINTER.
          05 RM-ACC32-Y1   USAGE POINTER.
          05 RM-ACC32-F0   USAGE POINTER.
          05 RM-ACC32-F1   USAGE POINTER.
          05 RM-ACC32-N    BINARY-C-LONG UNSIGNED.
