with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Ode;
with Ricemath_Ode.Control;
with Ricemath_Ode.Fixed;
with Ricemath_Ode.Solve;
with Ricemath_Ode.Step;

procedure Example is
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

   Y    : C.Vector (1 .. 1) := [1.0];
   Work : C.Vector (1 .. Solvers.Work_Len (4, 1) + 2) := [others => 0.0];
   R    : Solvers.Result;
begin
   Fixed.Solve_Fixed (Fixed.RK4, Decay'Access, 0.0, 1.0, 10, Y, Work, R);
   if R.Success then
      Ada.Text_IO.Put_Line
        ("steps: "
         & Ada.Strings.Fixed.Trim (R.Value.Steps'Image, Ada.Strings.Left));
      Ada.Text_IO.Put_Line
        ("y(1) in 1e-8: "
         & Ada.Strings.Fixed.Trim
           (Long_Long_Integer'Image (Long_Long_Integer (Y (1) * 1.0E8)),
            Ada.Strings.Left));
   end if;
   Fixed.Solve_Fixed (Fixed.RK4, Decay'Access, 0.0, 1.0, 0, Y, Work, R);
   if not R.Success then
      Ada.Text_IO.Put_Line ("error: " & Types.Message (R.Fault));
   end if;
end Example;
