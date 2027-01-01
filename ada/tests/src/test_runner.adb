with Ada.Command_Line;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Ode;
with Fixture_Checks;
with Linalg_Checks;
with Dop853_Checks;
with C_Api_Checks;

procedure Test_Runner is
   use Ada.Strings.Unbounded;
   use AUnit.Assertions;
   use type AUnit.Status;

   package Float_Types is new Ricemath_Ode.Generic_Types (Float);
   package Long_Types is new Ricemath_Ode.Generic_Types (Long_Float);
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   procedure Check_Control (Unused : in out Fixture);
   procedure Check_Control (Unused : in out Fixture) is
   begin
      Fixture_Checks.Control;
   end Check_Control;
   procedure Check_Tables (Unused : in out Fixture);
   procedure Check_Bits (Unused : in out Fixture);
   procedure Check_Edges (Unused : in out Fixture);
   procedure Check_Tables (Unused : in out Fixture) is
   begin
      Fixture_Checks.Tables;
   end Check_Tables;
   procedure Check_Bits (Unused : in out Fixture) is
   begin
      Fixture_Checks.Bits;
   end Check_Bits;
   procedure Check_Edges (Unused : in out Fixture) is
   begin
      Fixture_Checks.Edges;
   end Check_Edges;
   procedure Check_Linalg (Unused : in out Fixture);
   procedure Check_Linalg (Unused : in out Fixture) is
   begin
      Linalg_Checks.Run;
   end Check_Linalg;
   procedure Check_Dop853 (Unused : in out Fixture);
   procedure Check_Dop853 (Unused : in out Fixture) is
   begin
      Dop853_Checks.Run;
   end Check_Dop853;
   procedure Check_C_Api (Unused : in out Fixture);
   procedure Check_C_Api (Unused : in out Fixture) is
   begin
      C_Api_Checks.Run;
   end Check_C_Api;
   generic
      type Real is digits <>;
      with package Types is new Ricemath_Ode.Generic_Types (Real);
   procedure Check_Texts (Unused : in out Fixture);
   procedure Check_Texts (Unused : in out Fixture) is
      use Types;
      Invalid    : constant Error :=
        (Kind   => Ricemath_Ode.Invalid_Input,
         Name   => To_Unbounded_String ("rtol"),
         Reason => To_Unbounded_String ("must be finite"));
      Small      : constant Error :=
        (Kind => Ricemath_Ode.Step_Size_Too_Small, T => 0.5, H => 1.0E-20);
      Many       : constant Error :=
        (Kind => Ricemath_Ode.Too_Many_Steps, T => 2.0);
      Non_Finite : constant Error :=
        (Kind => Ricemath_Ode.Non_Finite_Value, T => 0.1);
      Singular   : constant Error :=
        (Ricemath_Ode.Singular_Matrix, Column => 3);
   begin
      Assert
        (Message (Invalid) = "invalid input rtol: must be finite", "invalid");
      Assert
        (Message (Small)
         = "step size 0.00000000000000000001 too small at t = 0.5",
         "small");
      Assert (Message (Many) = "too many steps, stopped at t = 2", "many");
      Assert
        (Message (Non_Finite) = "non-finite value of f at t = 0.1",
         "non finite");
      Assert (Message (Singular) = "singular matrix at column 3", "singular");
      Assert (Number_Image (-0.0) = "-0", "negative zero");
   end Check_Texts;
   generic
      type Real is digits <>;
      with package Types is new Ricemath_Ode.Generic_Types (Real);
   procedure Check_Constants (Unused : in out Fixture);
   procedure Check_Constants (Unused : in out Fixture) is
      use Types;
      Defaults : constant Options := Default_Options;
   begin
      Assert
        (To_String (To_Unbounded_String (Ricemath_Ode.Version)) = "0.1.2",
         "Version equals Cargo.toml");
      Assert (Defaults.Max_Steps = 100_000, "max steps");
      Assert (Defaults.RTol = Real (Long_Float'Value ("0.001")), "rtol");
      Assert (Defaults.ATol = Real (Long_Float'Value ("0.000001")), "atol");
      Assert (Defaults.Unbounded_Max_Step, "max step");
   end Check_Constants;
   procedure Float_Texts is new Check_Texts (Float, Float_Types);
   procedure Long_Texts is new Check_Texts (Long_Float, Long_Types);
   procedure Float_Constants is new Check_Constants (Float, Float_Types);
   procedure Long_Constants is new Check_Constants (Long_Float, Long_Types);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Fixture tables", Check_Tables'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create ("Rust libm bits", Check_Bits'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create ("Reader edges", Check_Edges'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create ("Float texts", Float_Texts'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create
           ("Float constants", Float_Constants'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create ("Long_Float texts", Long_Texts'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create
           ("Long_Float constants", Long_Constants'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create
           ("ODE fixtures and properties", Check_Control'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create
           ("Linalg fixtures and properties",
            Check_Linalg'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create
           ("DOP853 fixtures and edges", Check_Dop853'Unrestricted_Access));
      Result.Add_Test
        (Caller.Create
           ("C API language gaps replay", Check_C_Api'Unrestricted_Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
