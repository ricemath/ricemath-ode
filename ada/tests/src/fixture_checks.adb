with Ricemath_Ode.Event;
with Ricemath_Ode.Fixed;
with Ricemath_Ode.Rosenbrock23;
with Ricemath_Ode.Radau5;
with Ricemath_Ode.Bdf;
with Ricemath_Ode.Dae;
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
      --  Elementary functions supply the generic scalar math.
      package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package C is new Ricemath_Ode.Control (Real, Types, M.Sqrt, M."**");
      subtype Vec is C.Vector;
      use type C.Vector;
      use type Ricemath_Ode.Stats;
      package Steps is new Ricemath_Ode.Step (Real, Types, Vec);
      package Solvers is new Ricemath_Ode.Solve (Real, Types, C, Steps);
      package Dense is new Ricemath_Ode.Dense (Real, Types, C, Steps, Solvers);
      package Events is new Ricemath_Ode.Event (Real, Solvers);
      package Fixed is new Ricemath_Ode.Fixed (Real, Solvers);
      package Rosen is new Ricemath_Ode.Rosenbrock23 (Real, Types, Vec);
      package Rad is new Ricemath_Ode.Radau5 (Real, Types, Vec);
      package Bd is new Ricemath_Ode.Bdf (Real, Types, Vec);
      package H is new Ricemath_Ode.Hermite (Real, Vec);
      Suffix   : constant String :=
        (if Real'Digits = Float'Digits then "_f32" else "");
      Tab      : constant Table :=
        Read ("tests/fixtures/cases" & Suffix & ".tsv");
      Unit     : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Row      : Field_Vectors.Vector;
      type Problem is
        (decay,
         oscillator,
         logistic,
         gaussian,
         kepler,
         stiff_linear,
         cubic,
         pr);
      P        : Problem := decay;
      Calls    : Natural := 0;
      O        : Types.Options;
      Q        : Interfaces.Unsigned_32 := 2;
      B        : C.Result;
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
            when cubic | pr   => [1 => 0.0],
            when kepler       =>
              [1 => 0.5, 2 => 0.0, 3 => 0.0, 4 => M.Sqrt (3.0)],
            when stiff_linear => [1 => 2.0, 2 => 0.0],
            when others       => [1 => 1.0]);
      procedure F (T : Real; Y : Vec; D : out Vec);
      procedure F (T : Real; Y : Vec; D : out Vec) is
         A  : constant Vec (1 .. Y'Length) := Y;
         R2 : constant Real :=
           (if P = kepler then A (1) * A (1) + A (2) * A (2) else 1.0);
         R3 : constant Real := R2 * M.Sqrt (R2);
      begin
         Calls := Calls + 1;
         D :=
           (case P is
              when pr           =>
                [-10000.0 * (A (1) - M.Sin (T)) + M.Cos (T)],
              when decay        => Vec'[-A (1)],
              when cubic        => [3.0 * T * T],
              when oscillator   => [A (2), -A (1)],
              when logistic     => [A (1) * (1.0 - A (1))],
              when gaussian     => [-(2.0 * T) * A (1)],
              when kepler       => [A (3), A (4), -A (1) / R3, -A (2) / R3],
              when stiff_linear =>
                [-501.0 * A (1) + 500.0 * A (2),
                 500.0 * A (1) - 501.0 * A (2)]);
      end F;
      function Tableau (Name : String) return Steps.Tableau;
      function Values (Text : String) return Steps.Coefficients;
      function Values (Text : String) return Steps.Coefficients is
         Result : Steps.Coefficients (1 .. 49) := [others => 0.0];
         Count  : Natural := 0;
         First  : Positive := Text'First;
         procedure Add (Last : Natural);
         procedure Add (Last : Natural) is
            Fraction : constant String := Text (First .. Last);
            Slash    : constant Natural :=
              Ada.Strings.Fixed.Index (Fraction, "/");
         begin
            Count := Count + 1;
            Result (Count) :=
              (if Slash = 0
               then Number (Fraction)
               else
                 Number (Fraction (Fraction'First .. Slash - 1))
                 / Number (Fraction (Slash + 1 .. Fraction'Last)));
         end Add;
      begin
         for I in Text'Range loop
            if Text (I) = ',' then
               Add (I - 1);
               First := I + 1;
            end if;
         end loop;
         Add (Text'Last);
         return Result (1 .. Count);
      end Values;
      type Table_Info is record
         N, Order, Q : Positive;
         FSAL        : Boolean;
      end record;
      function Make
        (Info : Table_Info; A, B, E, C : String) return Steps.Tableau;
      function Make
        (Info : Table_Info; A, B, E, C : String) return Steps.Tableau
      is
         Flat : constant Steps.Coefficients := Values (A);
         T    : Steps.Tableau (Info.N);
      begin
         for I in 1 .. Info.N loop
            for J in 1 .. Info.N loop
               T.A (I, J) := Flat ((I - 1) * Info.N + J);
            end loop;
         end loop;
         T.B := Values (B);
         T.E := Values (E);
         T.C := Values (C);
         T.Order := Info.Order;
         T.Error_Order := Info.Q - 1;
         T.FSAL := Info.FSAL;
         return T;
      end Make;
      function Tableau (Name : String) return Steps.Tableau is
      begin
         if Name = "bs23" then
            return
              Make
                ((4, 3, 3, True),
                 "0.0,0.0,0.0,0.0,1.0/2.0,0.0,0.0,0.0,0.0,3.0/4.0,"
                 & "0.0,0.0,2.0/9.0,1.0/3.0,4.0/9.0,0.0",
                 "2.0/9.0,1.0/3.0,4.0/9.0,0.0",
                 "-5.0/72.0,1.0/12.0,1.0/9.0,-1.0/8.0",
                 "0.0,1.0/2.0,3.0/4.0,1.0");
         elsif Name = "dopri5" then
            return
              Make
                ((7, 5, 5, True),
                 "0.0,0.0,0.0,0.0,0.0,0.0,0.0,1.0/5.0,0.0,0.0,0.0,"
                 & "0.0,0.0,0.0,3.0/40.0,9.0/40.0,0.0,0.0,0.0,0.0,"
                 & "0.0,44.0/45.0,-56.0/15.0,32.0/9.0,0.0,0.0,0.0,"
                 & "0.0,19372.0/6561.0,-25360.0/2187.0,"
                 & "64448.0/6561.0,-212.0/729.0,0.0,0.0,0.0,"
                 & "9017.0/3168.0,-355.0/33.0,46732.0/5247.0,"
                 & "49.0/176.0,-5103.0/18656.0,0.0,0.0,35.0/384.0,"
                 & "0.0,500.0/1113.0,125.0/192.0,-2187.0/6784.0,"
                 & "11.0/84.0,0.0",
                 "35.0/384.0,0.0,500.0/1113.0,125.0/192.0,"
                 & "-2187.0/6784.0,11.0/84.0,0.0",
                 "71.0/57600.0,0.0,-71.0/16695.0,71.0/1920.0,"
                 & "-17253.0/339_200.0,22.0/525.0,-1.0/40.0",
                 "0.0,1.0/5.0,3.0/10.0,4.0/5.0,8.0/9.0,1.0,1.0");
         elsif Name = "rkf45" then
            return
              Make
                ((6, 5, 5, False),
                 "0.0,0.0,0.0,0.0,0.0,0.0,1.0/4.0,0.0,0.0,0.0,0.0,"
                 & "0.0,3.0/32.0,9.0/32.0,0.0,0.0,0.0,0.0,"
                 & "1932.0/2197.0,-7200.0/2197.0,7296.0/2197.0,0.0,"
                 & "0.0,0.0,439.0/216.0,-8.0,3680.0/513.0,"
                 & "-845.0/4104.0,0.0,0.0,-8.0/27.0,2.0,"
                 & "-3544.0/2565.0,1859.0/4104.0,-11.0/40.0,0.0",
                 "16.0/135.0,0.0,6656.0/12825.0,28561.0/56430.0,"
                 & "-9.0/50.0,2.0/55.0",
                 "1.0/360.0,0.0,-128.0/4275.0,-2197.0/75240.0,"
                 & "1.0/50.0,2.0/55.0",
                 "0.0,1.0/4.0,3.0/8.0,12.0/13.0,1.0,1.0/2.0");
         elsif Name = "cash_karp" then
            return
              Make
                ((6, 5, 5, False),
                 "0.0,0.0,0.0,0.0,0.0,0.0,1.0/5.0,0.0,0.0,0.0,0.0,"
                 & "0.0,3.0/40.0,9.0/40.0,0.0,0.0,0.0,0.0,3.0/10.0,"
                 & "-9.0/10.0,6.0/5.0,0.0,0.0,0.0,-11.0/54.0,5.0/2.0,"
                 & "-70.0/27.0,35.0/27.0,0.0,0.0,1631.0/55296.0,"
                 & "175.0/512.0,575.0/13824.0,44275.0/110_592.0,"
                 & "253.0/4096.0,0.0",
                 "37.0/378.0,0.0,250.0/621.0,125.0/594.0,0.0,"
                 & "512.0/1771.0",
                 "-277.0/64512.0,0.0,6925.0/370_944.0,"
                 & "-6925.0/202_752.0,-277.0/14336.0,277.0/7084.0",
                 "0.0,1.0/5.0,3.0/10.0,3.0/5.0,1.0,7.0/8.0");
         elsif Name = "euler" then
            return Fixed.Euler;
         elsif Name = "midpoint" then
            return Fixed.Midpoint;
         elsif Name = "heun" then
            return Fixed.Heun;
         elsif Name = "ralston" then
            return Fixed.Ralston;
         elsif Name = "ssprk3" then
            return Fixed.SSPRK3;
         elsif Name = "rk38" then
            return Fixed.RK38;
         elsif Name = "rk4" then
            return Fixed.RK4;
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
      --  Given driver rows, when replayed, then O/X bounds and P counts hold.
      procedure Dense_Row
        (T      : Steps.Tableau;
         Y, W   : in out Vec;
         Got    : out Real;
         Result : out Solvers.Result);
      procedure Check_Result
        (T : Steps.Tableau; Got : Real; Result : Solvers.Result);
      procedure Dense_Row
        (T      : Steps.Tableau;
         Y, W   : in out Vec;
         Got    : out Real;
         Result : out Solvers.Result) is
      begin
         Got := 0.0;
         declare
            Times : Vec (1 .. 100);
            Count : Natural := 0;
         begin
            for Other of Tab.Rows loop
               if S ("error") = "-"
                 and then Other.Element (5) = S ("t0")
                 and then Other.Element (6) = S ("t1")
                 and then Other.Element (8) = S ("atol")
                 and then Other.Element (1) = "solve_dense"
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
                        Times (Count) := R (Number (Text (First .. I - 1)));
                        First := I + 1;
                     end if;
                  end loop;
                  Count := Count + 1;
                  Times (Count) := R (Number (Text (First .. Text'Last)));
               end;
            end if;
            declare
               Out_Y :
                 Vec
                   (1
                    .. Y'Length
                       * Count
                       - Boolean'Pos (S ("variant") = "short_y_out")) :=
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
      end Dense_Row;
      procedure Check_Result
        (T : Steps.Tableau; Got : Real; Result : Solvers.Result) is
      begin
         if Result.Success then
            Assert
              (Calls
               = (if S ("function") = "step"
                  then T.Count
                  else Result.Value.Evaluations),
               "RHS count");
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
                  Want : constant Integer := Integer'Value (S ("steps"));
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
                  elsif Result.Fault.Kind = Ricemath_Ode.Too_Many_Steps
                  then "TooManySteps"
                  else "unexpected error kind"),
               "error kind and field");
         end if;
      end Check_Result;
      --  Given event rows, when g changes sign, then Hermite locates its zero.
      Directed : Boolean := False;
      function G (Unused_T : Real; Y : Vec) return Real
      is (if P in decay | logistic
          then Y (Y'First) - 0.5
          elsif P = kepler and then Directed
          then Y (Y'First + 1)
          else Y (Y'First));
      procedure Event_Fixed_Row
        (T   : Steps.Tableau;
         Y   : in out Vec;
         Got : out Real;
         B   : out Solvers.Result);
      procedure Event_Fixed_Row
        (T   : Steps.Tableau;
         Y   : in out Vec;
         Got : out Real;
         B   : out Solvers.Result)
      is
         W     : Vec (1 .. Fixed.Richardson_Work_Len (T.Count, Y'Length));
         E     : Events.Result;
         Err   : Vec (Y'Range);
         Count : Interfaces.Unsigned_32 := 1;
         TT    : Steps.Tableau := T;
         Bad   : constant String := S ("error");
         A     : constant Real := V ("t0");
         Z     : constant Real := V ("t1");
         Index : constant Integer :=
           (if S ("index") = "-" then 1 else Integer'Value (S ("index")) + 1);
         EO    : Events.Event_Options := Events.New_Event_Options (O);
         L, LE : Natural;
      begin
         Got := 0.0;
         if S ("function")
            in "solve_fixed" | "fixed_tableaus" | "fixed_richardson"
         then
            Count := Interfaces.Unsigned_32'Value (S ("extra"));
            if Bad = "InvalidInput:steps"
              and then S ("function") = "fixed_richardson"
            then
               Count := Interfaces.Unsigned_32'Last;
            elsif Bad = "InvalidInput:tableau" then
               TT.Order := 0;
            end if;
            L :=
              (if S ("function") = "fixed_richardson"
               then W'Length
               else Solvers.Work_Len (T.Count, Y'Length))
              - Boolean'Pos (Bad = "InvalidInput:work");
            LE := Err'Length * Boolean'Pos (Bad /= "InvalidInput:err");
            if S ("function") = "fixed_richardson" then
               Fixed.Solve_Fixed_Richardson
                 (TT, F'Access, A, Z, Count, Y, Err (1 .. LE), W (1 .. L), B);
            else
               Fixed.Solve_Fixed (T, F'Access, A, Z, Count, Y, W (1 .. L), B);
            end if;
            if B.Success then
               Got :=
                 (if S ("variant") = "err" then Err (Index) else Y (Index));
               Assert
                 (B.Value.Steps
                  = Natural (Count)
                    * (if S ("function") = "fixed_richardson" then 3 else 1)
                  and then B.Value.Accepted = B.Value.Steps,
                  "fixed counters");
            end if;
         else
            Directed := S ("function") = "event_dir";
            if Directed then
               EO := Events.With_Direction (EO, Integer'Value (S ("extra")));
            end if;
            Events.Solve_Event_Dir (T, F'Access, G'Access, A, Z, Y, EO, W, E);
            B :=
              (if E.Success
               then (True, E.Value.Counters)
               else (False, E.Fault));
            if E.Success then
               Got :=
                 (if S ("variant") = "found"
                  then Real (Boolean'Pos (E.Value.Found))
                  elsif S ("variant") = "t"
                  then E.Value.T
                  else Y (Index));
            end if;
         end if;
      end Event_Fixed_Row;
      procedure Driver_Row;
      procedure Driver_Row is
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
         function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vec) return Boolean;
         function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vec) return Boolean
         is
         begin
            Assert
              (T1 /= T0 and Y0'Length = Y1'Length and F0'Length = F1'Length,
               "step shape");
            Seen := Seen + 1;
            return False;
         end Observe;
      begin
         Calls := 0;
         if S ("function")
            in "event_dir" | "fixed_richardson" | "fixed_tableaus"
           and then P = logistic
         then
            Y (1) := R (0.25);
         end if;
         O := Types.Default_Options;
         if S ("rtol") /= "-" then
            O.RTol := V ("rtol");
            O.ATol := V ("atol");
         end if;
         if S ("function") = "step" then
            F (V ("t0"), Y, K (1 .. Y'Length));
            Steps.Step
              (T, F'Access, V ("t0"), V ("t1") - V ("t0"), Y, K, Z, E, B);
            Assert (B.Success, "step succeeds");
            Got :=
              (if S ("variant") = "err"
               then E (Integer'Value (S ("index")) + 1)
               else Z (Integer'Value (S ("index")) + 1));
            Result := (Success => True, Value => (others => 0));
         elsif S ("function")
               in "solve_event"
                | "solve_fixed"
                | "event_dir"
                | "fixed_tableaus"
                | "fixed_richardson"
         then
            Event_Fixed_Row (T, Y, Got, Result);
         elsif S ("function") = "solve_dense" then
            Dense_Row (T, Y, W, Got, Result);
         else
            if S ("extra") /= "-" then
               O.Max_Steps := Natural'Value (S ("extra"));
            end if;
            Solvers.Solve_With
              (T,
               F'Access,
               V ("t0"),
               V ("t1"),
               Y (1 .. Y'Length * Boolean'Pos (S ("variant") /= "empty_y")),
               O,
               W (1 .. W'Length - Boolean'Pos (S ("variant") = "short_work")),
               Observe'Access,
               Result);
            if Result.Success then
               Got := Y (Integer'Value (S ("index")) + 1);
               Assert (Seen = Result.Value.Accepted, "observer count");
            end if;
         end if;
         Check_Result (T, Got, Result);
      end Driver_Row;
      procedure Drivers;
      procedure Drivers is
         N : Natural := 0;
      begin
         for Item of Tab.Rows loop
            Row := Item;
            if S ("function")
               in "step"
                | "solve"
                | "solve_with"
                | "solve_dense"
                | "solve_event"
                | "solve_fixed"
            then
               P := Problem'Value (S ("problem"));
               Driver_Row;
               N := N + 1;
            end if;
         end loop;
         Assert
           (N = (if Real'Digits = Float'Digits then 1273 else 1320),
            "all driver rows");
      end Drivers;
      --  Given invalid buffers, when stepping, then the first input is named.
      procedure Step_Properties;
      procedure Step_Properties is
         T                  : constant Steps.Tableau := Tableau ("bs23");
         K                  : Vec (1 .. 5) := [-1.0, 0.0, 0.0, 0.0, 17.0];
         Z, E               : Vec (1 .. 2) := [0.0, 17.0];
         B                  : Steps.Result;
         A, EA, B_Error, EB : Real;
         One                : constant Vec := [1 => 1.0];
      begin
         P := decay;
         for I in 0 .. 5 loop
            Steps.Step
              (T,
               F'Access,
               (if I = 0 then R (Number ("nan")) else 0.0),
               (if I = 1 then R (Number ("inf")) else R (0.02)),
               One (1 .. Boolean'Pos (I /= 2)),
               K (1 .. (if I = 3 then 3 else 5)),
               Z (1 .. Boolean'Pos (I /= 4)),
               E (1 .. Boolean'Pos (I /= 5)),
               B);
            Assert (not B.Success, "invalid step");
            Assert
              (To_String (B.Fault.Name)
               = (case I is
                    when 0      => "t",
                    when 1      => "h",
                    when 2      => "y",
                    when 3      => "k",
                    when 4      => "y_new",
                    when others => "err"),
               "step order");
         end loop;
         Steps.Step (T, F'Access, 0.0, R (0.02), [1.0], K, Z, E, B);
         A := abs (Z (1) - M.Exp (-R (0.02)));
         EA := abs E (1);
         Steps.Step (T, F'Access, 0.0, R (0.01), [1.0], K, Z, E, B);
         B_Error := abs (Z (1) - M.Exp (-R (0.01)));
         EB := abs E (1);
         Assert (Z (2) = 17.0 and E (2) = 17.0 and K (5) = 17.0, "tails");
         if Real'Digits > Float'Digits then
            Assert (A / B_Error > 14.0 and A / B_Error < 18.0, "order 4");
         end if;
         Assert (EA / EB > 7.0 and EA / EB < 9.0, "estimate order 3");
      end Step_Properties;
      --  Given accepted steps, when observed, then they are adjacent and stop.
      procedure Solve_Properties;
      procedure Solve_Properties is
         T      : Steps.Tableau := Tableau ("bs23");
         Y      : Vec (1 .. 1) := [1.0];
         W      : Vec (1 .. 6) := [others => 0.0];
         Result : Solvers.Result;
         Last   : Real := 0.0;
         Seen   : Natural := 0;
         function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vec) return Boolean;
         function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vec) return Boolean
         is
         begin
            Assert
              (T0 = Last
               and T1 - T0 <= R (0.25) * (1.0 + 4.0 * Real'Model_Epsilon),
               "adjacent and max step");
            Assert (Y0'Length = Y1'Length and F0'Length = F1'Length, "shape");
            Last := T1;
            Seen := Seen + 1;
            return T1 >= 1.0;
         end Observe;
         procedure Bad (Unused_T : Real; Unused_Y : Vec; D : out Vec);
         procedure Bad (Unused_T : Real; Unused_Y : Vec; D : out Vec) is
         begin
            D := [others => R (Number ("nan"))];
         end Bad;
      begin
         P := decay;
         O := Types.Default_Options;
         O.Unbounded_Max_Step := False;
         O.Max_Step := R (0.25);
         Solvers.Solve_With
           (T, F'Access, 0.0, 10.0, Y, O, W, Observe'Access, Result);
         Assert
           (Result.Success
            and then Result.Value.Accepted = Seen
            and then Last >= 1.0
            and then Last < 2.0,
            "observer stop");
         Solvers.Solve (T, Bad'Access, 0.0, 1.0, Y, O, W, Result);
         Assert
           (not Result.Success
            and then Result.Fault.Kind = Ricemath_Ode.Non_Finite_Value,
            "nonfinite RHS");
         O.First_Step := Real'Model_Small;
         O.Max_Step := Real'Model_Small;
         Solvers.Solve (T, F'Access, 1.0, 2.0, Y, O, W, Result);
         Assert
           (not Result.Success
            and then Result.Fault.Kind = Ricemath_Ode.Step_Size_Too_Small,
            "tiny step");
         T.Error_Order := 0;
         Solvers.Solve (T, F'Access, R (Number ("nan")), 1.0, Y, O, W, Result);
         Assert
           (not Result.Success
            and then To_String (Result.Fault.Name) = "tableau",
            "tableau first");
         Assert
           (Solvers.Work_Len (Natural'Last, 2) = Natural'Last, "saturation");
      end Solve_Properties;
      --  Given overflow with zero norm, rejection uses the Rust shrink rule.
      procedure Rejected_Zero_Norm;
      procedure Rejected_Zero_Norm is
         T      : constant Steps.Tableau :=
           (Count       => 2,
            A           => [others => [others => 0.0]],
            B           => [0.5, 0.5],
            E           => [0.0, 0.0],
            C           => [0.0, 1.0],
            Order       => 1,
            Error_Order => 1,
            FSAL        => False);
         Y      : Vec (1 .. 1) := [Real'Last / 2.0];
         W      : Vec (1 .. 4) := [others => 0.0];
         Result : Solvers.Result;
         Seen   : Natural := 0;
         procedure Huge (Time : Real; Unused_Y : Vec; D : out Vec);
         procedure Huge (Time : Real; Unused_Y : Vec; D : out Vec) is
         begin
            Seen := Seen + 1;
            if Seen = 3 then
               Assert (Time = 100.0, "zero-norm rejection reaches endpoint");
            end if;
            D := [others => Real'Last / 2.0];
         end Huge;
      begin
         O := Types.Default_Options;
         O.First_Step := 4.0;
         O.Max_Steps := 2;
         Solvers.Solve (T, Huge'Access, 0.0, 100.0, Y, O, W, Result);
         Assert
           (not Result.Success
            and then Result.Fault.Kind = Ricemath_Ode.Too_Many_Steps
            and then Seen = 3,
            "overflow rejects both steps");
      end Rejected_Zero_Norm;
      --  Given repeated times, when sampled, then endpoints are preserved.
      procedure Dense_Properties;
      procedure Dense_Properties is
         T              : constant Steps.Tableau := Tableau ("bs23");
         Y, Z           : Vec (1 .. 1);
         W              : Vec (1 .. 9) := [others => 0.0];
         Out_Y          : Vec (1 .. 6);
         Result, Direct : Solvers.Result;
      begin
         P := decay;
         O := Types.Default_Options;
         O.RTol := R (1.0e-5);
         O.ATol := R (1.0e-7);
         for Use_Dopri in Boolean loop
            for Sign of Vec'[-1.0, 1.0] loop
               Y := [1.0];
               Z := Y;
               Out_Y := [others => 17.0];
               Dense.Solve_Dense
                 (Tableau (if Use_Dopri then "dopri5" else "bs23"),
                  F'Access,
                  0.0,
                  Y,
                  [0.0, 0.0, Sign / 2.0, Sign, Sign],
                  Out_Y,
                  O,
                  W,
                  Result);
               Solvers.Solve
                 (Tableau (if Use_Dopri then "dopri5" else "bs23"),
                  F'Access,
                  0.0,
                  Sign,
                  Z,
                  O,
                  W,
                  Direct);
               Assert
                 (Result.Success
                  and then Direct.Success
                  and then Result.Value = Direct.Value,
                  "dense stats");
               Assert
                 (Y = Z
                  and Out_Y (1) = 1.0
                  and Out_Y (2) = 1.0
                  and Out_Y (4) = Z (1)
                  and Out_Y (5) = Z (1)
                  and Out_Y (6) = 17.0,
                  "dense ends and tail");
               Assert
                 (abs (Out_Y (3) - M.Exp (-Sign / 2.0)) < R (0.001),
                  "interior");
            end loop;
         end loop;
         Y := [-0.0];
         O.RTol := -1.0;
         Dense.Solve_Dense
           (T, F'Access, 1.0, Y, [1.0, 1.0], Out_Y, O, W (1 .. 0), Result);
         Assert
           (Result.Success
            and then Result.Value.Steps = 0
            and then Same_Bits (Long_Float (Out_Y (1)), Long_Float (Y (1))),
            "only start");
         O := Types.Default_Options;
      end Dense_Properties;
      --  Given invalid dense inputs, the first invalid argument is reported.
      procedure Dense_Input_Properties;
      procedure Dense_Input_Properties is
         T      : constant Steps.Tableau := Tableau ("bs23");
         Y      : Vec (1 .. 1) := [1.0];
         W      : Vec (1 .. 0);
         Z      : Vec (1 .. 2) := [others => 0.0];
         Result : Solvers.Result;
         procedure Check (Times : Vec; Name : String);
         procedure Check (Times : Vec; Name : String) is
         begin
            Dense.Solve_Dense (T, F'Access, 0.0, Y, Times, Z, O, W, Result);
            Assert
              (not Result.Success
               and then Result.Fault.Kind = Ricemath_Ode.Invalid_Input
               and then To_String (Result.Fault.Name) = Name,
               "dense input " & Name);
         end Check;
      begin
         O := Types.Default_Options;
         Check ([1 .. 0 => 0.0], "t_out");
         Check ([R (0.5), R (0.25)], "t_out");
         Check ([-R (0.5), -R (0.25)], "t_out");
         Check ([R (0.5), 0.0], "t_out");
         Check ([1 => R (Number ("nan"))], "t_out");
         Check ([1 => R (Number ("inf"))], "t_out");
         Check ([1 => 1.0], "work");
         Y := [R (Number ("nan"))];
         Check ([1 .. 0 => 0.0], "y");
         Dense.Solve_Dense
           (T,
            F'Access,
            R (Number ("nan")),
            Y,
            [1 .. 0 => 0.0],
            Z,
            O,
            W,
            Result);
         Assert
           (not Result.Success and then To_String (Result.Fault.Name) = "t0",
            "dense t0 first");
      end Dense_Input_Properties;
      procedure Integral_Properties;
      procedure Integral_Properties is
         T              : constant Steps.Tableau := Tableau ("bs23");
         Y, Z           : Vec (1 .. 1);
         W              : Vec (1 .. 6) := [others => 0.0];
         Out_Y          : Vec (1 .. 6);
         Result, Direct : Solvers.Result;
         procedure Cubic (T : Real; Unused_Y : Vec; D : out Vec);
         procedure Cubic (T : Real; Unused_Y : Vec; D : out Vec) is
         begin
            D := [others => 3.0 * T * T];
         end Cubic;
      begin
         O := Types.Default_Options;
         for End_Time of Vec'[0.0, R (0.5), 2.0, -1.0] loop
            Y := [0.0];
            Z := Y;
            Out_Y := [others => 17.0];
            Dense.Solve_Integral
              (T, Cubic'Access, 0.0, End_Time, Y, Out_Y, O, W, Result);
            Solvers.Solve (T, Cubic'Access, 0.0, End_Time, Z, O, W, Direct);
            Assert
              (Result.Success
               and then Direct.Success
               and then Result.Value = Direct.Value
               and then Y = Z,
               "integral stats");
            Assert
              (abs (Out_Y (1) - End_Time**4 / 4.0)
               <= 16.0 * Real'Model_Epsilon * Real'Max (1.0, End_Time**4)
               and Out_Y (2) = 17.0,
               "cubic integral and tail");
         end loop;
      end Integral_Properties;
      --  Given integral records, when solved, then bounds and errors hold.
      procedure Integral_Rows;
      function Part
        (Text : String; J : Positive; Sep : Character := ';') return String;
      function Part
        (Text : String; J : Positive; Sep : Character := ';') return String
      is
         First : Positive := Text'First;
         Count : Positive := 1;
      begin
         for I in Text'Range loop
            if Text (I) = Sep then
               if Count = J then
                  return Text (First .. I - 1);
               end if;
               Count := Count + 1;
               First := I + 1;
            end if;
         end loop;
         return Text (First .. Text'Last);
      end Part;
      procedure Run (Row : Field_Vectors.Vector; J : Positive);
      procedure Run (Row : Field_Vectors.Vector; J : Positive) is
         function S (I : Positive) return String
         is (Part (Row.Element (I), J));
         T        : constant Steps.Tableau := Tableau (Row.Element (2));
         Variant  : constant String := S (4);
         Y        : Vec :=
           (if Variant = "empty" then [1 .. 0 => 0.0] else Start);
         Integral : Vec (1 .. Y'Length * Boolean'Pos (Variant /= "integral"));
         W        :
           Vec
             (1
              .. Solvers.Work_Len (T.Count, Y'Length)
                 * Boolean'Pos (Variant /= "work")) := [others => 0.0];
         Result   : Solvers.Result;
         T0       : Real := 0.0;
         T1       : Real := R (Number (S (5)));
      begin
         O := Types.Default_Options;
         O.RTol := R (Number (S (6)));
         O.ATol := R (Number (S (7)));
         if Variant = "rtol" then
            O.RTol := -1.0;
         elsif Variant = "steps" then
            O.Max_Steps := 1;
         elsif Variant = "t0" then
            T0 := R (Number ("nan"));
         elsif Variant = "t1" then
            T1 := R (Number ("inf"));
         elsif Variant = "nonfinite" then
            Y (1) := R (Number ("nan"));
         end if;
         Dense.Solve_Integral (T, F'Access, T0, T1, Y, Integral, O, W, Result);
         if Variant = "-" then
            Assert (Result.Success, "integral success");
            for I in Integral'Range loop
               declare
                  Want  : constant Long_Float := Number (Part (S (8), I, ','));
                  Bound : constant Long_Float :=
                    Number (Part (S (9), I, ','))
                    * (Long_Float (O.ATol) + Long_Float (O.RTol) * abs Want);
                  X     : constant Long_Float :=
                    Number (Part (S (10), I, ','));
               begin
                  Assert
                    (abs (Long_Float (Integral (I)) - Want) <= Bound,
                     "integral O");
                  Assert
                    (abs (Long_Float (Integral (I)) - X)
                     <= Bound + abs (X - Want),
                     "integral X");
               end;
            end loop;
            Assert
              (abs (Result.Value.Steps - Integer'Value (S (11)))
               <= Integer'Max (3, Integer'Value (S (11)) / 5),
               "integral P");
         elsif Variant = "steps" then
            Assert
              (not Result.Success
               and then Result.Fault.Kind = Ricemath_Ode.Too_Many_Steps,
               "integral steps");
         else
            Assert
              (not Result.Success
               and then Result.Fault.Kind = Ricemath_Ode.Invalid_Input
               and then To_String (Result.Fault.Name)
                        = (if Variant in "empty" | "nonfinite"
                           then "y"
                           else Variant),
               "integral input");
         end if;
      end Run;
      procedure Integral_Rows is
         Tab : constant Table :=
           Read ("tests/data/solve_integral" & Suffix & ".tsv");
         N   : Natural := 0;
      begin
         for Item of Tab.Rows loop
            P := Problem'Value (Item.Element (3));
            declare
               Count : Positive := 1;
            begin
               for Ch of Item.Element (4) loop
                  if Ch = ';' then
                     Count := Count + 1;
                  end if;
               end loop;
               for J in 1 .. Count loop
                  Run (Item, J);
                  N := N + 1;
               end loop;
            end;
         end loop;
         Assert (N = 56, "all integral records");
      end Integral_Rows;
      --  Given extra rows, when both types run, then O/X and errors hold.
      procedure Extra_Row (Item : Field_Vectors.Vector; Kind : String);
      procedure Extra_Row (Item : Field_Vectors.Vector; Kind : String) is
         function S (I : Positive) return String
         is (Item.Element (I));
         Event_Row : constant Boolean := Kind = "event_dir";
         Bad       : constant String :=
           (if Event_Row and then S (5) = "error"
            then "direction"
            elsif Kind = "fixed_richardson" and then S (10) = "error"
            then S (6)
            else "-");
         Want      : constant String := (if Event_Row then S (12) else S (6));
         Scale     : constant Long_Float :=
           (if Event_Row
            then
              Number (S (14))
              * (Long_Float (R (Number (S (10))))
                 + Long_Float (R (Number (S (9)))) * abs Number (Want))
            else Number (S (8)));
         K         : constant String := (if Event_Row then S (13) else S (7));
      begin
         --  Normalize only in memory; the common checker proves O/X/P.
         Row.Clear;
         for I in 1 .. 18 loop
            Row.Append
              (case I is
                 when 1      => Kind,
                 when 2 | 3  => S (I),
                 when 4      =>
                   (if Event_Row
                    then S (5)
                    elsif Kind = "fixed_richardson"
                    then S (10)
                    else "y"),
                 when 5      => (if Event_Row then S (7) else "0"),
                 when 6      => (if Event_Row then S (8) else "1"),
                 when 7 | 8  => (if Event_Row then S (I + 2) else "-"),
                 when 9      => S (4),
                 when 10     => (if Event_Row then S (11) else S (5)),
                 when 11     =>
                   (if Bad = "-" then "-" else "InvalidInput:" & Bad),
                 when 12     => Want,
                 when 14     => (if Event_Row then "tol" else "eps"),
                 when 15     => Long_Float'Image (Scale),
                 when 16     => K,
                 when 17     => (if Event_Row then "-" else S (9)),
                 when others => "-");
         end loop;
         if Event_Row and then Bad = "-" then
            Assert
              (abs (Number (S (15)) - Number (Want))
               <= 100.0 * Number (K) * Scale,
               "directed X");
         end if;
         Driver_Row;
      end Extra_Row;
      procedure Extra_Rows;
      procedure Extra_Rows is
         procedure Replay (Name : String; Want : Natural);
         procedure Replay (Name : String; Want : Natural) is
            T : constant Table :=
              Read ("tests/data/" & Name & Suffix & ".tsv");
            N : Natural := 0;
         begin
            for Item of T.Rows loop
               P := Problem'Value (Item.Element (3));
               Extra_Row (Item, Name);
               N := N + 1;
            end loop;
            Assert (N = Want, Name & " all rows");
         end Replay;
      begin
         Replay ("event_dir", 316);
         Replay ("fixed_richardson", 124);
         Replay ("fixed_tableaus", 96);
      end Extra_Rows;
      --  Given decay, when steps double, then RK4 has fourth-order error.
      procedure Fixed_Properties;
      procedure Fixed_Properties is
         Y        : Vec (1 .. 1);
         W        : Vec (1 .. 8);
         B        : Solvers.Result;
         Previous : Real := 0.0;
         type Counts is array (Positive range <>) of Interfaces.Unsigned_32;
      begin
         P := decay;
         for N of Counts'([20, 40]) loop
            Y := [1 => 1.0];
            Calls := 0;
            Fixed.Solve_Fixed (Fixed.RK4, F'Access, 0.0, 1.0, N, Y, W, B);
            Assert (B.Success and then Calls = Natural (N) * 4, "RK4 calls");
            if Real'Digits > Float'Digits and then N = 40 then
               Assert
                 (Previous / abs (Y (1) - M.Exp (-1.0)) > 15.0
                  and then Previous / abs (Y (1) - M.Exp (-1.0)) < 17.0,
                  "order");
            end if;
            Previous := abs (Y (1) - M.Exp (-1.0));
         end loop;
         Y := [1 => 1.0];
         Fixed.Solve_Fixed (Fixed.RK4, F'Access, 0.5, 0.5, 5, Y, W, B);
         Assert
           (B.Success and then Y (1) = 1.0 and then B.Value.Evaluations = 20,
            "equal endpoints");
         Fixed.Solve_Fixed
           (Fixed.RK4, F'Access, 0.0, 1.0, 0, Y (1 .. 0), W (1 .. 0), B);
         Assert
           (not B.Success and then To_String (B.Fault.Name) = "steps",
            "steps before state");
      end Fixed_Properties;
      --  Given a starting zero, when solving, then it is ignored.
      procedure Event_Properties;
      procedure Event_Properties is
         T : constant Steps.Tableau := Tableau ("bs23");
         Y : Vec := [1 => 0.5];
         W : Vec (1 .. 7);
         E : Events.Result;
         O : Types.Options := Types.Default_Options;
      begin
         P := decay;
         O.RTol := R (1.0e-6);
         O.ATol := R (1.0e-8);
         Events.Solve_Event (T, F'Access, G'Access, 0.0, 1.0, Y, O, W, E);
         Assert
           (E.Success and then not E.Value.Found and then E.Value.T = 1.0,
            "starting zero");
         Assert (abs (Y (1) - 0.5 * M.Exp (-1.0)) < R (1.0e-5), "end state");
         Y := [1 => 1.0];
         Events.Solve_Event (T, F'Access, G'Access, 0.0, 2.0, Y, O, W, E);
         Assert
           (E.Success
            and then E.Value.Found
            and then abs (E.Value.T - M.Log (2.0)) < R (1.0e-5),
            "ln two");
         Calls := 0;
         Events.Solve_Event_Dir
           (T,
            F'Access,
            G'Access,
            R (Number ("nan")),
            1.0,
            Y (1 .. 0),
            Events.With_Direction (Events.New_Event_Options (O), 2),
            W (1 .. 0),
            E);
         Assert
           (not E.Success
            and then Calls = 0
            and then To_String (E.Fault.Name) = "direction",
            "direction first");
         Events.Solve_Event
           (T, F'Access, G'Access, 0.0, 1.0, Y, O, W (1 .. 6), E);
         Assert
           (not E.Success and then To_String (E.Fault.Name) = "work",
            "event buffer required");
      end Event_Properties;
      procedure Rosen_Jac (T : Real; Y : Vec; J, JT : out Vec);
      procedure Rosen_Jac (T : Real; Y : Vec; J, JT : out Vec) is
      begin
         J :=
           (case P is
              when decay        => Vec'[-1.0],
              when oscillator   => [0.0, 1.0, -1.0, 0.0],
              when logistic     => [1.0 - 2.0 * Y (Y'First)],
              when gaussian     => [-(2.0 * T)],
              when stiff_linear => [-501.0, 500.0, 500.0, -501.0],
              when pr           => [-10000.0],
              when others       => [1 .. J'Length => 0.0]);
         JT := [others => 0.0];
         if P = gaussian then
            JT := [-2.0 * Y (Y'First)];
         elsif P = pr then
            JT := [10000.0 * M.Cos (T) - M.Sin (T)];
         end if;
      end Rosen_Jac;
      procedure Rosen_Row;
      procedure Rosen_Row is
         Y  : constant Vec := Start;
         Z  : Vec (-3 .. 2 * Y'Length - 4) := [others => 0.0];
         W  : Vec (7 .. 6 + Rosen.Rosenbrock23_Work_Len (Y'Length)) :=
           [others => 0.0];
         PV : Rosen.Pivots (-1 .. Y'Length - 2) := [others => 0];
         E  : Rosen.Result;
         T0 : constant Real := V ("t0");
         H  : constant Real := V ("t1") - T0;
         I  : constant Integer :=
           Z'First
           + Integer'Value (S ("index"))
           + (if S ("variant") = "err" then Y'Length else 0);
      begin
         Calls := 0;
         Rosen.Rosenbrock23_Step
           (F'Access, Rosen_Jac'Access, T0, H, Y, Z, W, PV, E);
         Assert (E.Success and then Calls = 3, "step and RHS reuse");
         Assert
           (Within
              (Long_Float (Z (I)),
               Number (S ("o")),
               Unit,
               Number (S ("scale")),
               Number (S ("k"))),
            "Rosenbrock step bound " & S ("problem"));
      end Rosen_Row;
      --  Given decay, when h halves, then the local error has order three.
      function Rosen_Error_At (H : Real) return Real;
      function Rosen_Error_At (H : Real) return Real is
         Z  : Vec (1 .. 2);
         W  : Vec (1 .. 10);
         PV : Rosen.Pivots (1 .. 1);
         E  : Rosen.Result;
      begin
         P := decay;
         Rosen.Rosenbrock23_Step
           (F'Access, Rosen_Jac'Access, 0.0, H, Vec'[1.0], Z, W, PV, E);
         Assert (E.Success, "decay step");
         return abs (Z (1) - M.Exp (-H));
      end Rosen_Error_At;
      --  Given bad inputs, when called, then errors are values.
      procedure Rosen_Edges;
      procedure Rosen_Edges is
         Z   : Vec (0 .. 1);
         W   : Vec (0 .. 9);
         PV  : Rosen.Pivots (0 .. 0);
         E   : Rosen.Result;
         Bad : Vec (0 .. 1);
         One : constant Vec (1 .. 1) := [1.0];
         H   : constant Real :=
           (if Real'Digits = Float'Digits
            then Real'Adjacent (0.25 / (1.0 / (2.0 + M.Sqrt (2.0))), Real'Last)
            else 1.0);
         procedure Singular (Unused_T : Real; Unused_Y : Vec; J, JT : out Vec);
         procedure Singular (Unused_T : Real; Unused_Y : Vec; J, JT : out Vec)
         is
         begin
            J :=
              [(if Real'Digits = Float'Digits
                then 4.0
                else 1.0 / (1.0 / (2.0 + M.Sqrt (2.0))))];
            JT := [others => 0.0];
         end Singular;
      begin
         Rosen.Rosenbrock23_Step
           (F'Access, Singular'Access, 0.0, H, One, Z, W, PV, E);
         Assert
           (not E.Success
            and then E.Fault.Kind = Ricemath_Ode.Singular_Matrix
            and then E.Fault.Column = 0,
            "singular W");
         for K in 0 .. 5 loop
            Calls := 0;
            Bad := [others => 0.0];
            if K <= 1 then
               Bad (K) := R (Number ("nan"));
            end if;
            Rosen.Rosenbrock23_Step
              (F'Access,
               Rosen_Jac'Access,
               Bad (0),
               Bad (1),
               One (1 .. Boolean'Pos (K /= 2)),
               Z (0 .. Boolean'Pos (K /= 3)),
               W (0 .. 9 - Boolean'Pos (K = 4)),
               PV (0 .. -Boolean'Pos (K = 5)),
               E);
            Assert
              (not E.Success
               and then E.Fault.Kind = Ricemath_Ode.Invalid_Input
               and then Calls = 0,
               "validation precedes callbacks");
            Assert
              (To_String (E.Fault.Name)
               = (case K is
                    when 0      => "t",
                    when 1      => "h",
                    when 2      => "y",
                    when 3      => "out",
                    when 4      => "work",
                    when others => "pivots"),
               "input order");
         end loop;
      end Rosen_Edges;
      --  Given step fixtures, when both types replay, then every bound holds.
      procedure Rosen_Rows;
      procedure Rosen_Rows is
         N : Natural := 0;
      begin
         for Item of Tab.Rows loop
            Row := Item;
            if S ("function") = "rosenbrock23_step" then
               P :=
                 (if S ("problem") = "prothero_robinson"
                  then pr
                  else Problem'Value (S ("problem")));
               Rosen_Row;
               N := N + 1;
            end if;
         end loop;
         Assert (N = 64, "all Rosenbrock step rows");
         Assert
           (abs (M.Log
                   (Rosen_Error_At (R (0.04)) / Rosen_Error_At (R (0.02)), 2.0)
                 - 3.0)
            < R (0.3),
            "local error order");
         Rosen_Edges;
         Assert
           (Rosen.Rosenbrock23_Work_Len (0) = 0
            and then Rosen.Rosenbrock23_Work_Len (2) = 22
            and then Rosen.Rosenbrock23_Fd_Work_Len (2) = 28
            and then Rosen.Rosenbrock23_Work_Len (Natural'Last) = Natural'Last
            and then Rosen.Rosenbrock23_Fd_Work_Len (Natural'Last / 9)
                     = Natural'Last,
            "workspace sizes saturate");
      end Rosen_Rows;
      procedure Stiff_Rows;
      procedure Stiff_Rows is
         O1 : Vec (1 .. 1) := [1 => 0.0];
         E1 : Rad.Result;
         E2 : Bd.Result;
         --  Given y'=-y, the Jacobian of Bdf_Fixed is -1.
         procedure Bdf_Jac (T : Real; Y : Vec; J : out Vec);
         procedure Bdf_Jac (T : Real; Y : Vec; J : out Vec) is
            pragma Unreferenced (T, Y);
         begin
            J := [others => -1.0];
         end Bdf_Jac;
         --  Error at t=1 of order-2 Bdf_Fixed with N steps per unit time.
         function Fixed_Error (Per_Unit : Positive) return Real;
         function Fixed_Error (Per_Unit : Positive) return Real is
            Hs : constant Real := 1.0 / Real (Per_Unit);
            Hi : constant Vec (1 .. 3) :=
              [M.Exp (0.0), M.Exp (-Hs), M.Exp (-2.0 * Hs)];
            Yo : Vec (1 .. 1) := [1 => 0.0];
            Wk : constant Vec (1 .. Bd.Bdf_Work_Len (1)) := [others => 0.0];
            Pv : Bd.Linear.Pivots (1 .. 1) := [others => 0];
            Ef : Bd.Result;
         begin
            P := decay;
            Bd.Bdf_Fixed
              (2,
               Per_Unit - 2,
               F'Access,
               Bdf_Jac'Access,
               0.0,
               Hs,
               Hi,
               Yo,
               Wk,
               Pv,
               Ef);
            Assert (Ef.Success, "bdf_fixed runs");
            return abs (Yo (1) - M.Exp (-1.0));
         end Fixed_Error;
      begin
         Assert
           (Rad.Radau5_Work_Len (0) = 0
            and then Rad.Radau5_Work_Len (2) = 56
            and then Rad.Radau5_Fd_Work_Len (2) = 62
            and then Rad.Radau5_Work_Len (Natural'Last) = Natural'Last
            and then Bd.Bdf_Work_Len (2) = 54
            and then Bd.Bdf_Fd_Work_Len (2) = 60
            and then Bd.Bdf_Band_Work_Len (4, 1, 1) = 124
            and then Bd.Bdf_Work_Len (Natural'Last) = Natural'Last,
            "stiff workspace sizes");
         --  Given n=3, the DAE work lengths follow the Rust values.
         Assert
           (Ricemath_Ode.Dae.Dae_Work_Len (3) = 81
            and then Ricemath_Ode.Dae.Dae_Fd_Work_Len (3) = 93
            and then Ricemath_Ode.Dae.Dae_Band_Work_Len (4, 1, 1) = 16 + 96
            and then Ricemath_Ode.Dae.Dae_Consistent_Start_Work_Len (3) = 36
            and then Ricemath_Ode.Dae.Dae_Consistent_Start_Fd_Work_Len (3) = 48
            and then Ricemath_Ode.Dae.Dae_Work_Len (Natural'Last)
                     = Natural'Last,
            "dae workspace sizes");
         declare
            E8  : constant Real := Fixed_Error (8);
            E16 : constant Real := Fixed_Error (16);
            Wk  : constant Vec (1 .. 2) := [others => 0.0];
            Pv  : Bd.Linear.Pivots (1 .. 1) := [others => 0];
         begin
            Assert
              (E16 < E8 and then E8 / E16 > 2.5 and then E8 / E16 < 6.0,
               "bdf_fixed order 2 error ratio");
            Bd.Bdf_Fixed
              (2,
               1,
               F'Access,
               Bdf_Jac'Access,
               0.0,
               0.0,
               [1.0, 1.0, 1.0],
               O1,
               Wk,
               Pv,
               E2);
            Assert (not E2.Success, "bdf_fixed rejects h=0");
            Bd.Bdf_Fixed
              (6,
               1,
               F'Access,
               Bdf_Jac'Access,
               0.0,
               0.1,
               [1.0, 1.0, 1.0],
               O1,
               Wk,
               Pv,
               E2);
            Assert (not E2.Success, "bdf_fixed rejects order 6");
            Bd.Bdf_Fixed
              (2,
               1,
               F'Access,
               Bdf_Jac'Access,
               0.0,
               0.1,
               [1.0, 1.0],
               O1,
               Wk,
               Pv,
               E2);
            Assert (not E2.Success, "bdf_fixed rejects a short hist");
         end;
         Bd.Bdf_Interp (0.0, 1, [2.0, 0.5], O1, E2);
         Assert (E2.Success and then O1 (1) = 2.0, "bdf_interp at s=0");
         Bd.Bdf_Interp (-1.0, 1, [2.0, 0.5], O1, E2);
         Assert (E2.Success and then O1 (1) = 1.5, "bdf_interp at s=-1");
         Bd.Bdf_Interp (0.0, 6, [2.0, 0.5], O1, E2);
         Assert (not E2.Success, "bdf_interp rejects order 6");
         Bd.Bdf_Interp (0.0, 1, [1 => 2.0], O1, E2);
         Assert (not E2.Success, "bdf_interp rejects a short d");
         Rad.Radau5_Interp (0.0, [1.0], [0.5, 0.25, 0.125], O1, E1);
         Assert (E1.Success and then O1 (1) = 1.0, "radau5_interp at 0");
         Rad.Radau5_Interp (1.0, [1.0], [0.5, 0.25, 0.125], O1, E1);
         Assert
           (E1.Success and then abs (O1 (1) - 1.125) <= 64.0 * Real'Epsilon,
            "radau5_interp at 1 is y0+z3");
         Rad.Radau5_Interp (0.5, [1.0], [0.5], O1, E1);
         Assert (not E1.Success, "radau5_interp rejects a short z");
      end Stiff_Rows;
      --  Given forward-difference fixtures, when both types replay, then each
      --  entry meets its bound after n+1 calls of F, and f0 is validated.
      procedure Fd_Rows;
      procedure Fd_Rows is
         Path  : constant String := "tests/data/fd_jacobian" & Suffix & ".tsv";
         Fd    : constant Table := Read (Path);
         Count : Natural := 0;
         function Field
           (Item : Field_Vectors.Vector; Key : String) return String
         is (Item.Element (Column (Fd, Key)));
         function Parse (Text : String) return Vec;
         function Parse (Text : String) return Vec is
            Out_V : Vec (1 .. Text'Length) := [others => 0.0];
            N     : Natural := 0;
            First : Positive := Text'First;
         begin
            for I in Text'First .. Text'Last + 1 loop
               if I > Text'Last or else Text (I) = ';' then
                  N := N + 1;
                  Out_V (N) := R (Number (Text (First .. I - 1)));
                  First := I + 1;
               end if;
            end loop;
            return Out_V (1 .. N);
         end Parse;
      begin
         for Item of Fd.Rows loop
            declare
               Name : constant String := Field (Item, "problem");
               Y    : constant Vec := Parse (Field (Item, "y"));
               N    : constant Natural := Y'Length;
               T    : constant Real := R (Number (Field (Item, "t")));
               F0   : Vec (1 .. N) := [others => 0.0];
               JY   : Vec (1 .. N * N) := [others => 0.0];
               JT   : Vec (1 .. N) := [others => 0.0];
               W    : constant Vec (1 .. 2 * N) := [others => 0.0];
               E    : Rosen.Result;
            begin
               if Field (Item, "route") = "E" then
                  Rosen.Fd_Jacobian
                    (F'Access, T, Y, Vec'(1 .. 0 => 0.0), JY, JT, W, E);
                  Assert
                    (not E.Success and then To_String (E.Fault.Name) = "f0",
                     "fd f0 error");
               else
                  P :=
                    (if Name = "prothero_robinson"
                     then pr
                     else Problem'Value (Name));
                  F (T, Y, F0);
                  Calls := 0;
                  Rosen.Fd_Jacobian (F'Access, T, Y, F0, JY, JT, W, E);
                  Assert (E.Success and then Calls = N + 1, "fd calls");
                  declare
                     I     : constant Natural :=
                       Natural'Value (Field (Item, "i"));
                     J     : constant Natural :=
                       Natural'Value (Field (Item, "j"));
                     D     : constant Real :=
                       (if J = N then JT (1 + I) else JY (1 + I * N + J));
                     O     : constant Long_Float := Number (Field (Item, "o"));
                     Unit  : constant Long_Float :=
                       Long_Float (M.Sqrt (Real'Model_Epsilon));
                     Scale : constant Long_Float :=
                       Long_Float'Max
                         (Long_Float'Max (1.0, abs O),
                          Number (Field (Item, "scale")));
                  begin
                     Assert
                       (abs (Long_Float (D) - O)
                        <= Number (Field (Item, "k")) * Unit * Scale,
                        "fd bound " & Name);
                  end;
               end if;
               Count := Count + 1;
            end;
         end loop;
         Assert (Count = (if Suffix = "" then 433 else 217), "fd row count");
         P := decay;
      end Fd_Rows;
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
         Rosen_Rows;
         Stiff_Rows;
         Fd_Rows;
         Step_Properties;
         Solve_Properties;
         Rejected_Zero_Norm;
         Dense_Properties;
         Dense_Input_Properties;
         Integral_Properties;
         Integral_Rows;
         Extra_Rows;
         Fixed_Properties;
         Event_Properties;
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
