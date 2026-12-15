with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Ode.Libm
  with SPARK_Mode => Off  --  Bit casts and float arithmetic.
is
   use Interfaces;

   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function From_Bits is new Ada.Unchecked_Conversion
     (Unsigned_64, Long_Float);
   function To_Bits32 is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function From_Bits32 is new Ada.Unchecked_Conversion (Unsigned_32, Float);

   function Pow2 (E : Integer) return Long_Float is
     (From_Bits (Shift_Left (Unsigned_64 (E + 1023), 52)));
   function Pow2 (E : Integer) return Float is
     (From_Bits32 (Shift_Left (Unsigned_32 (E + 127), 23)));

   function Scalbn (X : Long_Float; N : Integer) return Long_Float is
      Y  : Long_Float := X;
      Nn : Integer := N;
   begin
      if Nn > 1023 then
         Y := Y * Pow2 (1023);
         Nn := Nn - 1023;
         if Nn > 1023 then
            Y := Y * Pow2 (1023);
            Nn := Integer'Min (Nn - 1023, 1023);
         end if;
      elsif Nn < -1022 then
         Y := Y * (Pow2 (-1022) * Pow2 (53));
         Nn := Nn + 1022 - 53;
         if Nn < -1022 then
            Y := Y * (Pow2 (-1022) * Pow2 (53));
            Nn := Integer'Max (Nn + 1022 - 53, -1022);
         end if;
      end if;
      return Y * Pow2 (Nn);
   end Scalbn;

   function Scalbn (X : Float; N : Integer) return Float is
      Y  : Float := X;
      Nn : Integer := N;
   begin
      if Nn > 127 then
         Y := Y * Pow2 (127);
         Nn := Nn - 127;
         if Nn > 127 then
            Y := Y * Pow2 (127);
            Nn := Integer'Min (Nn - 127, 127);
         end if;
      elsif Nn < -126 then
         Y := Y * (Pow2 (-126) * Pow2 (24));
         Nn := Nn + 126 - 24;
         if Nn < -126 then
            Y := Y * (Pow2 (-126) * Pow2 (24));
            Nn := Integer'Max (Nn + 126 - 24, -126);
         end if;
      end if;
      return Y * Pow2 (Nn);
   end Scalbn;

   function Exp (X : Long_Float) return Long_Float is
      Half  : constant array (0 .. 1) of Long_Float := [0.5, -0.5];
      Ln2hi : constant Long_Float := 6.93147180369123816490e-01;
      Ln2lo : constant Long_Float := 1.90821492927058770002e-10;
      Invl2 : constant Long_Float := 1.44269504088896338700e+00;
      P1    : constant Long_Float := 1.66666666666666019037e-01;
      P2    : constant Long_Float := -2.77777777770155933842e-03;
      P3    : constant Long_Float := 6.61375632143793436117e-05;
      P4    : constant Long_Float := -1.65339022054652515390e-06;
      P5    : constant Long_Float := 4.13813679705723846039e-08;
      V     : Long_Float := X;
      Hx    : Unsigned_32 := Unsigned_32 (Shift_Right (To_Bits (X), 32));
      Sign  : constant Integer := Integer (Shift_Right (Hx, 31));
      K     : Integer;
      Hi    : Long_Float;
      Lo    : Long_Float;
      Xx    : Long_Float;
      C     : Long_Float;
      Y     : Long_Float;
   begin
      Hx := Hx and 16#7FFF_FFFF#;
      if Hx >= 16#4086_232B# then
         if X /= X then
            return X;
         end if;
         if X > 709.782712893383973096 then
            return X * Pow2 (1023);
         end if;
         if X < -745.13321910194110842 then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3FD6_2E42# then
         if Hx >= 16#3FF0_A2B2# then
            K := Integer (Long_Float'Truncation (Invl2 * V + Half (Sign)));
         else
            K := 1 - Sign - Sign;
         end if;
         Hi := V - Long_Float (K) * Ln2hi;
         Lo := Long_Float (K) * Ln2lo;
         V := Hi - Lo;
      elsif Hx > 16#3E30_0000# then
         K := 0;
         Hi := V;
         Lo := 0.0;
      else
         return 1.0 + V;
      end if;
      Xx := V * V;
      C := V - Xx * (P1 + Xx * (P2 + Xx * (P3 + Xx * (P4 + Xx * P5))));
      Y := 1.0 + (V * C / (2.0 - C) - Lo + Hi);
      return (if K = 0 then Y else Scalbn (Y, K));
   end Exp;

   function Exp (X : Float) return Float is
      Half  : constant array (0 .. 1) of Float := [0.5, -0.5];
      Ln2hi : constant Float := 6.9314575195e-01;
      Ln2lo : constant Float := 1.4286067653e-06;
      Invl2 : constant Float := 1.4426950216e+00;
      P1    : constant Float := 1.6666625440e-1;
      P2    : constant Float := -2.7667332906e-3;
      V     : Float := X;
      Hx    : Unsigned_32 := To_Bits32 (X);
      Sign  : constant Integer := Integer (Shift_Right (Hx, 31));
      K     : Integer;
      Hi    : Float;
      Lo    : Float;
      Xx    : Float;
      C     : Float;
      Y     : Float;
   begin
      Hx := Hx and 16#7FFF_FFFF#;
      if Hx >= 16#42AE_AC50# then
         if Hx > 16#7F80_0000# then
            return X;
         end if;
         if Hx >= 16#42B1_7218# and then Sign = 0 then
            return X * Pow2 (127);
         end if;
         if Sign /= 0 and then Hx >= 16#42CF_F1B5# then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3EB1_7218# then
         if Hx > 16#3F85_1592# then
            K := Integer (Float'Truncation (Invl2 * V + Half (Sign)));
         else
            K := 1 - Sign - Sign;
         end if;
         Hi := V - Float (K) * Ln2hi;
         Lo := Float (K) * Ln2lo;
         V := Hi - Lo;
      elsif Hx > 16#3900_0000# then
         K := 0;
         Hi := V;
         Lo := 0.0;
      else
         return 1.0 + V;
      end if;
      Xx := V * V;
      C := V - Xx * (P1 + Xx * P2);
      Y := 1.0 + (V * C / (2.0 - C) - Lo + Hi);
      return (if K = 0 then Y else Scalbn (Y, K));
   end Exp;
end Ricemath_Ode.Libm;
