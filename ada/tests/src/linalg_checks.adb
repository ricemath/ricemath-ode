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
      Current : Field_Vectors.Vector;
      T       : Table;
      Core    : Boolean;
      function S (Key : String) return String
      is (Current.Element (Column (T, Key)));
      function Input_Name (E : Result) return String
      is (if not E.Success and then E.Fault.Kind = Ricemath_Ode.Invalid_Input
          then To_String (E.Fault.Name)
          else "");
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
      --  Given oracle rows, when replayed, then bounds and error fields hold.
      procedure Row_Check;
      procedure Row_Check is
         Text : constant String := (if Core then S ("extra") else "");
         I    : constant Natural := Ada.Strings.Fixed.Index (Text, ";");
         J    : constant Natural := Ada.Strings.Fixed.Index (Text, ";", I + 1);
         N    : constant Natural :=
           Natural'Value
             ((if Core then Text (Text'First .. I - 1) else S ("n")));
         A    : Vec :=
           Parse ((if Core then Text (I + 1 .. J - 1) else S ("A")));
         B    : Vec :=
           Parse ((if Core then Text (J + 1 .. Text'Last) else S ("b")));
         P    : Pivots (0 .. N - 1) := [others => 0];
         E    : Result;
         Det  : constant Boolean :=
           not Core and then S ("function") = "lu_det";
         Tr   : constant Boolean :=
           not Core and then S ("function") = "lu_solve_transpose";
         Want : constant String := (if Core then S ("error") else S ("o"));
         Idx  : constant Natural :=
           Natural'Value (S ((if Core then "index" else "i")));
         Got  : Real := 0.0;
      begin
         Lu_Factor (A, N, P, E);
         if E.Success then
            if Det then
               E := Lu_Det (A, N, P);
            elsif Tr then
               Lu_Solve_Transpose (A, N, P, B, E);
            else
               Lu_Solve (A, N, P, B, E);
            end if;
            if E.Success then
               Got := (if Det then E.Value else B (Idx));
            end if;
         end if;
         if Want = "SingularMatrix" then
            Assert
              (not E.Success
               and then E.Fault.Kind = Ricemath_Ode.Singular_Matrix,
               "singular fixture");
         elsif not E.Success then
            Assert (Want = "InvalidInput:" & Input_Name (E), "input fixture");
         else
            Assert
              (Within
                 (Long_Float (Got),
                  Number (S ("o")),
                  Long_Float (Real'Model_Epsilon),
                  Number (S ("scale")),
                  Number (S ("k"))),
               "fixture bound");
         end if;
      end Row_Check;
      procedure Replay (Path : String; Fn : String; Expected : Natural);
      procedure Replay (Path : String; Fn : String; Expected : Natural) is
         Count : Natural := 0;
      begin
         T := Read (Path);
         Core := Ada.Strings.Fixed.Index (Path, "cases") /= 0;
         for Row of T.Rows loop
            Current := Row;
            if S ("function") = Fn then
               Row_Check;
               Count := Count + 1;
            end if;
         end loop;
         Assert (Count = Expected, "fixture count " & Path);
      end Replay;
      --  Given rcond rows, when replayed, then estimates meet the bound.
      procedure Rcond_Replay (Path : String);
      procedure Rcond_Replay (Path : String) is
         Count : Natural := 0;
      begin
         T := Read (Path);
         for Row of T.Rows loop
            Current := Row;
            declare
               N    : constant Natural := Natural'Value (S ("n"));
               A    : Vec := Parse (S ("A"));
               Norm : constant Real := Real (Number (S ("anorm")));
               P    : Pivots (0 .. N - 1) := [others => 0];
               W    : constant Vec (0 .. 2 * N - 1) := [others => 0.0];
               R    : Result;
            begin
               if S ("x") = "-" then
                  if S ("case") = "pivots" then
                     P := [others => N];
                  end if;
                  R :=
                    Lu_Rcond1
                      (A,
                       N,
                       P,
                       Norm,
                       (if S ("case") = "work" then W (1 .. 0) else W));
                  Assert (Input_Name (R) = S ("o"), "rcond input " & S ("o"));
               else
                  R := Matrix_Norm1 (A, N);
                  Assert (R.Success, "rcond norm");
                  Lu_Factor (A, N, P, R);
                  Assert (R.Success, "rcond factor");
                  R := Lu_Rcond1 (A, N, P, Norm, W);
                  Assert
                    (R.Success
                     and then Within
                                (Long_Float (R.Value),
                                 Number (S ("o")),
                                 Long_Float (Real'Model_Epsilon),
                                 Number (S ("scale")),
                                 Number (S ("k"))),
                     "rcond bound " & S ("case"));
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Assert (Count = 30, "rcond count");
      end Rcond_Replay;
      --  Given edge inputs, when called, then errors and results match Rust.
      procedure Edges;
      procedure Edges is
         A : Vec (0 .. 8) := [2.0, 1.0, 1.0, 4.0, -6.0, 0.0, -2.0, 7.0, 2.0];
         P : Pivots (5 .. 7);
         E : Result;
         B : Vec (0 .. 2) := [5.0, -2.0, 9.0];
      begin
         Lu_Factor (A, 3, P, E);
         Assert (E.Success and then P = [1, 1, 2], "pivot tie");
         Lu_Solve (A, 3, P, B, E);
         Assert
           (E.Success
            and then abs (2.0 * B (0) + B (1) + B (2) - 5.0)
                     < 64.0 * Real'Model_Epsilon,
            "residual");
         for N of Pivots'[0, 2, Natural'Last] loop
            E := Lu_Det (Vec'[1.0], N, Pivots'[0]);
            Assert
              (Input_Name (E) = (if N = 0 then "n" else "a"), "input error");
         end loop;
         Lu_Solve (Vec'[0.0, 0.0, 0.0, 0.0], 2, Pivots'[0, 1], B, E);
         Assert (not E.Success and then E.Fault.Column = 0, "zero diagonal");
         Lu_Solve (Vec'[1.0], 1, Pivots'[1], B, E);
         Assert (Input_Name (E) = "pivots", "pivot range");
         E := Matrix_Norm1 (Vec'[Real (Number ("nan"))], 1);
         Assert (E.Success and then E.Value /= E.Value, "NaN norm");
         E := Matrix_Norm1 (Vec'[1.0, -2.0, 3.0, 4.0], 2);
         Assert (E.Success and then E.Value = 6.0, "norm1");
      end Edges;
      --  Given band rows, when replayed, then solves and determinants meet
      --  the bound and the singular rows return Singular_Matrix.
      procedure Band_Replay (Path : String; Fn : String; Expected : Natural);
      procedure Band_Replay (Path : String; Fn : String; Expected : Natural) is
         Count : Natural := 0;
      begin
         T := Read (Path);
         for Row of T.Rows loop
            Current := Row;
            if S ("function") = Fn then
               declare
                  N     : constant Natural := Natural'Value (S ("n"));
                  Kl    : constant Natural := Natural'Value (S ("kl"));
                  Ku    : constant Natural := Natural'Value (S ("ku"));
                  A     : constant Vec := Parse (S ("A"));
                  Width : constant Natural := 2 * Kl + Ku + 1;
                  Ab    : Vec (0 .. N * Width - 1) :=
                    [others => Real (Number ("nan"))];
                  B     : Vec := Parse (S ("b"));
                  P     : Pivots (0 .. N - 1) := [others => 0];
                  E     : Result;
                  Got   : Real := 0.0;
               begin
                  for R in 0 .. N - 1 loop
                     for C in
                       Natural'Max (R, Kl) - Kl .. Natural'Min (N - 1, R + Ku)
                     loop
                        Ab ((Kl + Ku + R - C) + C * Width) := A (R * N + C);
                     end loop;
                  end loop;
                  Band_Lu_Factor (Ab, N, Kl, Ku, P, E);
                  if E.Success then
                     if Fn = "band_lu_det" then
                        E := Band_Lu_Det (Ab, N, Kl, Ku, P);
                        Got := E.Value;
                     else
                        Band_Lu_Solve (Ab, N, Kl, Ku, P, B, E);
                        Got := B (Natural'Value (S ("i")));
                     end if;
                  end if;
                  if S ("o") = "SingularMatrix" then
                     Assert
                       (not E.Success
                        and then E.Fault.Kind = Ricemath_Ode.Singular_Matrix,
                        "band singular fixture");
                  else
                     Assert (E.Success, "band status");
                     Assert
                       (Within
                          (Long_Float (Got),
                           Number (S ("o")),
                           Long_Float (Real'Model_Epsilon),
                           Number (S ("scale")),
                           Number (S ("k"))),
                        "band fixture bound");
                  end if;
               end;
               Count := Count + 1;
            end if;
         end loop;
         Assert (Count = Expected, "band fixture count " & Path);
      end Band_Replay;
      --  Given invalid band input, when a band function runs, then the error
      --  names the argument.
      procedure Band_Edges;
      procedure Band_Edges is
         Ab : Vec := [1.0, 2.0, 3.0];
         B  : Vec := [1.0];
         P  : Pivots := [0];
         E  : Result;
      begin
         Band_Lu_Factor (Ab, 0, 0, 0, P, E);
         Assert (Input_Name (E) = "n", "band factor n");
         Band_Lu_Factor (Ab, 2, 1, 1, P, E);
         Assert (Input_Name (E) = "ab", "band factor ab");
         Band_Lu_Solve (Ab, 1, 0, 0, [1], B, E);
         Assert (Input_Name (E) = "pivots", "band solve pivots");
         E := Band_Lu_Det (Ab, 0, 0, 0, P);
         Assert (Input_Name (E) = "n", "band det n");
         E := Band_Lu_Det (Ab, Natural'Last, Natural'Last, 0, P);
         Assert (Input_Name (E) = "ab", "band det overflow");
      end Band_Edges;
   begin
      Edges;
      Band_Edges;
      Band_Replay
        ("tests/data/band_lu" & Suffix & ".tsv", "band_lu_solve", 414);
      Band_Replay ("tests/data/lu_extras" & Suffix & ".tsv", "band_lu_det", 2);
      Replay ("tests/fixtures/cases" & Suffix & ".tsv", "lu_solve", 17);
      Replay ("tests/data/lu_extras" & Suffix & ".tsv", "lu_det", 14);
      Replay
        ("tests/data/lu_extras" & Suffix & ".tsv", "lu_solve_transpose", 68);
      Rcond_Replay ("tests/data/lu_rcond" & Suffix & ".tsv");
   end Check;
   procedure Single is new Check (Float);
   procedure Double is new Check (Long_Float);
   procedure Run is
   begin
      Single;
      Double;
   end Run;
end Linalg_Checks;
