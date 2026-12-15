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
   package M64 is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   generic
      type Real is digits <>;
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;
   package body Checks is
      package Types is new Ricemath_Ode.Generic_Types (Real);
      --  Test adapters pending native libm sqrt/pow ports.
      package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package C is new Ricemath_Ode.Control (Real, Types, M.Sqrt, M."**");
      package H is new Ricemath_Ode.Hermite (Real, C.Vector);
      use type C.Vector;
      function R (X : Long_Float) return Real
      is (Real (X));
      function Start (P : String) return C.Vector
      is (if P = "oscillator"
          then [1.0, 0.0]
          elsif P = "logistic"
          then [1 => R (0.1)]
          elsif P = "kepler"
          then [0.5, 0.0, 0.0, R (M64.Sqrt (3.0))]
          elsif P = "stiff_linear"
          then [2.0, 0.0]
          else [1 => 1.0]);
      procedure RHS (P : String; T : Real; Y : C.Vector; D : out C.Vector);
      procedure RHS (P : String; T : Real; Y : C.Vector; D : out C.Vector) is
         A  : constant Integer := Y'First;
         R2 : constant Real :=
           (if P = "kepler" then Y (A)**2 + Y (A + 1)**2 else 1.0);
         R3 : constant Real := R2 * M.Sqrt (R2);
      begin
         D :=
           (if P = "decay"
            then C.Vector'[-Y (A)]
            elsif P = "oscillator"
            then [Y (A + 1), -Y (A)]
            elsif P = "logistic"
            then [Y (A) * (1.0 - Y (A))]
            elsif P = "gaussian"
            then [-(2.0 * T) * Y (A)]
            elsif P = "kepler"
            then [Y (A + 2), Y (A + 3), -Y (A) / R3, -Y (A + 1) / R3]
            else
              [-501.0 * Y (A) + 500.0 * Y (A + 1),
               500.0 * Y (A) - 501.0 * Y (A + 1)]);
      end RHS;
      function Run
        (P      : String;
         T0, T1 : Real;
         Y, Z   : C.Vector;
         O      : Types.Options;
         Q      : Interfaces.Unsigned_32;
         N      : Natural) return C.Result;
      function Run
        (P      : String;
         T0, T1 : Real;
         Y, Z   : C.Vector;
         O      : Types.Options;
         Q      : Interfaces.Unsigned_32;
         N      : Natural) return C.Result
      is
         W : C.Vector (1 .. N) := [others => 0.0];
         B : C.Result;
         procedure F (T : Real; Y : C.Vector; D : out C.Vector);
         procedure F (T : Real; Y : C.Vector; D : out C.Vector) is
         begin
            RHS (P, T, Y, D);
         end F;
      begin
         C.Initial_Step (F'Access, T0, T1, Y, Z, Q, O, W, B);
         return B;
      end Run;
      procedure Replay is
         Tab    : constant Table :=
           Read
             (if Real'Digits = Float'Digits
              then "tests/fixtures/cases_f32.tsv"
              else "tests/fixtures/cases.tsv");
         Counts : array (1 .. 4) of Natural := [others => 0];
         procedure Row_Check (Row : Field_Vectors.Vector);
         procedure Row_Check (Row : Field_Vectors.Vector) is
            function S (Key : String) return String
            is (Row.Element (Column (Tab, Key)));
            function V (Key : String) return Real
            is (R (Number (S (Key))));
            Name  : constant String := S ("function");
            Y     : constant C.Vector := Start (S ("problem"));
            F0    : C.Vector (Y'Range);
            O     : Types.Options;
            Out_H : C.Result;
            Got   : Real := 0.0;
            Short : constant Boolean := S ("variant") = "short_work";
            Q     : Interfaces.Unsigned_32;
         begin
            if Name = "initial_step" then
               Counts (2) := Counts (2) + 1;
               RHS (S ("problem"), V ("t0"), Y, F0);
               O.ATol := V ("atol");
               O.RTol := V ("rtol");
               Q :=
                 (if Short
                  then 2
                  else Interfaces.Unsigned_32'Value (S ("variant")));
               Out_H :=
                 Run
                   (S ("problem"),
                    V ("t0"),
                    V ("t1"),
                    Y,
                    F0,
                    O,
                    Q,
                    2 * Y'Length - Boolean'Pos (Short));
               if not Out_H.Success then
                  Assert
                    (Out_H.Fault.Kind = Ricemath_Ode.Invalid_Input
                     and then S ("error")
                              = "InvalidInput:" & To_String (Out_H.Fault.Name),
                     "error kind and input");
                  Counts (4) := Counts (4) + 1;
                  return;
               end if;
               Got := Out_H.Value;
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
            Assert (S ("error") = "-", "expected error");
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
            if Row.Element (Column (Tab, "function"))
               in "error_norm" | "initial_step" | "hermite"
            then
               Row_Check (Row);
            end if;
         end loop;
         Assert (Counts = [23, 74, 30, 2], "all fixture rows");
      end Replay;
      procedure Properties is
         O     : Types.Options;
         E     : constant C.Vector := [1 .. 0 => 0.0];
         B     : C.Result;
         procedure Try_Start
           (T0, T1 : Real;
            Y, Z   : C.Vector;
            Name   : String := "";
            N      : Natural := 2);
         procedure Try_Start
           (T0, T1 : Real;
            Y, Z   : C.Vector;
            Name   : String := "";
            N      : Natural := 2) is
         begin
            B := Run ("decay", T0, T1, Y, Z, O, 2, N);
            Assert (B.Success = (Name = ""), "start success");
            if Name /= "" then
               Assert (To_String (B.Fault.Name) = Name, "input " & Name);
            end if;
         end Try_Start;
         function Y (T : Real) return Real
         is (2.0 * T * T * T - T + 1.0);
         function DY (T : Real) return Real
         is (6.0 * T * T - 1.0);
         Times : constant C.Vector := [1.0, 1.5, 2.25, R (2.9), 3.0];
         A     : constant C.Vector := [1 => Y (1.0)];
         Z     : constant C.Vector := [1 => Y (3.0)];
         D     : constant C.Vector := [1 => DY (1.0)];
         F     : constant C.Vector := [1 => DY (3.0)];
         X     : constant C.Vector := [R (0.3), -2.0];
         V     : constant C.Vector := [R (0.7), 4.0];
         Out_Y : C.Vector (1 .. 2);
      begin
         Assert (C.Error_Norm (E, E, E, 1.0, 1.0) = 0.0, "empty norm");
         Assert
           (abs (C.Error_Norm ([3.0, 4.0], [0.0, 0.0], [0.0, 0.0], 1.0, 0.0)
                 - M.Sqrt (12.5))
            <= 4.0 * Real'Model_Epsilon,
            "RMS");
         Try_Start (0.0, R (1.0e-9), [1 => 1.0], [1 => -1.0]);
         Assert (B.Value = R (1.0e-9), "short span");
         Try_Start (0.0, -1.0, [1 => 1.0], [1 => -1.0]);
         Assert (B.Value > 0.0, "backward size");
         Try_Start (0.0, 0.0, [1 => 1.0], E, "t1");
         Try_Start (0.0, 1.0, [1 => 1.0], E, "f0");
         Try_Start (0.0, 1.0, [1 => 1.0], [1 => -1.0], "work", 1);
         Try_Start (R (Number ("nan")), 1.0, [1 => 1.0], E, "t0");
         Try_Start (0.0, 10.0, [1 => 0.0], [1 => 0.0]);
         Assert (B.Value = R (1.0e-6), "zero RHS");
         for T of Times loop
            H.Evaluate (1.0, 3.0, A, Z, D, F, T, Out_Y (1 .. 1));
            Assert
              (abs (Out_Y (1) - Y (T))
               <= 64.0 * Real'Model_Epsilon * abs Y (T),
               "exact cubic");
         end loop;
         for T of C.Vector'([1.0, 1.5]) loop
            H.Evaluate (1.0, 1.5, X, V, [1.0, 9.0], [-1.0, 3.0], T, Out_Y);
            Assert (Out_Y = (if T = 1.0 then X else V), "exact endpoint");
         end loop;
      end Properties;
   end Checks;
   package Check32 is new Checks (Float);
   package Check64 is new Checks (Long_Float);
   procedure Replay is
   begin
      Check32.Replay;
      Check64.Replay;
   end Replay;
   procedure Properties is
   begin
      Check32.Properties;
      Check64.Properties;
   end Properties;
end Control_Checks;
