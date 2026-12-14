with Ada.Strings.Unbounded;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Ode;

--  One file holds the runner and the test cases.
--  The routines are local, so they use 'Unrestricted_Access.
procedure Test_Runner is

   use Ada.Strings.Unbounded;
   use AUnit.Test_Cases.Registration;

   package Float_Types is new Ricemath_Ode.Generic_Types (Float);
   package Long_Types is new Ricemath_Ode.Generic_Types (Long_Float);

   type Float_Case is new AUnit.Test_Cases.Test_Case with null record;
   type Long_Float_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Float_Case);
   overriding function Name (T : Float_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Long_Float_Case);
   overriding function Name (T : Long_Float_Case) return AUnit.Message_String;

   --  The version of Cargo.toml is 0.1.1.
   procedure Check_Version (Unused : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Check_Version (Unused : in out AUnit.Test_Cases.Test_Case'Class)
   is
   begin
      AUnit.Assertions.Assert
        (To_String (To_Unbounded_String (Ricemath_Ode.Version)) = "0.1.1",
         "Version is not the Cargo.toml one");
   end Check_Version;

   --  The expected texts are the Display texts of src/error.rs.
   generic
      type Real is digits <>;
      with package Types is new Ricemath_Ode.Generic_Types (Real);
   procedure Check_Texts (Unused : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Check_Texts (Unused : in out AUnit.Test_Cases.Test_Case'Class) is
      use Types;
      Invalid : constant Error :=
        (Kind => Ricemath_Ode.Invalid_Input,
         Name => To_Unbounded_String ("rtol"),
         Reason => To_Unbounded_String ("must be finite"));
      Small : constant Error :=
        (Kind => Ricemath_Ode.Step_Size_Too_Small, T => 0.5, H => 1.0E-20);
      Many : constant Error :=
        (Kind => Ricemath_Ode.Too_Many_Steps, T => 2.0);
      Non_Finite : constant Error :=
        (Kind => Ricemath_Ode.Non_Finite_Value, T => 0.1);
      Singular : constant Error :=
        (Kind => Ricemath_Ode.Singular_Matrix, Column => 3);
   begin
      AUnit.Assertions.Assert
        (Message (Invalid) = "invalid input rtol: must be finite", "invalid");
      AUnit.Assertions.Assert
        (Message (Small)
         = "step size 0.00000000000000000001 too small at t = 0.5",
         "small");
      AUnit.Assertions.Assert
        (Message (Many) = "too many steps, stopped at t = 2", "many");
      AUnit.Assertions.Assert
        (Message (Non_Finite) = "non-finite value of f at t = 0.1",
         "non finite");
      AUnit.Assertions.Assert
        (Message (Singular) = "singular matrix at column 3", "singular");
      AUnit.Assertions.Assert
        (Number_Image (1.0E21) = "1000000000000000000000", "large");
      AUnit.Assertions.Assert (Number_Image (-0.0) = "-0", "negative zero");
      AUnit.Assertions.Assert (Number_Image (123.456) = "123.456", "plain");
   end Check_Texts;

   --  The constants are the Rust defaults of Options and the step limit.
   generic
      type Real is digits <>;
      with package Types is new Ricemath_Ode.Generic_Types (Real);
   procedure Check_Constants
     (Unused : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Check_Constants
     (Unused : in out AUnit.Test_Cases.Test_Case'Class)
   is
      use Types;
      Defaults : constant Options := Default_Options;
   begin
      AUnit.Assertions.Assert
        (Integer'Value ("100000") = Ricemath_Ode.Default_Max_Steps,
         "max steps");
      AUnit.Assertions.Assert (Defaults.Max_Steps = 100_000, "option steps");
      AUnit.Assertions.Assert
        (Defaults.RTol = Real (Long_Float'Value ("0.001")), "rtol");
      AUnit.Assertions.Assert
        (Defaults.ATol = Real (Long_Float'Value ("0.000001")), "atol");
      AUnit.Assertions.Assert (Defaults.Unbounded_Max_Step, "max step");
   end Check_Constants;

   procedure Float_Texts is new Check_Texts (Float, Float_Types);
   procedure Long_Texts is new Check_Texts (Long_Float, Long_Types);
   procedure Float_Constants is new Check_Constants (Float, Float_Types);
   procedure Long_Constants is new Check_Constants (Long_Float, Long_Types);

   overriding procedure Register_Tests (T : in out Float_Case) is
   begin
      Register_Routine
        (T, Check_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Float_Texts'Unrestricted_Access, "Float error texts");
      Register_Routine
        (T, Float_Constants'Unrestricted_Access, "Float constants");
   end Register_Tests;

   overriding function Name (T : Float_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Float");
   end Name;

   overriding procedure Register_Tests (T : in out Long_Float_Case) is
   begin
      Register_Routine
        (T, Long_Texts'Unrestricted_Access, "Long_Float error texts");
      Register_Routine
        (T, Long_Constants'Unrestricted_Access, "Long_Float constants");
   end Register_Tests;

   overriding function Name (T : Long_Float_Case)
     return AUnit.Message_String
   is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Long_Float");
   end Name;

   One : aliased Float_Case;
   Two : aliased Long_Float_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      AUnit.Test_Suites.Add_Test (Result, One'Unchecked_Access);
      AUnit.Test_Suites.Add_Test (Result, Two'Unchecked_Access);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
