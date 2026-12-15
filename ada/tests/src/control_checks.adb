with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Ode.Control;
with Ricemath_Ode.Hermite;

package body Control_Checks
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   use AUnit.Assertions;
   generic
      type Real is digits <>;
   procedure Check;
   procedure Check is
      package Types is new Ricemath_Ode.Generic_Types (Real);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package C is new
        Ricemath_Ode.Control (Real, Types, Math.Sqrt, Math."**");
      package H is new Ricemath_Ode.Hermite (Real, C.Vector);
      Empty     : C.Vector (1 .. 0);
      Out_State : C.Vector (1 .. 1) := [others => 0.0];
   begin
      Assert
        (C.Error_Norm (Empty, Empty, Empty, 1.0, 1.0) = 0.0, "empty norm");
      H.Evaluate
        (0.0,
         1.0,
         [1 => 0.0],
         [1 => 1.0],
         [1 => 0.0],
         [1 => 3.0],
         0.5,
         Out_State);
      Assert (Out_State (1) = 0.125, "exact cubic");
   end Check;
   procedure Check32 is new Check (Float);
   procedure Check64 is new Check (Long_Float);
   procedure Replay is
   begin
      Check32;
      Check64;
   end Replay;
   procedure Properties is
   begin
      Check32;
      Check64;
   end Properties;
end Control_Checks;
