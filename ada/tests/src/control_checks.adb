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
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ada.Strings.Unbounded;
   use type Ricemath_Ode.Error_Kind;
   generic
      type Real is digits <>;
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;
   package body Checks is
      package Types is new Ricemath_Ode.Generic_Types (Real);
      --  Temporary test adapters; replace with native libm sqrt/pow ports.
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package C is new
        Ricemath_Ode.Control (Real, Types, Math.Sqrt, Math."**");
      package H is new Ricemath_Ode.Hermite (Real, C.Vector);
      function Coef (V : Long_Float) return Real
      is (Real (V));
      function Start (Name : String) return C.Vector;
      procedure RHS (Name : String; T : Real; Y : C.Vector; DY : out C.Vector);
      function List (Text : String) return C.Vector;
      function Run_Start
        (Row : Field_Vectors.Vector; Tab : Table) return C.Result;
      procedure Replay_Row (Row : Field_Vectors.Vector; Tab : Table);
      procedure Start_Properties;
      procedure Validation_Properties;
      procedure Hermite_Properties;
      function Start (Name : String) return C.Vector is
      begin
         if Name = "decay" or else Name = "gaussian" then
            return [1 => 1.0];
         elsif Name = "oscillator" then
            return [1.0, 0.0];
         elsif Name = "logistic" then
            return [1 => Coef (0.1)];
         elsif Name = "kepler" then
            return [0.5, 0.0, 0.0, Coef (Math64.Sqrt (3.0))];
         end if;
         Assert (Name = "stiff_linear", "known problem");
         return [2.0, 0.0];
      end Start;
      procedure RHS (Name : String; T : Real; Y : C.Vector; DY : out C.Vector)
      is
         A : constant Integer := Y'First;
         B : constant Integer := DY'First;
      begin
         if Name = "decay" then
            DY (B) := -Y (A);
         elsif Name = "oscillator" then
            DY (B) := Y (A + 1);
            DY (B + 1) := -Y (A);
         elsif Name = "logistic" then
            DY (B) := Y (A) * (1.0 - Y (A));
         elsif Name = "gaussian" then
            DY (B) := -(2.0 * T) * Y (A);
         elsif Name = "kepler" then
            declare
               R2 : constant Real := Y (A) * Y (A) + Y (A + 1) * Y (A + 1);
               R3 : constant Real := R2 * Math.Sqrt (R2);
            begin
               DY (B) := Y (A + 2);
               DY (B + 1) := Y (A + 3);
               DY (B + 2) := -Y (A) / R3;
               DY (B + 3) := -Y (A + 1) / R3;
            end;
         else
            Assert (Name = "stiff_linear", "known RHS");
            DY (B) := -501.0 * Y (A) + 500.0 * Y (A + 1);
            DY (B + 1) := 500.0 * Y (A) - 501.0 * Y (A + 1);
         end if;
      end RHS;
      function List (Text : String) return C.Vector is
         V     : C.Vector (1 .. 6) := [others => 0.0];
         First : Positive := Text'First;
         N     : Natural := 0;
      begin
         for I in Text'Range loop
            if Text (I) = ',' then
               N := N + 1;
               V (N) := Coef (Number (Text (First .. I - 1)));
               First := I + 1;
            end if;
         end loop;
         N := N + 1;
         V (N) := Coef (Number (Text (First .. Text'Last)));
         return V (1 .. N);
      end List;
      function Run_Start
        (Row : Field_Vectors.Vector; Tab : Table) return C.Result
      is
         Name    : constant String := Row.Element (Column (Tab, "problem"));
         Variant : constant String := Row.Element (Column (Tab, "variant"));
         T0      : constant Real :=
           Coef (Number (Row.Element (Column (Tab, "t0"))));
         T1      : constant Real :=
           Coef (Number (Row.Element (Column (Tab, "t1"))));
         Y       : constant C.Vector := Start (Name);
         F0      : C.Vector (Y'Range);
         Work    : C.Vector (1 .. 2 * Y'Length) := [others => 0.0];
         O       : Types.Options;
         Result  : C.Result;
         Calls   : Natural := 0;
         Short   : constant Boolean := Variant = "short_work";
         Q       : constant Interfaces.Unsigned_32 :=
           (if Short then 2 else Interfaces.Unsigned_32'Value (Variant));
         procedure F (T : Real; Y : C.Vector; DY : out C.Vector);
         procedure F (T : Real; Y : C.Vector; DY : out C.Vector) is
         begin
            Calls := Calls + 1;
            RHS (Name, T, Y, DY);
         end F;
      begin
         RHS (Name, T0, Y, F0);
         O.RTol := Coef (Number (Row.Element (Column (Tab, "rtol"))));
         O.ATol := Coef (Number (Row.Element (Column (Tab, "atol"))));
         C.Initial_Step
           (F'Access,
            T0,
            T1,
            Y,
            F0,
            Q,
            O,
            Work (1 .. Work'Last - Boolean'Pos (Short)),
            Result);
         Assert (Calls = Boolean'Pos (Result.Success), "one probe on success");
         return Result;
      end Run_Start;
      --  Given a fixture row, when replayed, then O and X bounds hold,
      --  or the error has the specified kind and input name.
      procedure Replay_Row (Row : Field_Vectors.Vector; Tab : Table) is
         Name       : constant String :=
           Row.Element (Column (Tab, "function"));
         Error_Text : constant String := Row.Element (Column (Tab, "error"));
         Got        : Real;
      begin
         if Name = "initial_step" then
            declare
               Result : constant C.Result := Run_Start (Row, Tab);
            begin
               if Error_Text /= "-" then
                  Assert (not Result.Success, "expected error");
                  Assert
                    (Result.Fault.Kind = Ricemath_Ode.Invalid_Input,
                     "error kind");
                  Assert
                    (Error_Text
                     = "InvalidInput:" & To_String (Result.Fault.Name),
                     "error input");
                  return;
               end if;
               Assert (Result.Success, "unexpected error");
               Got := Result.Value;
            end;
         else
            declare
               V         : constant C.Vector :=
                 List (Row.Element (Column (Tab, "extra")));
               Out_State : C.Vector (1 .. 1);
            begin
               if Name = "error_norm" then
                  Got :=
                    C.Error_Norm
                      (V (1 .. 2),
                       V (3 .. 4),
                       V (5 .. 6),
                       Coef (Number (Row.Element (Column (Tab, "atol")))),
                       Coef (Number (Row.Element (Column (Tab, "rtol")))));
               else
                  H.Evaluate
                    (Coef (Number (Row.Element (Column (Tab, "t0")))),
                     Coef (Number (Row.Element (Column (Tab, "t1")))),
                     V (1 .. 1),
                     V (2 .. 2),
                     V (3 .. 3),
                     V (4 .. 4),
                     V (5),
                     Out_State);
                  Got := Out_State (1);
               end if;
            end;
         end if;
         declare
            Want  : constant Long_Float :=
              Number (Row.Element (Column (Tab, "o")));
            Scale : constant Long_Float :=
              Number (Row.Element (Column (Tab, "scale")));
            K     : constant Long_Float :=
              Number (Row.Element (Column (Tab, "k")));
            Eps   : constant Long_Float := Long_Float (Real'Model_Epsilon);
            X     : constant String := Row.Element (Column (Tab, "x"));
         begin
            Assert
              (Within (Long_Float (Got), Want, Eps, Scale, K),
               Name & " route O " & Real'Image (Got));
            if X /= "-" then
               Assert
                 (abs (Long_Float (Got) - Number (X))
                  <= K * Eps * Scale + abs (Number (X) - Want),
                  Name & " route X");
            end if;
         end;
      end Replay_Row;
      procedure Replay is
         Tab                          : constant Table :=
           Read
             (if Real'Digits = Float'Digits
              then "tests/fixtures/cases_f32.tsv"
              else "tests/fixtures/cases.tsv");
         Norms, Starts, Forms, Errors : Natural := 0;
      begin
         for Row of Tab.Rows loop
            declare
               Name : constant String :=
                 Row.Element (Column (Tab, "function"));
            begin
               if Name = "error_norm"
                 or else Name = "initial_step"
                 or else Name = "hermite"
               then
                  Replay_Row (Row, Tab);
                  if Name = "error_norm" then
                     Norms := Norms + 1;
                  elsif Name = "initial_step" then
                     Starts := Starts + 1;
                  else
                     Forms := Forms + 1;
                  end if;
                  if Row.Element (Column (Tab, "error")) /= "-" then
                     Errors := Errors + 1;
                  end if;
               end if;
            end;
         end loop;
         Assert
           (Norms = 23 and Starts = 74 and Forms = 30 and Errors = 2,
            "all fixture rows");
      end Replay;
      procedure Start_Properties is
         O     : Types.Options;
         Work  : C.Vector (-2 .. 0) := [others => 99.0];
         R     : C.Result;
         Calls : Natural := 0;
         procedure F (T : Real; Y : C.Vector; DY : out C.Vector);
         procedure F (T : Real; Y : C.Vector; DY : out C.Vector) is
         begin
            Calls := Calls + 1;
            RHS ("decay", T, Y, DY);
         end F;
         procedure Zero
           (Unused_T : Real; Unused_Y : C.Vector; DY : out C.Vector);
         procedure Zero
           (Unused_T : Real; Unused_Y : C.Vector; DY : out C.Vector) is
         begin
            DY := [others => 0.0];
         end Zero;
         procedure Expect (Name, Reason : String);
         procedure Expect (Name, Reason : String) is
         begin
            Assert (not R.Success, "invalid input rejected");
            Assert
              (Types.Message (R.Fault)
               = "invalid input " & Name & ": " & Reason,
               "exact error text");
         end Expect;
         Short : constant String :=
           "is shorter than the length that the function needs";
      begin
         C.Initial_Step
           (F'Access,
            0.0,
            Coef (1.0e-9),
            [1 => 1.0],
            [1 => -1.0],
            2,
            O,
            Work,
            R);
         Assert (R.Success and then R.Value = Coef (1.0e-9), "short span");
         Assert (Work (0) = 99.0, "extra work untouched");
         C.Initial_Step
           (F'Access, 0.0, -1.0, [1 => 1.0], [1 => -1.0], 2, O, Work, R);
         Assert (R.Success and then R.Value > 0.0, "backward positive");
         C.Initial_Step
           (F'Access, 0.0, 0.0, [1 => 1.0], [1 => -1.0], 2, O, Work, R);
         Expect ("t1", "must differ from t0");
         C.Initial_Step
           (F'Access, 0.0, 1.0, [1 => 1.0], [1 .. 0 => 0.0], 2, O, Work, R);
         Expect ("f0", Short);
         C.Initial_Step
           (F'Access,
            0.0,
            1.0,
            [1 => 1.0],
            [1 => -1.0],
            2,
            O,
            Work (-2 .. -2),
            R);
         Expect ("work", Short);
         Assert (Calls = 2, "no callbacks for invalid inputs");
         C.Initial_Step
           (Zero'Access, 0.0, 10.0, [1 => 0.0], [1 => 0.0], 4, O, Work, R);
         Assert (R.Success and then R.Value = Coef (1.0e-6), "zero RHS");
      end Start_Properties;
      procedure Validation_Properties is
         O      : Types.Options;
         Work   : C.Vector (1 .. 2) := [others => 17.0];
         R      : C.Result;
         Nan    : constant Real := Coef (Number ("nan"));
         Inf    : constant Real := Coef (Number ("inf"));
         procedure F (Unused_T : Real; Unused_Y : C.Vector; DY : out C.Vector);
         procedure F (Unused_T : Real; Unused_Y : C.Vector; DY : out C.Vector)
         is
         begin
            DY := [others => 0.0];
            Assert (False, "invalid inputs must not call RHS");
         end F;
         procedure Check
           (T0, T1 : Real; Y, F0 : C.Vector; Name, Reason : String);
         procedure Check
           (T0, T1 : Real; Y, F0 : C.Vector; Name, Reason : String) is
         begin
            C.Initial_Step (F'Access, T0, T1, Y, F0, 2, O, Work, R);
            Assert (not R.Success, "validation failure");
            Assert
              (Types.Message (R.Fault)
               = "invalid input " & Name & ": " & Reason,
               "validation order and text");
            Assert
              (Work (1) = 17.0 and Work (2) = 17.0,
               "invalid inputs preserve work");
         end Check;
         Nonneg : constant String := "must be finite and at least 0";
      begin
         O.RTol := -1.0;
         Check
           (Nan,
            Coef (Number ("inf")),
            [1 => Nan],
            [1 .. 0 => 0.0],
            "t0",
            "must be finite");
         Check
           (0.0,
            Coef (Number ("inf")),
            [1 => Nan],
            [1 .. 0 => 0.0],
            "t1",
            "must be finite");
         Check
           (0.0,
            0.0,
            [1 => Nan],
            [1 .. 0 => 0.0],
            "t1",
            "must differ from t0");
         Check
           (0.0,
            1.0,
            [1 .. 0 => 0.0],
            [1 .. 0 => 0.0],
            "y",
            "must hold at least one value");
         Check
           (0.0,
            1.0,
            [1 => Nan],
            [1 .. 0 => 0.0],
            "y",
            "each value must be finite");
         Check (0.0, 1.0, [1 => 0.0], [1 => 0.0], "rtol", Nonneg);
         O := Types.Default_Options;
         O.ATol := Nan;
         Check (0.0, 1.0, [1 => 0.0], [1 => 0.0], "atol", Nonneg);
         O.RTol := 0.0;
         O.ATol := 0.0;
         Check
           (0.0,
            1.0,
            [1 => 0.0],
            [1 => 0.0],
            "atol",
            "rtol + atol must be greater than 0");
         O := Types.Default_Options;
         O.First_Step := Coef (Number ("inf"));
         Check (0.0, 1.0, [1 => 0.0], [1 => 0.0], "first_step", Nonneg);
         O := Types.Default_Options;
         O.Unbounded_Max_Step := False;
         O.Max_Step := 0.0;
         Check
           (0.0,
            1.0,
            [1 => 0.0],
            [1 => 0.0],
            "max_step",
            "must be greater than 0");
      end Validation_Properties;
      procedure Hermite_Properties is
         function Y (T : Real) return Real
         is (2.0 * T * T * T - T + 1.0);
         function DY (T : Real) return Real
         is (6.0 * T * T - 1.0);
         Times     : constant C.Vector := [1.0, 1.5, 2.25, Coef (2.9), 3.0];
         Out_State : C.Vector (-1 .. 0) := [others => 99.0];
      begin
         for T of Times loop
            H.Evaluate
              (1.0,
               3.0,
               [1 => Y (1.0)],
               [1 => Y (3.0)],
               [1 => DY (1.0)],
               [1 => DY (3.0)],
               T,
               Out_State);
            Assert
              (abs (Out_State (-1) - Y (T))
               <= 64.0 * Real'Model_Epsilon * abs Y (T),
               "exact cubic");
         end loop;
         Assert (Out_State (0) = 99.0, "trailing output kept");
         H.Evaluate
           (1.0,
            1.5,
            [Coef (0.3), -2.0],
            [Coef (0.7), 4.0],
            [1.0, 9.0],
            [-1.0, 3.0],
            1.0,
            Out_State);
         Assert
           (Out_State (-1) = Coef (0.3) and Out_State (0) = -2.0,
            "start endpoint");
         H.Evaluate
           (1.0,
            1.5,
            [Coef (0.3), -2.0],
            [Coef (0.7), 4.0],
            [1.0, 9.0],
            [-1.0, 3.0],
            1.5,
            Out_State);
         Assert
           (Out_State (-1) = Coef (0.7) and Out_State (0) = 4.0,
            "end endpoint");
      end Hermite_Properties;
      --  Given the Rust properties, when each type runs, then they hold.
      procedure Properties is
         Empty : C.Vector (1 .. 0);
         V     : constant Real :=
           C.Error_Norm ([3.0, 4.0], [0.0, 0.0], [0.0, 0.0], 1.0, 0.0);
      begin
         Assert
           (C.Error_Norm (Empty, Empty, Empty, 1.0, 1.0) = 0.0, "empty norm");
         Assert
           (abs (V - Math.Sqrt (12.5)) <= 4.0 * Real'Model_Epsilon,
            "two component norm");
         Start_Properties;
         Validation_Properties;
         Hermite_Properties;
      end Properties;
   end Checks;
   package Checks32 is new Checks (Float);
   package Checks64 is new Checks (Long_Float);
   procedure Replay is
   begin
      Checks32.Replay;
      Checks64.Replay;
   end Replay;
   procedure Properties is
   begin
      Checks32.Properties;
      Checks64.Properties;
   end Properties;
end Control_Checks;
