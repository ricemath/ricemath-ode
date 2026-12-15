with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Ode.Control;
with Ricemath_Ode.Hermite;

package body Control_Checks
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ada.Strings.Unbounded;
   use type Ricemath_Ode.Error_Kind;
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   generic
      type Real is digits <>;
   procedure Check (Fixtures : Boolean);
   procedure Check (Fixtures : Boolean) is
      package Types is new Ricemath_Ode.Generic_Types (Real);
      --  Test adapters pending the native libm sqrt/pow ports.
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package C is new
        Ricemath_Ode.Control (Real, Types, Math.Sqrt, Math."**");
      package H is new Ricemath_Ode.Hermite (Real, C.Vector);
      function R (X : Long_Float) return Real
      is (Real (X));
      function Start (Name : String) return C.Vector
      is (if Name = "oscillator"
          then [1.0, 0.0]
          elsif Name = "logistic"
          then [1 => R (0.1)]
          elsif Name = "kepler"
          then [0.5, 0.0, 0.0, R (Math64.Sqrt (3.0))]
          elsif Name = "stiff_linear"
          then [2.0, 0.0]
          else [1 => 1.0]);
      procedure RHS (Name : String; T : Real; Y : C.Vector; D : out C.Vector)
      is
         A : constant Integer := Y'First;
         B : constant Integer := D'First;
      begin
         if Name = "decay" then
            D (B) := -Y (A);
         elsif Name = "oscillator" then
            D (B) := Y (A + 1);
            D (B + 1) := -Y (A);
         elsif Name = "logistic" then
            D (B) := Y (A) * (1.0 - Y (A));
         elsif Name = "gaussian" then
            D (B) := -(2.0 * T) * Y (A);
         elsif Name = "kepler" then
            declare
               R2 : constant Real := Y (A) * Y (A) + Y (A + 1) * Y (A + 1);
               R3 : constant Real := R2 * Math.Sqrt (R2);
            begin
               D := [Y (A + 2), Y (A + 3), -Y (A) / R3, -Y (A + 1) / R3];
            end;
         else
            Assert (Name = "stiff_linear", "known RHS");
            D :=
              [-501.0 * Y (A) + 500.0 * Y (A + 1),
               500.0 * Y (A) - 501.0 * Y (A + 1)];
         end if;
      end RHS;
      procedure Replay is
         Tab    : constant Table :=
           Read
             (if Real'Digits = Float'Digits
              then "tests/fixtures/cases_f32.tsv"
              else "tests/fixtures/cases.tsv");
         Counts : array (1 .. 4) of Natural := [others => 0];
         procedure Row_Check (Row : Field_Vectors.Vector) is
            function S (Key : String) return String
            is (Row.Element (Column (Tab, Key)));
            function V (Key : String) return Real
            is (R (Number (S (Key))));
            Name : constant String := S ("function");
            Got  : Real;
            procedure Start_Check is
               Y     : constant C.Vector := Start (S ("problem"));
               F0    : C.Vector (Y'Range);
               W     : C.Vector (1 .. 2 * Y'Length) := [others => 0.0];
               O     : Types.Options;
               Out_H : C.Result;
               Short : constant Boolean := S ("variant") = "short_work";
               Q     : constant Interfaces.Unsigned_32 :=
                 (if Short
                  then 2
                  else Interfaces.Unsigned_32'Value (S ("variant")));
               Calls : Natural := 0;
               procedure F (T : Real; Y : C.Vector; D : out C.Vector) is
               begin
                  Calls := Calls + 1;
                  RHS (S ("problem"), T, Y, D);
               end F;
            begin
               RHS (S ("problem"), V ("t0"), Y, F0);
               O.ATol := V ("atol");
               O.RTol := V ("rtol");
               C.Initial_Step
                 (F'Access,
                  V ("t0"),
                  V ("t1"),
                  Y,
                  F0,
                  Q,
                  O,
                  W (1 .. W'Last - Boolean'Pos (Short)),
                  Out_H);
               Assert (Calls = Boolean'Pos (Out_H.Success), "one RHS probe");
               if Out_H.Success then
                  Assert (S ("error") = "-", "expected error");
                  Got := Out_H.Value;
               else
                  Assert
                    (Out_H.Fault.Kind = Ricemath_Ode.Invalid_Input
                     and then S ("error")
                              = "InvalidInput:" & To_String (Out_H.Fault.Name),
                     "error kind and input");
               end if;
            end Start_Check;
         begin
            if Name = "initial_step" then
               Counts (2) := Counts (2) + 1;
               Start_Check;
            else
               declare
                  Text  : constant String := S ("extra");
                  A     : C.Vector (1 .. 6) := [others => 0.0];
                  First : Positive := Text'First;
                  N     : Positive := 1;
                  Out_Y : C.Vector (1 .. 1);
               begin
                  for I in Text'Range loop
                     if Text (I) = ',' then
                        A (N) := R (Number (Text (First .. I - 1)));
                        First := I + 1;
                        N := N + 1;
                     end if;
                  end loop;
                  A (N) := R (Number (Text (First .. Text'Last)));
                  if Name = "error_norm" then
                     Counts (1) := Counts (1) + 1;
                     Got :=
                       C.Error_Norm
                         (A (1 .. 2),
                          A (3 .. 4),
                          A (5 .. 6),
                          V ("atol"),
                          V ("rtol"));
                  else
                     Counts (3) := Counts (3) + 1;
                     H.Evaluate
                       (V ("t0"),
                        V ("t1"),
                        A (1 .. 1),
                        A (2 .. 2),
                        A (3 .. 3),
                        A (4 .. 4),
                        A (5),
                        Out_Y);
                     Got := Out_Y (1);
                  end if;
               end;
            end if;
            if S ("error") /= "-" then
               Counts (4) := Counts (4) + 1;
               return;
            end if;
            declare
               Want  : constant Long_Float := Number (S ("o"));
               Bound : constant Long_Float :=
                 Number (S ("k"))
                 * Long_Float (Real'Model_Epsilon)
                 * Number (S ("scale"));
            begin
               Assert
                 (Within (Long_Float (Got), Want, Bound, 1.0, 1.0),
                  Name & " O");
               if S ("x") /= "-" then
                  Assert
                    (abs (Long_Float (Got) - Number (S ("x")))
                     <= Bound + abs (Number (S ("x")) - Want),
                     Name & " X");
               end if;
            end;
         end Row_Check;
      begin
         for Row of Tab.Rows loop
            declare
               Name : constant String :=
                 Row.Element (Column (Tab, "function"));
            begin
               if Name = "error_norm"
                 or Name = "initial_step"
                 or Name = "hermite"
               then
                  Row_Check (Row);
               end if;
            end;
         end loop;
         Assert (Counts = [23, 74, 30, 2], "all fixture rows");
      end Replay;
      procedure Properties is
         O     : Types.Options;
         W     : C.Vector (-2 .. 0) := [others => 17.0];
         Z     : constant C.Vector := [1 => 0.0];
         E     : constant C.Vector := [1 .. 0 => 0.0];
         Bad   : constant C.Vector := [1 => R (Number ("nan"))];
         Calls : Natural := 0;
         Out_H : C.Result;
         procedure F (T : Real; Y : C.Vector; D : out C.Vector) is
         begin
            Calls := Calls + 1;
            RHS ("decay", T, Y, D);
         end F;
         procedure Try_Start
           (T0, T1 : Real;
            Y, F0  : C.Vector;
            Name   : String := "";
            Len    : Natural := 3) is
         begin
            C.Initial_Step
              (F'Access, T0, T1, Y, F0, 2, O, W (-2 .. -3 + Len), Out_H);
            if Name /= "" then
               Assert
                 (not Out_H.Success
                  and then To_String (Out_H.Fault.Name) = Name,
                  "input error " & Name);
            end if;
         end Try_Start;
         function Y (T : Real) return Real
         is (2.0 * T * T * T - T + 1.0);
         function DY (T : Real) return Real
         is (6.0 * T * T - 1.0);
         Times : constant C.Vector := [1.0, 1.5, 2.25, R (2.9), 3.0];
         Out_Y : C.Vector (-1 .. 0) := [others => 99.0];
      begin
         Assert (C.Error_Norm (E, E, E, 1.0, 1.0) = 0.0, "empty norm");
         Assert
           (abs (C.Error_Norm ([3.0, 4.0], [0.0, 0.0], [0.0, 0.0], 1.0, 0.0)
                 - Math.Sqrt (12.5))
            <= 4.0 * Real'Model_Epsilon,
            "RMS");
         Try_Start (0.0, R (1.0e-9), [1 => 1.0], [1 => -1.0]);
         Assert
           (Out_H.Success and then Out_H.Value = R (1.0e-9), "short span");
         Assert (W (0) = 17.0, "extra work untouched");
         Try_Start (0.0, -1.0, [1 => 1.0], [1 => -1.0]);
         Assert (Out_H.Success and then Out_H.Value > 0.0, "backward size");
         Try_Start (0.0, 0.0, Z, E, "t1");
         Try_Start (0.0, 1.0, Z, E, "f0");
         Try_Start (0.0, 1.0, Z, Z, "work", 1);
         O.RTol := -1.0;
         Try_Start (Bad (1), 1.0, Bad, E, "t0");
         Try_Start (0.0, R (Number ("inf")), Bad, E, "t1");
         Try_Start (0.0, 1.0, E, E, "y");
         Try_Start (0.0, 1.0, Bad, E, "y");
         Try_Start (0.0, 1.0, Z, Z, "rtol");
         O := Types.Default_Options;
         O.ATol := Bad (1);
         Try_Start (0.0, 1.0, Z, Z, "atol");
         O.RTol := 0.0;
         O.ATol := 0.0;
         Try_Start (0.0, 1.0, Z, Z, "atol");
         O := Types.Default_Options;
         O.First_Step := R (Number ("inf"));
         Try_Start (0.0, 1.0, Z, Z, "first_step");
         O := Types.Default_Options;
         O.Unbounded_Max_Step := False;
         O.Max_Step := 0.0;
         Try_Start (0.0, 1.0, Z, Z, "max_step");
         Assert (Calls = 2, "invalid inputs do not probe");
         O := Types.Default_Options;
         Try_Start (0.0, 10.0, Z, Z);
         Assert (Out_H.Success and then Out_H.Value = R (1.0e-6), "zero RHS");
         for T of Times loop
            H.Evaluate
              (1.0,
               3.0,
               [1 => Y (1.0)],
               [1 => Y (3.0)],
               [1 => DY (1.0)],
               [1 => DY (3.0)],
               T,
               Out_Y);
            Assert
              (abs (Out_Y (-1) - Y (T))
               <= 64.0 * Real'Model_Epsilon * abs Y (T),
               "exact cubic");
         end loop;
         Assert (Out_Y (0) = 99.0, "trailing output untouched");
         for T of C.Vector'([1.0, 1.5]) loop
            H.Evaluate
              (1.0,
               1.5,
               [R (0.3), -2.0],
               [R (0.7), 4.0],
               [1.0, 9.0],
               [-1.0, 3.0],
               T,
               Out_Y);
            Assert
              (Out_Y
               = (if T = 1.0
                  then C.Vector'[R (0.3), -2.0]
                  else C.Vector'[R (0.7), 4.0]),
               "exact endpoint");
         end loop;
      end Properties;
   begin
      if Fixtures then
         Replay;
      else
         Properties;
      end if;
   end Check;
   procedure Check32 is new Check (Float);
   procedure Check64 is new Check (Long_Float);
   procedure Replay is
   begin
      Check32 (True);
      Check64 (True);
   end Replay;
   procedure Properties is
   begin
      Check32 (False);
      Check64 (False);
   end Properties;
end Control_Checks;
