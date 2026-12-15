with Ada.Strings.Unbounded;

package Ricemath_Ode
  with SPARK_Mode => On
is
   Version           : constant String := "0.1.1";
   type Error_Kind is
     (Invalid_Input,
      Step_Size_Too_Small,
      Too_Many_Steps,
      Non_Finite_Value,
      Singular_Matrix);
   type Stats is record
      Steps       : Natural := 0;
      Accepted    : Natural := 0;
      Rejected    : Natural := 0;
      Evaluations : Natural := 0;
      Jacobians   : Natural := 0;
   end record;
   Default_Max_Steps : constant := 100_000;
   Default_RTol_C64  : constant Long_Float := 1.0e-3;
   Default_ATol_C64  : constant Long_Float := 1.0e-6;
   generic
      type Real is digits <>;
      --  Float arithmetic and text output need SPARK_Mode Off.
   package Generic_Types with SPARK_Mode => Off is
      use Ada.Strings.Unbounded;
      type Error (Kind : Error_Kind := Invalid_Input) is record
         case Kind is
            when Invalid_Input =>
               Name   : Unbounded_String;
               Reason : Unbounded_String;

            when Step_Size_Too_Small | Too_Many_Steps | Non_Finite_Value =>
               T : Real := 0.0;
               case Kind is
                  when Step_Size_Too_Small =>
                     H : Real := 0.0;

                  when others =>
                     null;
               end case;

            when Singular_Matrix =>
               Column : Natural := 0;
         end case;
      end record;
      function Message (E : Error) return String;
      function Number_Image (V : Real) return String;
      type Options is record
         RTol               : Real := Real (Default_RTol_C64);
         ATol               : Real := Real (Default_ATol_C64);
         First_Step         : Real := 0.0;
         Max_Step           : Real := Real'Last;
         Unbounded_Max_Step : Boolean := True;
         Max_Steps          : Positive := Default_Max_Steps;
      end record;
      function Default_Options return Options;
   end Generic_Types;
end Ricemath_Ode;
