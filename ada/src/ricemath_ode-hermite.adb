package body Ricemath_Ode.Hermite
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   procedure Evaluate
     (T0, T1         : Real;
      Y0, Y1, F0, F1 : Vector;
      T              : Real;
      Output         : in out Vector)
   is
      H  : constant Real := T1 - T0;
      TH : constant Real := (T - T0) / H;
      N  : constant Natural := Natural'Min
        (Output'Length, Natural'Min
           (Y0'Length, Natural'Min
              (Y1'Length, Natural'Min (F0'Length, F1'Length))));
   begin
      for I in 0 .. N - 1 loop
         declare
            A : constant Real := Y0 (Y0'First + I);
            B : constant Real := Y1 (Y1'First + I);
            FA : constant Real := F0 (F0'First + I);
            FB : constant Real := F1 (F1'First + I);
            Inner : constant Real :=
              (1.0 - 2.0 * TH) * (B - A) + (TH - 1.0) * H * FA
              + TH * H * FB;
         begin
            Output (Output'First + I) :=
              (1.0 - TH) * A + TH * B + TH * (TH - 1.0) * Inner;
         end;
      end loop;
   end Evaluate;
end Ricemath_Ode.Hermite;
