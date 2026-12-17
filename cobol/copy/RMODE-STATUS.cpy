      *> Status codes, methods and detail bits of capi/include/ricemath_ode.h.
      *> A status is 0, or kind, or kind + 256 * (k + 1) when argument k (from 0) is at fault.
       78 RM-ODE-OK                   VALUE 0.
       78 RM-ODE-INVALID-INPUT        VALUE 1.
       78 RM-ODE-STEP-SIZE-TOO-SMALL  VALUE 2.
       78 RM-ODE-TOO-MANY-STEPS       VALUE 3.
       78 RM-ODE-NON-FINITE-VALUE     VALUE 4.
       78 RM-ODE-SINGULAR-MATRIX      VALUE 5.
       78 RM-ODE-NULL-POINTER         VALUE 6.
       78 RM-ODE-PANIC                VALUE 7.
       78 RM-ODE-UNKNOWN-ERROR        VALUE 8.
       78 RM-ODE-METHOD-BS23          VALUE 0.
       78 RM-ODE-METHOD-DOPRI5        VALUE 1.
       78 RM-ODE-METHOD-RKF45         VALUE 2.
       78 RM-ODE-METHOD-CASH-KARP     VALUE 3.
       78 RM-ODE-METHOD-RK4           VALUE 4.
       78 RM-ODE-METHOD-EULER         VALUE 5.
       78 RM-ODE-METHOD-MIDPOINT      VALUE 6.
       78 RM-ODE-METHOD-HEUN          VALUE 7.
       78 RM-ODE-METHOD-RALSTON       VALUE 8.
       78 RM-ODE-METHOD-SSPRK3        VALUE 9.
       78 RM-ODE-METHOD-RK38          VALUE 10.
       78 RM-ODE-DETAIL-EXPECTED      VALUE 1.
       78 RM-ODE-DETAIL-FOUND         VALUE 2.
       78 RM-ODE-DETAIL-INDEX         VALUE 4.
       78 RM-ODE-DETAIL-EXPECTED-VALUE VALUE 8.
       78 RM-ODE-DETAIL-FOUND-VALUE   VALUE 16.
