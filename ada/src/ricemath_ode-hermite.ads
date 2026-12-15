generic
   type Real is digits <>;
   type Vector is array (Integer range <>) of Real;
   package Ricemath_Ode.Hermite
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   --  h=t1-t0, th=(t-t0)/h; inner=(1-2*th)*(y1-y0)
   --  +(th-1)*h*f0+th*h*f1; out=(1-th)*y0+th*y1+th*(th-1)*inner.
   --  Times have time units, Y and output state units, F state/time units.
   --  No errors. Equal times give NaN/infinity; extrapolation is permitted.
   --  Only the shortest vector length is written; trailing output is kept.
   procedure Evaluate
     (T0, T1         : Real;
      Y0, Y1, F0, F1 : Vector;
      T              : Real;
      Output         : in out Vector);
end Ricemath_Ode.Hermite;
