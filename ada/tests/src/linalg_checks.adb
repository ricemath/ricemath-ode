with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Fixture_Reader;        use Fixture_Reader;
with Ricemath_Ode.Linalg;

package body Linalg_Checks is
   generic
      type Real is digits <>;
   procedure Check;
   procedure Check is
      use type Ricemath_Ode.Error_Kind;
      package Types is new Ricemath_Ode.Generic_Types (Real);
      type Vec is array (Integer range <>) of Real;
      package L is new Ricemath_Ode.Linalg (Real, Types, Vec);
      use L;
      Suffix  : constant String :=
        (if Real'Digits = Float'Digits then "_f32" else "");
      function Parse (Text : String) return Vec;
      function Parse (Text : String) return Vec is
         V     : Vec (0 .. Text'Length) := [others => 0.0];
         First : Integer := Text'First;
         N     : Natural := 0;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               V (N) := Real (Number (Text (First .. I - 1)));
               N := N + 1;
               First := I + 1;
            end if;
         end loop;
         return V (0 .. N - 1);
      end Parse;
      --  Given oracle rows, when replayed, then row bounds hold.
      procedure Conditions;
      procedure Conditions is
         T     : constant Table :=
           Read ("tests/data/lu_rcond" & Suffix & ".tsv");
         Count : Natural := 0;
      begin
         for Row of T.Rows loop
            declare
               function S (Key : String) return String
               is (Row.Element (Column (T, Key)));
               N    : constant Natural := Natural'Value (S ("n"));
               A    : Vec := Parse (S ("A"));
               P    : Pivots (0 .. N - 1) := [others => 0];
               W    : Vec (0 .. 2 * N - 1);
               E    : Result;
               Norm : Result;
            begin
               if S ("x") = "-" then
                  if S ("case") = "pivots" then
                     P := [others => N];
                  end if;
                  E :=
                    Lu_Rcond1
                      (A,
                       N,
                       P,
                       Real (Number (S ("anorm"))),
                       W (0 .. (if S ("case") = "work" then -1 else W'Last)));
                  Assert
                    (not E.Success
                     and then E.Fault.Kind = Ricemath_Ode.Invalid_Input
                     and then To_String (E.Fault.Name) = S ("o"),
                     "condition error");
               else
                  Norm := Matrix_Norm1 (A, N);
                  Assert
                    (Norm.Success
                     and then Within
                                (Long_Float (Norm.Value),
                                 Number (S ("anorm")),
                                 Long_Float (Real'Model_Epsilon),
                                 Number (S ("anorm")),
                                 8.0),
                     "matrix norm");
                  Lu_Factor (A, N, P, E);
                  Assert (E.Success, "condition factor");
                  E := Lu_Rcond1 (A, N, P, Norm.Value, W);
                  Assert
                    (E.Success
                     and then Within
                                (Long_Float (E.Value),
                                 Number (S ("o")),
                                 Long_Float (Real'Model_Epsilon),
                                 Number (S ("scale")),
                                 Number (S ("k"))),
                     "condition bound");
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Assert (Count = 30, "condition row count");
      end Conditions;
      Current : Field_Vectors.Vector;
      T       : Table;
      Core    : Boolean;
      function S (Key : String) return String
      is (Current.Element (Column (T, Key)));
      procedure Row_Check;
      procedure Row_Check is
         Text : constant String := (if Core then S ("extra") else "0;0;0");
         I    : constant Natural := Ada.Strings.Fixed.Index (Text, ";");
         J    : constant Natural := Ada.Strings.Fixed.Index (Text, ";", I + 1);
         N    : constant Natural :=
           Natural'Value
             ((if Core then Text (Text'First .. I - 1) else S ("n")));
         KL   : constant Natural :=
           (if Core then 0 else Natural'Value (S ("kl")));
         KU   : constant Natural :=
           (if Core then 0 else Natural'Value (S ("ku")));
         A    : Vec :=
           Parse ((if Core then Text (I + 1 .. J - 1) else S ("A")));
         B    : Vec :=
           Parse ((if Core then Text (J + 1 .. Text'Last) else S ("b")));
         P    : Pivots (0 .. N - 1) := [others => 0];
         Fn   : constant String := S ("function");
         Want : constant String := S ((if Core then "error" else "o"));
         Idx  : constant Natural :=
           Natural'Value (S ((if Core then "index" else "i")));
         AB   : Vec (0 .. Band_Len (N, KL, KU) - 1) :=
           [others => Real (Number ("nan"))];
         E    : Result;
         Got  : Real := 0.0;
         procedure Compute;
         procedure Compute is
         begin
            if Fn = "band_lu_solve" or else Fn = "band_lu_det" then
               for R in 0 .. N - 1 loop
                  for C in
                    Integer'Max (0, R - KL) .. Integer'Min (N - 1, R + KU)
                  loop
                     AB (C * (2 * KL + KU + 1) + KL + KU + R - C) :=
                       A (R * N + C);
                  end loop;
               end loop;
               Band_Lu_Factor (AB, N, KL, KU, P, E);
               if E.Success then
                  if Fn = "band_lu_det" then
                     E := Band_Lu_Det (AB, N, KL, KU, P);
                     Got := E.Value;
                  else
                     Band_Lu_Solve (AB, N, KL, KU, P, B, E);
                     Got := B (Idx);
                  end if;
               end if;
            else
               E := (Success => True, Value => 0.0);
               if Want /= "SingularMatrix" or else Fn /= "lu_solve_transpose"
               then
                  Lu_Factor (A, N, P, E);
               end if;
               if E.Success then
                  if Fn = "lu_det" then
                     E := Lu_Det (A, N, P);
                     Got := E.Value;
                  elsif Fn = "lu_solve_transpose" then
                     Lu_Solve_Transpose (A, N, P, B, E);
                     Got := B (Idx);
                  else
                     Lu_Solve (A, N, P, B, E);
                     Got := B (Idx);
                  end if;
               end if;
            end if;
         end Compute;
      begin
         Compute;
         if Want = "SingularMatrix" then
            Assert
              (not E.Success
               and then E.Fault.Kind = Ricemath_Ode.Singular_Matrix,
               "singular fixture");
            if not Core then
               Assert (E.Fault.Column = Idx, "singular column");
            end if;
         elsif Want = "InvalidInput:a" then
            Assert
              (not E.Success
               and then E.Fault.Kind = Ricemath_Ode.Invalid_Input
               and then To_String (E.Fault.Name) = "a",
               "short fixture");
         else
            Assert (E.Success, "fixture success " & Fn);
            Assert
              (Within
                 (Long_Float (Got),
                  Number (S ("o")),
                  Long_Float (Real'Model_Epsilon),
                  Number (S ("scale")),
                  Number (S ("k"))),
               "fixture bound " & Fn);
         end if;
      end Row_Check;
      procedure Replay (Path : String; Expected : Natural);
      procedure Replay (Path : String; Expected : Natural) is
         Count : Natural := 0;
      begin
         T := Read (Path);
         Core := Ada.Strings.Fixed.Index (Path, "cases") /= 0;
         for Row of T.Rows loop
            Current := Row;
            if not Core or else S ("function") = "lu_solve" then
               Row_Check;
               Count := Count + 1;
            end if;
         end loop;
         Assert (Count = Expected, "fixture count " & Path);
      end Replay;
      procedure Edges;
      procedure Edges is
         A  : Vec (0 .. 8) := [2.0, 1.0, 1.0, 4.0, -6.0, 0.0, -2.0, 7.0, 2.0];
         P  : Pivots (5 .. 7);
         E  : Result;
         B  : Vec (0 .. 2) := [5.0, -2.0, 9.0];
         AA : Vec (0 .. 4) := [2.0, 1.0, 4.0, 3.0, 99.0];
         PP : Pivots (0 .. 2) := [0, 0, Natural'Last];
         BB : Vec (0 .. 2) := [3.0, 7.0, 99.0];
         W  : Vec (0 .. 2) := [others => 99.0];
         procedure Bad (R : Result; Name : String);
         procedure Bad (R : Result; Name : String) is
         begin
            Assert
              (not R.Success
               and then R.Fault.Kind = Ricemath_Ode.Invalid_Input
               and then To_String (R.Fault.Name) = Name,
               "input " & Name);
         end Bad;
      begin
         Lu_Factor (A, 3, P, E);
         Assert (E.Success and then P = [1, 1, 2], "pivot tie");
         Lu_Solve (A, 3, P, B, E);
         Assert (E.Success, "pivot solve");
         Assert
           (abs (2.0 * B (0) + B (1) + B (2) - 5.0)
            < 64.0 * Real'Model_Epsilon,
            "residual");
         Lu_Factor (AA, 2, PP, E);
         for K in 1 .. 2 loop
            BB := [Real (3 * K), Real (7 * K), 99.0];
            Lu_Solve (AA, 2, PP, BB, E);
            Assert
              (E.Success and then BB = [Real (K), Real (K), 99.0],
               "reused factors");
         end loop;
         Assert
           (AA (4) = 99.0 and then PP (2) = Natural'Last, "trailing factors");
         for N of Pivots'[0, 2, Natural'Last] loop
            E := Lu_Det (Vec'[1.0], N, Pivots'[0]);
            Bad (E, (if N = 0 then "n" else "a"));
         end loop;
         for K in 0 .. 2 loop
            Lu_Solve (Vec'[0.0, 0.0, 0.0, 0.0], 2, Pivots'[0, 1], BB, E);
            Assert
              (not E.Success and then E.Fault.Column = 0, "zero diagonal");
            Lu_Solve (AA, 2, PP (0 .. K - 1), BB, E);
            if K < 2 then
               Bad (E, "pivots");
            end if;
         end loop;
         Lu_Solve (AA, 2, Pivots'[0, 2], BB, E);
         Bad (E, "pivots");
         Lu_Solve (AA, 2, PP, BB (0 .. 0), E);
         Bad (E, "b");
         E := Lu_Rcond1 (Vec'[2.0, 99.0], 1, Pivots'[0, Natural'Last], 2.0, W);
         Assert
           (E.Success and then E.Value = 1.0 and then W (2) = 99.0,
            "condition trailing");
         B := [1.0, 0.0, 2.0];
         Band_Lu_Solve (Vec'[1.0, 0.0], 2, 0, 0, Pivots'[0, 1], B, E);
         Assert
           (not E.Success
            and then E.Fault.Column = 1
            and then B = [1.0, 0.0, 2.0],
            "band singular unchanged");
         Band_Lu_Solve (AA, 2, 0, 0, Pivots'[0, 2], B (0 .. 0), E);
         Bad (E, "pivots");
         Assert
           (Band_Len (0, 2, 1) = 0
            and then Band_Len (2, Natural'Last, 0) = Natural'Last,
            "saturated band");
      end Edges;
   begin
      Edges;
      Conditions;
      Replay ("tests/fixtures/cases" & Suffix & ".tsv", 17);
      Replay ("tests/data/band_lu" & Suffix & ".tsv", 414);
      Replay ("tests/data/lu_extras" & Suffix & ".tsv", 84);
   end Check;
   procedure Single is new Check (Float);
   procedure Double is new Check (Long_Float);
   procedure Run is
   begin
      Single;
      Double;
   end Run;
end Linalg_Checks;
