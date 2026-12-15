with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Ode;
with Ricemath_Ode.Control;
with Ricemath_Ode.Fixed;
with Ricemath_Ode.Solve;
with Ricemath_Ode.Step;

package body Example_Run is
   subtype Real is Long_Float;
   package Types is new Ricemath_Ode.Generic_Types (Real);
   package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package C is new Ricemath_Ode.Control (Real, Types, M.Sqrt, M."**");
   package Steps is new Ricemath_Ode.Step (Real, Types, C.Vector);
   package Solvers is new Ricemath_Ode.Solve (Real, Types, C, Steps);
   package Fixed is new Ricemath_Ode.Fixed (Real, Solvers);

   procedure Decay (T : Real; Y : C.Vector; DY : out C.Vector);
   procedure Decay (T : Real; Y : C.Vector; DY : out C.Vector) is
      pragma Unreferenced (T);
   begin
      DY (DY'First) := -Y (Y'First);
   end Decay;

   function Trim (Item : String) return String
   is (Ada.Strings.Fixed.Trim (Item, Ada.Strings.Left));

   function Text return String is
      LF   : constant Character := Character'Val (10);
      Y    : C.Vector (1 .. 1) := [1.0];
      Work : C.Vector (1 .. Solvers.Work_Len (4, 1) + 2) := [others => 0.0];
      R    : Solvers.Result;
   begin
      Fixed.Solve_Fixed (Fixed.RK4, Decay'Access, 0.0, 1.0, 10, Y, Work, R);
      if not R.Success then
         return "error: " & Types.Message (R.Fault) & LF;
      end if;
      declare
         Steps_Text : constant String := Trim (R.Value.Steps'Image);
         Scaled     : constant Long_Long_Integer :=
           Long_Long_Integer (Y (1) * 1.0E8);
         Head       : constant String :=
           "steps: " & Steps_Text & LF & "y(1) in 1e-8: "
           & Trim (Scaled'Image) & LF;
      begin
         Fixed.Solve_Fixed (Fixed.RK4, Decay'Access, 0.0, 1.0, 0, Y, Work, R);
         if R.Success then
            return Head;
         end if;
         return Head & "error: " & Types.Message (R.Fault) & LF;
      end;
   end Text;
end Example_Run;
