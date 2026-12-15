with Ricemath_Ode.Step;
with Ricemath_Ode.Solve;
with Ricemath_Ode.Dense;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded;
with Ricemath_Ode.Control;
with Ricemath_Ode.Hermite;
with Ada.Containers;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Ode.Libm;

package body Fixture_Checks
  with SPARK_Mode => Off  --  Test float arithmetic and bit conversions.
is
   use AUnit.Assertions;
   use Fixture_Reader;
   use type Ada.Containers.Count_Type;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;

   function From64 is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function From32 is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function To32 is new
     Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);

   --  Given each shared table, when read, then counts match TestFixtureTables
   --  in go/ode_test.go and column lookup preserves the header order.
   procedure Tables is
      T64 : constant Table := Read ("tests/fixtures/cases.tsv");
      T32 : constant Table := Read ("tests/fixtures/cases_f32.tsv");
   begin
      Assert (T64.Rows.Length = 1559, "f64 row count");
      Assert (T32.Rows.Length = 1503, "f32 row count");
      for I in T64.Columns.First_Index .. T64.Columns.Last_Index loop
         Assert (Column (T64, T64.Columns.Element (I)) = I, "column f64");
         Assert (Column (T32, T64.Columns.Element (I)) = I, "column f32");
      end loop;
   end Tables;

   --  Given Rust vectors, when exp or scalbn runs, then both types match bits.
   procedure Bits is
      T : constant Table := Read ("ada/tests/data/libm_bits.tsv");
   begin
      Assert (T.Rows.Length = 4220, "all Rust vectors present");
      for Row of T.Rows loop
         declare
            Input  : constant String := Row.Element (2);
            Output : constant String := Row.Element (3);
            Name   : constant String := Row.Element (1);
            N      : constant Integer := Integer'Value (Row.Element (4));
         begin
            if Name = "exp" or else Name = "scalbn" then
               declare
                  X   : constant Long_Float :=
                    From64
                      (Interfaces.Unsigned_64'Value ("16#" & Input & "#"));
                  Y   : constant Long_Float :=
                    From64
                      (Interfaces.Unsigned_64'Value ("16#" & Output & "#"));
                  Got : constant Long_Float :=
                    (if Name = "exp"
                     then Ricemath_Ode.Libm.Exp (X)
                     else Ricemath_Ode.Libm.Scalbn (X, N));
               begin
                  Assert (Same_Bits (Got, Y), Name & " " & Input & N'Image);
               end;
            else
               Assert
                 (Name = "expf" or else Name = "scalbnf", "known function");
               declare
                  X   : constant Float :=
                    From32
                      (Interfaces.Unsigned_32'Value ("16#" & Input & "#"));
                  Y   : constant Float :=
                    From32
                      (Interfaces.Unsigned_32'Value ("16#" & Output & "#"));
                  Got : constant Float :=
                    (if Name = "expf"
                     then Ricemath_Ode.Libm.Exp (X)
                     else Ricemath_Ode.Libm.Scalbn (X, N));
               begin
                  Assert
                    ((Got /= Got and then Y /= Y)
                     or else To32 (Got) = To32 (Y),
                     Name & " " & Input & N'Image);
               end;
            end if;
         end;
      end loop;
   end Bits;

   --  Given malformed fields, when read, then errors identify the row.
   procedure Edges is
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad-row.tsv";
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "x" & ASCII.HT);
      Ada.Text_IO.Close (File);
      declare
         T : constant Table := Read (Path);
      begin
         Assert (T.Rows.Element (1).Element (2) = "", "empty last field");
      end;
      Ada.Text_IO.Open (File, Ada.Text_IO.Append_File, Path);
      Ada.Text_IO.Put_Line (File, "wrong");
      Ada.Text_IO.Close (File);
      begin
         declare
            T : constant Table := Read (Path);
         begin
            Assert (T.Rows.Is_Empty, "bad row accepted");
         end;
         Assert (False, "bad row must raise");
      exception
         when E : Bad_Row =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), Path & ":4:")
               = 1,
               "error names line 4");
      end;
      Assert (Same_Bits (Number ("nan"), Number ("-")), "NaN fields");
      Assert (Number ("inf") > Long_Float'Last, "positive infinity");
      Assert (Number ("-inf") < -Long_Float'Last, "negative infinity");
      Assert (Number ("1.25") = 1.25, "finite field");
      Assert (not Same_Bits (0.0, -0.0), "signed zero bits");
      Assert (Within (1.25, 1.0, 0.125, 1.0, 2.0), "bound included");
      Assert (not Within (1.5, 1.0, 0.125, 1.0, 2.0), "outside bound");
      begin
         Assert (Number ("") = 0.0, "empty field accepted");
         Assert (False, "empty field must raise");
      exception
         when Bad_Row =>
            null;
      end;
      begin
         Assert (Number ("bad") = 0.0, "invalid field accepted");
         Assert (False, "invalid field must raise");
      exception
         when Bad_Row =>
            null;
      end;
   end Edges;
   use Ada.Strings.Unbounded;
   use type Ricemath_Ode.Error_Kind;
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
      subtype Vec is C.Vector;
      package Steps is new Ricemath_Ode.Step (Real, Types, Vec);
      package Solvers is new Ricemath_Ode.Solve (Real, Types, C, Steps);
      package Dense is new Ricemath_Ode.Dense (Real, Types, C, Steps, Solvers);
      package H is new Ricemath_Ode.Hermite (Real, Vec);
      Suffix : constant String :=
        (if Real'Digits = Float'Digits then "_f32" else "");
      Tab    : constant Table :=
        Read ("tests/fixtures/cases" & Suffix & ".tsv");
      Unit   : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Row    : Field_Vectors.Vector;
      type Problem is
        (decay, oscillator, logistic, gaussian, kepler, stiff_linear);
      P      : Problem := decay;
      O      : Types.Options;
      Q      : Interfaces.Unsigned_32 := 2;
      B      : C.Result;
      function R (X : Long_Float) return Real
      is (Real (X));
      function S (Key : String) return String
      is (Row.Element (Column (Tab, Key)));
      function V (Key : String) return Real
      is (R (Number (S (Key))));
      function Start return Vec
      is (case P is
            when oscillator   => [1 => 1.0, 2 => 0.0],
            when logistic     => [1 => R (0.1)],
            when kepler       =>
              [1 => 0.5, 2 => 0.0, 3 => 0.0, 4 => M.Sqrt (3.0)],
            when stiff_linear => [1 => 2.0, 2 => 0.0],
            when others       => [1 => 1.0]);
      procedure F (T : Real; Y : Vec; D : out Vec);
      procedure F (T : Real; Y : Vec; D : out Vec) is
         R2 : constant Real :=
           (if P = kepler then Y (1) * Y (1) + Y (2) * Y (2) else 1.0);
         R3 : constant Real := R2 * M.Sqrt (R2);
      begin
         D :=
           (case P is
              when decay        => Vec'[-Y (1)],
              when oscillator   => [Y (2), -Y (1)],
              when logistic     => [Y (1) * (1.0 - Y (1))],
              when gaussian     => [-(2.0 * T) * Y (1)],
              when kepler       => [Y (3), Y (4), -Y (1) / R3, -Y (2) / R3],
              when stiff_linear =>
                [-501.0 * Y (1) + 500.0 * Y (2),
                 500.0 * Y (1) - 501.0 * Y (2)]);
      end F;
      function Tableau (Name : String) return Steps.Tableau;
      function Tableau (Name : String) return Steps.Tableau is
      begin
         if Name = "bs23" then
            return
              (Count       => 4,
               A           =>
                 (0 => (0 => 0.0, 1 => 0.0, 2 => 0.0, 3 => 0.0),
                  1 => (0 => 1.0 / 2.0, 1 => 0.0, 2 => 0.0, 3 => 0.0),
                  2 => (0 => 0.0, 1 => 3.0 / 4.0, 2 => 0.0, 3 => 0.0),
                  3 =>
                    (0 => 2.0 / 9.0,
                     1 => 1.0 / 3.0,
                     2 => 4.0 / 9.0,
                     3 => 0.0)),
               B           =>
                 (0 => 2.0 / 9.0, 1 => 1.0 / 3.0, 2 => 4.0 / 9.0, 3 => 0.0),
               E           =>
                 (0 => -5.0 / 72.0,
                  1 => 1.0 / 12.0,
                  2 => 1.0 / 9.0,
                  3 => -1.0 / 8.0),
               C           =>
                 (0 => 0.0, 1 => 1.0 / 2.0, 2 => 3.0 / 4.0, 3 => 1.0),
               Order       => 3,
               Error_Order => 2,
               FSAL        => true);
         elsif Name = "dopri5" then
            return
              (Count       => 7,
               A           =>
                 (0 =>
                    (0 => 0.0,
                     1 => 0.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0,
                     6 => 0.0),
                  1 =>
                    (0 => 1.0 / 5.0,
                     1 => 0.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0,
                     6 => 0.0),
                  2 =>
                    (0 => 3.0 / 40.0,
                     1 => 9.0 / 40.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0,
                     6 => 0.0),
                  3 =>
                    (0 => 44.0 / 45.0,
                     1 => -56.0 / 15.0,
                     2 => 32.0 / 9.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0,
                     6 => 0.0),
                  4 =>
                    (0 => 19372.0 / 6561.0,
                     1 => -25360.0 / 2187.0,
                     2 => 64448.0 / 6561.0,
                     3 => -212.0 / 729.0,
                     4 => 0.0,
                     5 => 0.0,
                     6 => 0.0),
                  5 =>
                    (0 => 9017.0 / 3168.0,
                     1 => -355.0 / 33.0,
                     2 => 46732.0 / 5247.0,
                     3 => 49.0 / 176.0,
                     4 => -5103.0 / 18656.0,
                     5 => 0.0,
                     6 => 0.0),
                  6 =>
                    (0 => 35.0 / 384.0,
                     1 => 0.0,
                     2 => 500.0 / 1113.0,
                     3 => 125.0 / 192.0,
                     4 => -2187.0 / 6784.0,
                     5 => 11.0 / 84.0,
                     6 => 0.0)),
               B           =>
                 (0 => 35.0 / 384.0,
                  1 => 0.0,
                  2 => 500.0 / 1113.0,
                  3 => 125.0 / 192.0,
                  4 => -2187.0 / 6784.0,
                  5 => 11.0 / 84.0,
                  6 => 0.0),
               E           =>
                 (0 => 71.0 / 57600.0,
                  1 => 0.0,
                  2 => -71.0 / 16695.0,
                  3 => 71.0 / 1920.0,
                  4 => -17253.0 / 339_200.0,
                  5 => 22.0 / 525.0,
                  6 => -1.0 / 40.0),
               C           =>
                 (0 => 0.0,
                  1 => 1.0 / 5.0,
                  2 => 3.0 / 10.0,
                  3 => 4.0 / 5.0,
                  4 => 8.0 / 9.0,
                  5 => 1.0,
                  6 => 1.0),
               Order       => 5,
               Error_Order => 4,
               FSAL        => true);
         elsif Name = "rkf45" then
            return
              (Count       => 6,
               A           =>
                 (0 =>
                    (0 => 0.0,
                     1 => 0.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0),
                  1 =>
                    (0 => 1.0 / 4.0,
                     1 => 0.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0),
                  2 =>
                    (0 => 3.0 / 32.0,
                     1 => 9.0 / 32.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0),
                  3 =>
                    (0 => 1932.0 / 2197.0,
                     1 => -7200.0 / 2197.0,
                     2 => 7296.0 / 2197.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0),
                  4 =>
                    (0 => 439.0 / 216.0,
                     1 => -8.0,
                     2 => 3680.0 / 513.0,
                     3 => -845.0 / 4104.0,
                     4 => 0.0,
                     5 => 0.0),
                  5 =>
                    (0 => -8.0 / 27.0,
                     1 => 2.0,
                     2 => -3544.0 / 2565.0,
                     3 => 1859.0 / 4104.0,
                     4 => -11.0 / 40.0,
                     5 => 0.0)),
               B           =>
                 (0 => 16.0 / 135.0,
                  1 => 0.0,
                  2 => 6656.0 / 12825.0,
                  3 => 28561.0 / 56430.0,
                  4 => -9.0 / 50.0,
                  5 => 2.0 / 55.0),
               E           =>
                 (0 => 1.0 / 360.0,
                  1 => 0.0,
                  2 => -128.0 / 4275.0,
                  3 => -2197.0 / 75240.0,
                  4 => 1.0 / 50.0,
                  5 => 2.0 / 55.0),
               C           =>
                 (0 => 0.0,
                  1 => 1.0 / 4.0,
                  2 => 3.0 / 8.0,
                  3 => 12.0 / 13.0,
                  4 => 1.0,
                  5 => 1.0 / 2.0),
               Order       => 5,
               Error_Order => 4,
               FSAL        => false);
         elsif Name = "cash_karp" then
            return
              (Count       => 6,
               A           =>
                 (0 =>
                    (0 => 0.0,
                     1 => 0.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0),
                  1 =>
                    (0 => 1.0 / 5.0,
                     1 => 0.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0),
                  2 =>
                    (0 => 3.0 / 40.0,
                     1 => 9.0 / 40.0,
                     2 => 0.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0),
                  3 =>
                    (0 => 3.0 / 10.0,
                     1 => -9.0 / 10.0,
                     2 => 6.0 / 5.0,
                     3 => 0.0,
                     4 => 0.0,
                     5 => 0.0),
                  4 =>
                    (0 => -11.0 / 54.0,
                     1 => 5.0 / 2.0,
                     2 => -70.0 / 27.0,
                     3 => 35.0 / 27.0,
                     4 => 0.0,
                     5 => 0.0),
                  5 =>
                    (0 => 1631.0 / 55296.0,
                     1 => 175.0 / 512.0,
                     2 => 575.0 / 13824.0,
                     3 => 44275.0 / 110_592.0,
                     4 => 253.0 / 4096.0,
                     5 => 0.0)),
               B           =>
                 (0 => 37.0 / 378.0,
                  1 => 0.0,
                  2 => 250.0 / 621.0,
                  3 => 125.0 / 594.0,
                  4 => 0.0,
                  5 => 512.0 / 1771.0),
               E           =>
                 (0 => -277.0 / 64512.0,
                  1 => 0.0,
                  2 => 6925.0 / 370_944.0,
                  3 => -6925.0 / 202_752.0,
                  4 => -277.0 / 14336.0,
                  5 => 277.0 / 7084.0),
               C           =>
                 (0 => 0.0,
                  1 => 1.0 / 5.0,
                  2 => 3.0 / 10.0,
                  3 => 3.0 / 5.0,
                  4 => 1.0,
                  5 => 7.0 / 8.0),
               Order       => 5,
               Error_Order => 4,
               FSAL        => false);
         elsif Name = "rk4" then
            return
              (Count       => 4,
               A           =>
                 (0 => (0 => 0.0, 1 => 0.0, 2 => 0.0, 3 => 0.0),
                  1 => (0 => 1.0 / 2.0, 1 => 0.0, 2 => 0.0, 3 => 0.0),
                  2 => (0 => 0.0, 1 => 1.0 / 2.0, 2 => 0.0, 3 => 0.0),
                  3 => (0 => 0.0, 1 => 0.0, 2 => 1.0, 3 => 0.0)),
               B           =>
                 (0 => 1.0 / 6.0,
                  1 => 1.0 / 3.0,
                  2 => 1.0 / 3.0,
                  3 => 1.0 / 6.0),
               E           => (others => 0.0),
               C           =>
                 (0 => 0.0, 1 => 1.0 / 2.0, 2 => 1.0 / 2.0, 3 => 1.0),
               Order       => 4,
               Error_Order => 0,
               FSAL        => false);
         else
            raise Program_Error with "unknown tableau";
         end if;
      end Tableau;
      procedure Run (T0, T1 : Real; Y, Z : Vec; N : Natural := 2);
      procedure Run (T0, T1 : Real; Y, Z : Vec; N : Natural := 2) is
         W : Vec (1 .. N) := [others => 0.0];
      begin
         C.Initial_Step (F'Access, T0, T1, Y, Z, Q, O, W, B);
      end Run;
      procedure Replay_Row;
      procedure Replay_Row is
         Y     : constant Vec := Start;
         Z     : Vec (Y'Range);
         A     : Vec (1 .. 6) := [others => 0.0];
         Out_Y : Vec (1 .. 1);
         T0    : constant Real := V ("t0");
         T1    : constant Real := V ("t1");
         Got   : Real;
         Text  : constant String := S ("extra");
         First : Positive := Text'First;
         N     : Positive := 1;
         Short : constant Boolean := S ("variant") = "short_work";
         Want  : constant Long_Float := Number (S ("o"));
         Bound : constant Long_Float :=
           Number (S ("k")) * Unit * Number (S ("scale"));
      begin
         O.ATol := V ("atol");
         O.RTol := V ("rtol");
         if S ("function") = "initial_step" then
            F (T0, Y, Z);
            Q :=
              (if Short
               then 2
               else Interfaces.Unsigned_32'Value (S ("variant")));
            Run (T0, T1, Y, Z, 2 * Y'Length - Boolean'Pos (Short));
            if not B.Success then
               Assert (B.Fault.Kind = Ricemath_Ode.Invalid_Input, "kind");
               Assert
                 (S ("error") = "InvalidInput:" & To_String (B.Fault.Name),
                  "input");
               return;
            end if;
            Got := B.Value;
            Assert
              (abs (T1 - T0) >= R (1.0e-7) or else Got = abs (T1 - T0),
               "short span");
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
                 (T0, T1, [A (1)], [A (2)], [A (3)], [A (4)], A (5), Out_Y);
               Got := Out_Y (1);
               if A (5) = T0 or A (5) = T1 then
                  Assert (Got = (if A (5) = T0 then A (1) else A (2)), "ends");
               end if;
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
      --  Given all driver rows, when replayed, then O/X bounds and P counts hold.
      procedure Drivers;
      procedure Drivers is
         N : Natural := 0;
      begin
         for Item of Tab.Rows loop
            Row := Item;
            if S ("function")
               in "step" | "solve" | "solve_with" | "solve_dense"
            then
               P := Problem'Value (S ("problem"));
               declare
                  T      : constant Steps.Tableau := Tableau (S ("method"));
                  Y      : Vec := Start;
                  W      : Vec (1 .. Solvers.Work_Len (T.Count, Y'Length)) :=
                    [others => 0.0];
                  K      : Vec (1 .. T.Count * Y'Length) := [others => 0.0];
                  Z, E   : Vec (Y'Range) := [others => 0.0];
                  B      : Steps.Result;
                  Result : Solvers.Result;
                  Got    : Real := 0.0;
                  Seen   : Natural := 0;
                  function Observe
                    (T0, T1 : Real; Y0, Y1, F0, F1 : Vec) return Boolean;
                  function Observe
                    (T0, T1 : Real; Y0, Y1, F0, F1 : Vec) return Boolean is
                  begin
                     Assert
                       (T1 /= T0
                        and Y0'Length = Y1'Length
                        and F0'Length = F1'Length,
                        "step shape");
                     Seen := Seen + 1;
                     return False;
                  end Observe;
               begin
                  O := Types.Default_Options;
                  if S ("rtol") /= "-" then
                     O.RTol := V ("rtol");
                     O.ATol := V ("atol");
                  end if;
                  if S ("function") = "step" then
                     F (V ("t0"), Y, K (1 .. Y'Length));
                     Steps.Step
                       (T,
                        F'Access,
                        V ("t0"),
                        V ("t1") - V ("t0"),
                        Y,
                        K,
                        Z,
                        E,
                        B);
                     Assert (B.Success, "step succeeds");
                     Got :=
                       (if S ("variant") = "err"
                        then E (Integer'Value (S ("index")) + 1)
                        else Z (Integer'Value (S ("index")) + 1));
                     Result := (Success => True, Value => (others => 0));
                  elsif S ("function") = "solve_dense" then
                     declare
                        Times : Vec (1 .. 100);
                        Count : Natural := 0;
                     begin
                        for Other of Tab.Rows loop
                           if Other.Element (1) = "solve_dense"
                             and then Other.Element (2) = S ("method")
                             and then Other.Element (3) = S ("problem")
                             and then Other.Element (4) = S ("variant")
                             and then Other.Element (7) = S ("rtol")
                             and then Other.Element (11) = "-"
                             and then Other.Element (10) = "0"
                           then
                              Count := Count + 1;
                              Times (Count) := R (Number (Other.Element (9)));
                           end if;
                        end loop;
                        if S ("error") /= "-" then
                           declare
                              Text  : constant String := S ("extra");
                              First : Positive := Text'First;
                           begin
                              for I in Text'Range loop
                                 if Text (I) = ',' then
                                    Count := Count + 1;
                                    Times (Count) :=
                                      R (Number (Text (First .. I - 1)));
                                    First := I + 1;
                                 end if;
                              end loop;
                              Count := Count + 1;
                              Times (Count) :=
                                R (Number (Text (First .. Text'Last)));
                           end;
                        end if;
                        declare
                           Out_Y :
                             Vec
                               (1
                                .. Y'Length
                                   * Count
                                   - Boolean'Pos
                                       (S ("variant") = "short_y_out")) :=
                               [others => 0.0];
                        begin
                           Dense.Solve_Dense
                             (T,
                              F'Access,
                              V ("t0"),
                              Y,
                              Times (1 .. Count),
                              Out_Y,
                              O,
                              W,
                              Result);
                           if Result.Success then
                              for J in 1 .. Count loop
                                 if Times (J) = V ("extra") then
                                    Got :=
                                      Out_Y
                                        ((J - 1)
                                         * Y'Length
                                         + Integer'Value (S ("index"))
                                         + 1);
                                    exit;
                                 end if;
                              end loop;
                           end if;
                        end;
                     end;
                  else
                     if S ("extra") /= "-" then
                        O.Max_Steps := Positive'Value (S ("extra"));
                     end if;
                     Solvers.Solve_With
                       (T,
                        F'Access,
                        V ("t0"),
                        V ("t1"),
                        Y
                          (1
                           .. Y'Length
                              * Boolean'Pos (S ("variant") /= "empty_y")),
                        O,
                        W
                          (1
                           .. W'Length
                              - Boolean'Pos (S ("variant") = "short_work")),
                        Observe'Access,
                        Result);
                     if Result.Success then
                        Got := Y (Integer'Value (S ("index")) + 1);
                        Assert
                          (Seen = Result.Value.Accepted, "observer count");
                     end if;
                  end if;
                  if Result.Success then
                     Assert (S ("error") = "-", "expected error");
                     Assert
                       (Result.Value.Steps
                        = Result.Value.Accepted + Result.Value.Rejected,
                        "stats");
                     declare
                        Want  : constant Long_Float := Number (S ("o"));
                        Bound : constant Long_Float :=
                          Number (S ("k"))
                          * Number (S ("scale"))
                          * (if S ("unit") = "eps" then Unit else 1.0);
                     begin
                        Assert
                          (Within (Long_Float (Got), Want, Bound, 1.0, 1.0),
                           S ("function")
                           & S ("method")
                           & S ("problem")
                           & S ("extra")
                           & " route O");
                        if S ("x") /= "-" then
                           Assert
                             (abs (Long_Float (Got) - Number (S ("x")))
                              <= Bound + abs (Number (S ("x")) - Want),
                              "route X");
                        end if;
                     end;
                     if S ("steps") /= "-" then
                        declare
                           Want : constant Integer :=
                             Integer'Value (S ("steps"));
                        begin
                           Assert
                             (abs (Result.Value.Steps - Want)
                              <= Integer'Max (3, Want / 5),
                              "route P");
                        end;
                     end if;
                  else
                     Assert
                       (S ("error")
                        = (if Result.Fault.Kind = Ricemath_Ode.Invalid_Input
                           then "InvalidInput:" & To_String (Result.Fault.Name)
                           else "TooManySteps"),
                        "error kind and field");
                  end if;
                  N := N + 1;
               end;
            end if;
         end loop;
         Assert
           (N = (if Real'Digits = Float'Digits then 1216 else 1272),
            "all driver rows");
      end Drivers;
      procedure Replay is
         E     : constant Vec := [1 .. 0 => 0.0];
         One   : constant Vec := [1 => 1.0];
         Z     : constant Vec := [1 => 0.0];
         function Y (T : Real) return Real
         is (2.0 * T * T * T - T + 1.0);
         Out_Y : Vec (1 .. 1);
         N     : Natural := 0;
      begin
         Drivers;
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
         P := decay;
         Q := 2;
         O := Types.Default_Options;
         Assert (C.Error_Norm (E, E, E, 1.0, 1.0) = 0.0, "empty norm");
         Run (0.0, 1.0, One, E);
         Assert (To_String (B.Fault.Name) = "f0", "f0");
         Run (R (Number ("nan")), 1.0, One, Z);
         Assert (To_String (B.Fault.Name) = "t0", "t0");
         Run (0.0, 10.0, Z, Z);
         Assert (B.Success and then B.Value = R (1.0e-6), "zero RHS");
         for T of Vec'([1.0, 1.5, 2.25, R (2.9), 3.0]) loop
            H.Evaluate (1.0, 3.0, [2.0], [52.0], [5.0], [53.0], T, Out_Y);
            Assert
              (abs (Out_Y (1) - Y (T))
               <= 64.0 * Real'Model_Epsilon * abs Y (T),
               "cubic");
         end loop;
      end Replay;
   end Checks;
   package C32 is new Checks (Float);
   package C64 is new Checks (Long_Float);
   procedure Control is
   begin
      C32.Replay;
      C64.Replay;
   end Control;
end Fixture_Checks;
