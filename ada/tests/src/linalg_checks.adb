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
      Suffix : constant String :=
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
               P    : Pivot_Vector (0 .. N - 1) := [others => 0];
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
      procedure Replay (Path : String; Expected : Natural);
      procedure Replay (Path : String; Expected : Natural) is
         T     : constant Table := Read (Path);
         Count : Natural := 0;
      begin
         for Row of T.Rows loop
            declare
               function S (Key : String) return String
               is (Row.Element (Column (T, Key)));
               Core : constant Boolean :=
                 Path = "tests/fixtures/cases" & Suffix & ".tsv";
               Fn   : constant String := S ("function");
            begin
               if not Core or else Fn = "lu_solve" then
                  declare
                     Extra : constant String :=
                       (if Core then S ("extra") else "");
                     Sep   : constant Natural :=
                       (if Core
                        then Ada.Strings.Fixed.Index (Extra, ";")
                        else 0);
                     Sep2  : constant Natural :=
                       (if Core
                        then Ada.Strings.Fixed.Index (Extra, ";", Sep + 1)
                        else 0);
                     N     : constant Natural :=
                       Natural'Value
                         ((if Core
                           then Extra (Extra'First .. Sep - 1)
                           else S ("n")));
                     A     : Vec :=
                       Parse
                         ((if Core
                           then Extra (Sep + 1 .. Sep2 - 1)
                           else S ("A")));
                     B     : Vec :=
                       Parse
                         ((if Core
                           then Extra (Sep2 + 1 .. Extra'Last)
                           else S ("b")));
                     P     : Pivot_Vector (0 .. N - 1);
                     E     : Result;
                     KL    : constant Natural :=
                       (if Core then 0 else Natural'Value (S ("kl")));
                     KU    : constant Natural :=
                       (if Core then 0 else Natural'Value (S ("ku")));
                     AB    : Vec (0 .. Band_Len (N, KL, KU) - 1) :=
                       [others => Real (Number ("nan"))];
                     Got   : Real := 0.0;
                     Want  : constant String :=
                       S ((if Core then "error" else "o"));
                     Idx   : constant Natural :=
                       Natural'Value (S ((if Core then "index" else "i")));
                  begin
                     if Fn = "band_lu_solve" or else Fn = "band_lu_det" then
                        for I in 0 .. N - 1 loop
                           for J in
                             Integer'Max (0, I - KL)
                             .. Integer'Min (N - 1, I + KU)
                           loop
                              AB (J * (2 * KL + KU + 1) + KL + KU + I - J) :=
                                A (I * N + J);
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
                     elsif Want = "SingularMatrix"
                       and then Fn = "lu_solve_transpose"
                     then
                        P := [others => 0];
                        Lu_Solve_Transpose (A, N, P, B, E);
                     else
                        Lu_Factor (A, N, P, E);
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
                     if Want = "SingularMatrix" then
                        Assert
                          (not E.Success
                           and then E.Fault.Kind
                                    = Ricemath_Ode.Singular_Matrix,
                           "singular fixture");
                        if not Core then
                           Assert (E.Fault.Column = Idx, "singular column");
                        end if;
                     elsif Want = "InvalidInput:a" then
                        Assert
                          (not E.Success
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
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
         Assert (Count = Expected, "fixture count " & Path);
      end Replay;
   begin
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
