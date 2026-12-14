with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Ricemath_Ode_Test_Cases;

procedure Test_Runner is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      AUnit.Test_Suites.Add_Test
        (Result, new Ricemath_Ode_Test_Cases.Float_Case);
      AUnit.Test_Suites.Add_Test
        (Result, new Ricemath_Ode_Test_Cases.Long_Float_Case);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
