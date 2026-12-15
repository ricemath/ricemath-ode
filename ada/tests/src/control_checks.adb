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
   end Checks;
   package body Checks is
      package Types is new Ricemath_Ode.Generic_Types (Real);
      --  Test adapters pending native libm sqrt/pow ports.
      package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package C is new Ricemath_Ode.Control (Real, Types, M.Sqrt, M."**");
      package H is new Ricemath_Ode.Hermite (Real, C.Vector);
      use type C.Vector;
      Tab : constant Table :=
        Read
          (if Real'Digits = Float'Digits
           then "tests/fixtures/cases_f32.tsv"
           else "tests/fixtures/cases.tsv");
      Row : Field_Vectors.Vector;
      P   : Unbounded_String := To_Unbounded_String ("decay");
      function R (X : Long_Float) return Real
      is (Real (X));
      function S (Key : String) return String
      is (Row.Element (Column (Tab, Key)));
      function V (Key : String) return Real
      is (R (Number (S (Key))));
      function Start return C.Vector
      is (if P = "oscillator"
          then [1.0, 0.0]
          elsif P = "logistic"
          then [1 => R (0.1)]
          elsif P = "kepler"
          then [0.5, 0.0, 0.0, R (M64.Sqrt (3.0))]
          elsif P = "stiff_linear"
          then [2.0, 0.0]
          else [1 => 1.0]);
      procedure F (T : Real; Y : C.Vector; D : out C.Vector);
      procedure F (T : Real; Y : C.Vector; D : out C.Vector) is
         A  : constant Integer := Y'First;
         R2 : constant Real :=
           (if P = "kepler"
            then Y (A) * Y (A) + Y (A + 1) * Y (A + 1)
            else 1.0);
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
      end F;
      function Run
        (T0, T1 : Real;
         Y, Z   : C.Vector;
         N      : Natural := 2;
         Q      : Interfaces.Unsigned_32 := 2;
         O      : Types.Options := Types.Default_Options) return C.Result;
      function Run
        (T0, T1 : Real;
         Y, Z   : C.Vector;
         N      : Natural := 2;
         Q      : Interfaces.Unsigned_32 := 2;
         O      : Types.Options := Types.Default_Options) return C.Result
      is
         W : C.Vector (1 .. N) := [others => 0.0];
         B : C.Result;
      begin
         C.Initial_Step (F'Access, T0, T1, Y, Z, Q, O, W, B);
         return B;
      end Run;
      procedure Replay_Row;
      procedure Replay_Row is
         Y     : constant C.Vector := Start;
         Z     : C.Vector (Y'Range);
         A     : C.Vector (1 .. 6) := [others => 0.0];
         Out_Y : C.Vector (1 .. 1);
         B     : C.Result;
         O     : Types.Options;
         Got   : Real;
         Text  : constant String := S ("extra");
         First : Positive := Text'First;
         N     : Positive := 1;
         Short : constant Boolean := S ("variant") = "short_work";
         Q     : Interfaces.Unsigned_32;
         Want  : constant Long_Float := Number (S ("o"));
         Bound : constant Long_Float :=
           Number (S ("k"))
           * Long_Float (Real'Model_Epsilon)
           * Number (S ("scale"));
      begin
         O.ATol := V ("atol");
         O.RTol := V ("rtol");
         if S ("function") = "initial_step" then
            F (V ("t0"), Y, Z);
            Q :=
              (if Short
               then 2
               else Interfaces.Unsigned_32'Value (S ("variant")));
            B :=
              Run
                (V ("t0"),
                 V ("t1"),
                 Y,
                 Z,
                 2 * Y'Length - Boolean'Pos (Short),
                 Q,
                 O);
            if not B.Success then
               Assert
                 (B.Fault.Kind = Ricemath_Ode.Invalid_Input
                  and then S ("error")
                           = "InvalidInput:" & To_String (B.Fault.Name),
                  "error kind and input");
               return;
            end if;
            Got := B.Value;
         else
            for I in Text'Range loop
               if Text (I) = ',' then
                  A (N) := R (Number (Text (First .. I - 1)));
                  First := I + 1;
                  N := N + 1;
               end if;
            end loop;
            A (N) := R (Number (Text (First .. Text'Last)));
            if S ("function") = "error_norm" then
               Got :=
                 C.Error_Norm
                   (A (1 .. 2), A (3 .. 4), A (5 .. 6), O.ATol, O.RTol);
            else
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
         end if;
         Assert (S ("error") = "-", "expected error");
         Assert (Within (Long_Float (Got), Want, Bound, 1.0, 1.0), "route O");
         if S ("x") /= "-" then
            Assert
              (abs (Long_Float (Got) - Number (S ("x")))
               <= Bound + abs (Number (S ("x")) - Want),
               "route X");
         end if;
      end Replay_Row;
      procedure Properties;
      procedure Properties is
         E     : constant C.Vector := [1 .. 0 => 0.0];
         One   : constant C.Vector := [1 => 1.0];
         Z     : constant C.Vector := [1 => 0.0];
         B     : C.Result;
         function Y (T : Real) return Real
         is (2.0 * T * T * T - T + 1.0);
         X     : constant C.Vector := [R (0.3), -2.0];
         V     : constant C.Vector := [R (0.7), 4.0];
         A     : constant C.Vector := [1 => Y (1.0)];
         D     : constant C.Vector := [1 => Y (3.0)];
         Out_Y : C.Vector (1 .. 2);
      begin
         P := To_Unbounded_String ("decay");
         Assert (C.Error_Norm (E, E, E, 1.0, 1.0) = 0.0, "empty norm");
         Assert
           (abs (C.Error_Norm ([3.0, 4.0], Z & Z, Z & Z, 1.0, 0.0)
                 - M.Sqrt (12.5))
            <= 4.0 * Real'Model_Epsilon,
            "RMS");
         B := Run (0.0, R (1.0e-9), One, [1 => -1.0]);
         Assert (B.Success and then B.Value = R (1.0e-9), "short span");
         B := Run (0.0, -1.0, One, [1 => -1.0]);
         Assert (B.Success and then B.Value > 0.0, "backward");
         for K in 1 .. 4 loop
            B :=
              (case K is
                 when 1      => Run (0.0, 0.0, One, [1 => -1.0]),
                 when 2      => Run (0.0, 1.0, One, E),
                 when 3      => Run (0.0, 1.0, One, [1 => -1.0], 1),
                 when others =>
                   Run (R (Number ("nan")), 1.0, One, [1 => -1.0]));
            Assert
              (not B.Success
               and then To_String (B.Fault.Name)
                        = (case K is
                             when 1      => "t1",
                             when 2      => "f0",
                             when 3      => "work",
                             when others => "t0"),
               "start errors");
         end loop;
         B := Run (0.0, 10.0, Z, Z);
         Assert (B.Success and then B.Value = R (1.0e-6), "zero RHS");
         for T of C.Vector'([1.0, 1.5, 2.25, R (2.9), 3.0]) loop
            H.Evaluate
              (1.0, 3.0, A, D, [1 => 5.0], [1 => 53.0], T, Out_Y (1 .. 1));
            Assert
              (abs (Out_Y (1) - Y (T))
               <= 64.0 * Real'Model_Epsilon * abs Y (T),
               "cubic");
         end loop;
         for T of C.Vector'([1.0, 1.5]) loop
            H.Evaluate (1.0, 1.5, X, V, [1.0, 9.0], [-1.0, 3.0], T, Out_Y);
            Assert (Out_Y = (if T = 1.0 then X else V), "endpoint");
         end loop;
      end Properties;
      procedure Replay is
         Counts : array (1 .. 3) of Natural := [others => 0];
      begin
         for Item of Tab.Rows loop
            Row := Item;
            if S ("function") in "error_norm" | "initial_step" | "hermite" then
               P := To_Unbounded_String (S ("problem"));
               Replay_Row;
               Counts
                 ((if S ("function") = "error_norm"
                   then 1
                   elsif S ("function") = "initial_step"
                   then 2
                   else 3)) :=
                 Counts
                   ((if S ("function") = "error_norm"
                     then 1
                     elsif S ("function") = "initial_step"
                     then 2
                     else 3))
                 + 1;
            end if;
         end loop;
         Assert (Counts = [23, 74, 30], "all rows");
         Properties;
      end Replay;
   end Checks;
   package C32 is new Checks (Float);
   package C64 is new Checks (Long_Float);
   procedure Replay is
   begin
      C32.Replay;
      C64.Replay;
   end Replay;
   procedure Properties is null;
end Control_Checks;
