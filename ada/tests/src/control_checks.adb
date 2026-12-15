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
      type Problem is
        (decay, oscillator, logistic, gaussian, kepler, stiff_linear);
      P   : Problem := decay;
      O   : Types.Options;
      Q   : Interfaces.Unsigned_32 := 2;
      function R (X : Long_Float) return Real
      is (Real (X));
      function S (Key : String) return String
      is (Row.Element (Column (Tab, Key)));
      function V (Key : String) return Real
      is (R (Number (S (Key))));
      function Start return C.Vector
      is (case P is
            when oscillator   => [1.0, 0.0],
            when logistic     => [1 => R (0.1)],
            when kepler       => [0.5, 0.0, 0.0, R (M64.Sqrt (3.0))],
            when stiff_linear => [2.0, 0.0],
            when others       => [1 => 1.0]);
      procedure F (T : Real; Y : C.Vector; D : out C.Vector);
      procedure F (T : Real; Y : C.Vector; D : out C.Vector) is
         A  : constant Integer := Y'First;
         R2 : constant Real :=
           (if P = kepler then Y (A) * Y (A) + Y (A + 1) * Y (A + 1) else 1.0);
         R3 : constant Real := R2 * M.Sqrt (R2);
      begin
         D :=
           (case P is
              when decay        => C.Vector'[-Y (A)],
              when oscillator   => [Y (A + 1), -Y (A)],
              when logistic     => [Y (A) * (1.0 - Y (A))],
              when gaussian     => [-(2.0 * T) * Y (A)],
              when kepler       =>
                [Y (A + 2), Y (A + 3), -Y (A) / R3, -Y (A + 1) / R3],
              when stiff_linear =>
                [-501.0 * Y (A) + 500.0 * Y (A + 1),
                 500.0 * Y (A) - 501.0 * Y (A + 1)]);
      end F;
      function Run
        (T0, T1 : Real; Y, Z : C.Vector; N : Natural := 2) return C.Result;
      function Run
        (T0, T1 : Real; Y, Z : C.Vector; N : Natural := 2) return C.Result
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
         T0    : constant Real := V ("t0");
         T1    : constant Real := V ("t1");
         B     : C.Result;
         Got   : Real;
         Text  : constant String := S ("extra");
         First : Positive := Text'First;
         N     : Positive := 1;
         Short : constant Boolean := S ("variant") = "short_work";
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
                (V ("t0"), V ("t1"), Y, Z, 2 * Y'Length - Boolean'Pos (Short));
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
                 (T0,
                  T1,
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
         P := decay;
         Q := 2;
         O := Types.Default_Options;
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
         B := Run (0.0, 0.0, One, Z);
         Assert (not B.Success and then To_String (B.Fault.Name) = "t1", "t1");
         B := Run (0.0, 1.0, One, E);
         Assert (not B.Success and then To_String (B.Fault.Name) = "f0", "f0");
         B := Run (0.0, 1.0, One, Z, 1);
         Assert
           (not B.Success and then To_String (B.Fault.Name) = "work", "work");
         B := Run (R (Number ("nan")), 1.0, One, Z);
         Assert (not B.Success and then To_String (B.Fault.Name) = "t0", "t0");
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
         N : Natural := 0;
      begin
         for Item of Tab.Rows loop
            Row := Item;
            if S ("function") in "error_norm" | "initial_step" | "hermite" then
               if S ("function") = "initial_step" then
                  P := Problem'Value (S ("problem"));
               end if;
               Replay_Row;
               N := N + 1;
            end if;
         end loop;
         Assert (N = 127, "all rows");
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
end Control_Checks;
