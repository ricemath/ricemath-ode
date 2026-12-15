with Ada.Strings.Unbounded;

package body Ricemath_Ode.Control
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   use Ada.Strings.Unbounded;
   use type Interfaces.Unsigned_32;
   function Min (A, B : Real) return Real
   is (if A < B then A else B);
   function Max (A, B : Real) return Real
   is (if A > B then A else B);
   function Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Invalid (Name, Reason : String) return Result
   is (Success => False,
       Fault   =>
         (Invalid_Input,
          To_Unbounded_String (Name),
          To_Unbounded_String (Reason)));
   function Error_Norm (Err, Y0, Y1 : Vector; ATol, RTol : Real) return Real is
      Total : Real := 0.0;
      N     : constant Natural :=
        Natural'Min (Err'Length, Natural'Min (Y0'Length, Y1'Length));
   begin
      if Err'Length = 0 then
         return 0.0;
      end if;
      for I in 0 .. N - 1 loop
         declare
            SC : constant Real :=
              ATol + RTol * Max (abs Y0 (Y0'First + I), abs Y1 (Y1'First + I));
            R  : constant Real := Err (Err'First + I) / SC;
         begin
            Total := Total + R * R;
         end;
      end loop;
      return Sqrt (Total / Real (Err'Length));
   end Error_Norm;

   function Validate_Options (O : Types.Options) return Result;
   function Validate
     (T0, T1 : Real; Y0, F0 : Vector; O : Types.Options; Work : Vector)
      return Result;
   function RMS (V, S : Vector; ATol, RTol : Real) return Real;
   function Validate_Options (O : Types.Options) return Result is
      Reason : constant String := "must be finite and at least 0";
   begin
      if not Finite (O.RTol) or else O.RTol < 0.0 then
         return Invalid ("rtol", Reason);
      elsif not Finite (O.ATol) or else O.ATol < 0.0 then
         return Invalid ("atol", Reason);
      elsif O.RTol + O.ATol <= 0.0 then
         return Invalid ("atol", "rtol + atol must be greater than 0");
      elsif not Finite (O.First_Step) or else O.First_Step < 0.0 then
         return Invalid ("first_step", Reason);
      elsif not O.Unbounded_Max_Step
        and then (O.Max_Step /= O.Max_Step or else O.Max_Step <= 0.0)
      then
         return Invalid ("max_step", "must be greater than 0");
      end if;
      return (Success => True, Value => 0.0);
   end Validate_Options;

   function Validate
     (T0, T1 : Real; Y0, F0 : Vector; O : Types.Options; Work : Vector)
      return Result
   is
      Short   : constant String :=
        "is shorter than the length that the function needs";
      Checked : Result;
   begin
      if not Finite (T0) then
         return Invalid ("t0", "must be finite");
      elsif not Finite (T1) then
         return Invalid ("t1", "must be finite");
      elsif T1 = T0 then
         return Invalid ("t1", "must differ from t0");
      elsif Y0'Length = 0 then
         return Invalid ("y", "must hold at least one value");
      end if;
      for V of Y0 loop
         if not Finite (V) then
            return Invalid ("y", "each value must be finite");
         end if;
      end loop;
      if F0'Length < Y0'Length then
         return Invalid ("f0", Short);
      end if;
      Checked := Validate_Options (O);
      if not Checked.Success then
         return Checked;
      elsif Work'Length / 2 < Y0'Length then
         return Invalid ("work", Short);
      end if;
      return (Success => True, Value => 0.0);
   end Validate;

   function RMS (V, S : Vector; ATol, RTol : Real) return Real is
      Total : Real := 0.0;
      N     : constant Natural := Natural'Min (V'Length, S'Length);
   begin
      for I in 0 .. N - 1 loop
         declare
            R : constant Real :=
              V (V'First + I) / (ATol + RTol * abs S (S'First + I));
         begin
            Total := Total + R * R;
         end;
      end loop;
      return Sqrt (Total / Real (V'Length));
   end RMS;

   procedure Initial_Step
     (F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y0, F0  : Vector;
      Q       : Interfaces.Unsigned_32;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Result)
   is
      N                       : constant Natural := Y0'Length;
      ATol                    : constant Real := Options.ATol;
      RTol                    : constant Real := Options.RTol;
      C01                     : constant Long_Float := 0.01;
      CSmall                  : constant Long_Float := 1.0e-5;
      CTiny                   : constant Long_Float := 1.0e-6;
      CFlat                   : constant Long_Float := 1.0e-15;
      C001                    : constant Long_Float := 1.0e-3;
      D0, D1, H0, HS, Big, H1 : Real;
      Span                    : Real;
      Q1                      : constant Interfaces.Unsigned_32 :=
        (if Q = Interfaces.Unsigned_32'Last then Q else Q + 1);
   begin
      Output := Validate (T0, T1, Y0, F0, Options, Work);
      if not Output.Success then
         return;
      end if;
      Span := abs (T1 - T0);
      D0 := RMS (Y0, Y0, ATol, RTol);
      D1 := RMS (F0, Y0, ATol, RTol);
      H0 :=
        (if D0 < Real (CSmall) or else D1 < Real (CSmall)
         then Real (CTiny)
         else Real (C01) * D0 / D1);
      H0 := Min (H0, Span);
      HS := (if T1 > T0 then H0 else -H0);
      declare
         Y1 : Vector renames Work (Work'First .. Work'First + N - 1);
         F1 : Vector renames Work (Work'First + N .. Work'First + 2 * N - 1);
      begin
         for I in 0 .. N - 1 loop
            Y1 (Y1'First + I) := Y0 (Y0'First + I) + HS * F0 (F0'First + I);
         end loop;
         F (T0 + HS, Y1, F1);
         for I in 0 .. Natural'Min (N, F0'Length) - 1 loop
            F1 (F1'First + I) := F1 (F1'First + I) - F0 (F0'First + I);
         end loop;
         Big := Max (D1, RMS (F1, Y0, ATol, RTol) / H0);
      end;
      H1 :=
        (if Big <= Real (CFlat)
         then Max (Real (CTiny), H0 * Real (C001))
         else Power (Real (C01) / Big, 1.0 / Real (Q1)));
      Output := (Success => True, Value => Min (Min (100.0 * H0, H1), Span));
   end Initial_Step;
end Ricemath_Ode.Control;
