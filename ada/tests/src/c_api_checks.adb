with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Ode.C_Api;

package body C_Api_Checks is
   procedure Run is
   begin
      Assert (Ricemath_Ode.C_Api.Ok = 0, "C API success code");
   end Run;
end C_Api_Checks;
