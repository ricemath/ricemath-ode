      *> Structs of capi/include/ricemath_ode.h with the byte layout of the C compiler on a
      *> 64-bit system. double is COMP-2, float is COMP-1, int32_t is BINARY-LONG,
      *> uint32_t is BINARY-LONG UNSIGNED, size_t is BINARY-C-LONG UNSIGNED, uint64_t is
      *> BINARY-DOUBLE UNSIGNED. Padding is written out.
       01 RM-ODE-OPTIONS.
          05 RM-OPT-RTOL        COMP-2.
          05 RM-OPT-ATOL        COMP-2.
          05 RM-OPT-FIRST-STEP  COMP-2.
          05 RM-OPT-MAX-STEP    COMP-2.
          05 RM-OPT-MAX-STEPS   BINARY-LONG UNSIGNED.
          05 FILLER             PIC X(4).
       01 RM-ODE-OPTIONS-F32.
          05 RM-OPT32-RTOL        COMP-1.
          05 RM-OPT32-ATOL        COMP-1.
          05 RM-OPT32-FIRST-STEP  COMP-1.
          05 RM-OPT32-MAX-STEP    COMP-1.
          05 RM-OPT32-MAX-STEPS   BINARY-LONG UNSIGNED.
       01 RM-ODE-STATS.
          05 RM-STATS-STEPS       BINARY-LONG UNSIGNED.
          05 RM-STATS-ACCEPTED    BINARY-LONG UNSIGNED.
          05 RM-STATS-REJECTED    BINARY-LONG UNSIGNED.
          05 RM-STATS-EVALUATIONS BINARY-LONG UNSIGNED.
          05 RM-STATS-JACOBIANS   BINARY-LONG UNSIGNED.
       01 RM-ODE-EVENT.
          05 RM-EVENT-T           COMP-2.
          05 RM-EVENT-FOUND       BINARY-LONG.
          05 RM-EVENT-STATS.
             10 RM-EVENT-STEPS       BINARY-LONG UNSIGNED.
             10 RM-EVENT-ACCEPTED    BINARY-LONG UNSIGNED.
             10 RM-EVENT-REJECTED    BINARY-LONG UNSIGNED.
             10 RM-EVENT-EVALUATIONS BINARY-LONG UNSIGNED.
             10 RM-EVENT-JACOBIANS   BINARY-LONG UNSIGNED.
          05 FILLER               PIC X(4).
       01 RM-ODE-EVENT-F32.
          05 RM-EVENT32-T         COMP-1.
          05 RM-EVENT32-FOUND     BINARY-LONG.
          05 RM-EVENT32-STATS     PIC X(20).
       01 RM-ODE-ERROR-DETAIL.
          05 RM-DETAIL-CODE           BINARY-LONG.
          05 RM-DETAIL-SET            BINARY-LONG UNSIGNED.
          05 RM-DETAIL-EXPECTED       BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-FOUND          BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-INDEX          BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-EXPECTED-VALUE COMP-2.
          05 RM-DETAIL-FOUND-VALUE    COMP-2.
          05 RM-DETAIL-FIELD          PIC X(32).
          05 RM-DETAIL-REASON         PIC X(128).
