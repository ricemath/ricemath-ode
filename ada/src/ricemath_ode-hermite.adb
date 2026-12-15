--  Float arithmetic follows the Rust operations.

package body Ricemath_Ode.Hermite
  with SPARK_Mode => Off
is
   procedure Evaluate
     (T0, T1 : Real; Y0, Y1, F0, F1 : Vector; T : Real; Output : in out Vector)
   is
      H  : constant Real := T1 - T0;
      TH : constant Real := (T - T0) / H;
      I  : Natural := 0;
   begin
      for O of Output loop
         exit when
           I >= Y0'Length
           or I >= Y1'Length
           or I >= F0'Length
           or I >= F1'Length;
         declare
            A     : constant Real := Y0 (Y0'First + I);
            B     : constant Real := Y1 (Y1'First + I);
            FA    : constant Real := F0 (F0'First + I);
            FB    : constant Real := F1 (F1'First + I);
            Inner : constant Real :=
              (1.0 - 2.0 * TH) * (B - A) + (TH - 1.0) * H * FA + TH * H * FB;
         begin
            O := (1.0 - TH) * A + TH * B + TH * (TH - 1.0) * Inner;
         end;
         I := I + 1;
      end loop;
   end Evaluate;
end Ricemath_Ode.Hermite;
