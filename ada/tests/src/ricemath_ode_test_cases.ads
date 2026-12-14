with AUnit.Test_Cases;

package Ricemath_Ode_Test_Cases is

   type Float_Case is new AUnit.Test_Cases.Test_Case with null record;
   type Long_Float_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Float_Case);
   overriding function Name (T : Float_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Long_Float_Case);
   overriding function Name (T : Long_Float_Case) return AUnit.Message_String;

end Ricemath_Ode_Test_Cases;
