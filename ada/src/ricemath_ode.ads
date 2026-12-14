with Ada.Strings.Unbounded;

--  Ricemath_Ode: ordinary differential equation solvers.
--  The root parts need no float arithmetic.
--  The generic package Generic_Types holds the error value and the options.

package Ricemath_Ode with SPARK_Mode => On is

   --  The version of the crate. It equals the version in Cargo.toml.
   Version : constant String := "0.1.1";

   --  The kinds of error. One kind for each variant of the Rust Error enum.
   type Error_Kind is
     (Invalid_Input,
      Step_Size_Too_Small,
      Too_Many_Steps,
      Non_Finite_Value,
      Singular_Matrix);

   --  The counts of a run (the Rust Stats struct).
   type Stats is record
      Steps       : Natural := 0;
      Rejected    : Natural := 0;
      Evaluations : Natural := 0;
      Jacobians   : Natural := 0;
   end record;

   --  The default for the largest number of steps (the Rust Options default).
   Default_Max_Steps : constant := 100_000;

   --  The default relative and absolute tolerance, as Long_Float constants.
   --  A constant that Rust builds from an f64 is built as Real (C64).
   Default_RTol_C64 : constant Long_Float := 1.0e-3;
   Default_ATol_C64 : constant Long_Float := 1.0e-6;

   --  SPARK_Mode is Off: the unit does float arithmetic and text output.
   generic
      type Real is digits <>;
   package Generic_Types with SPARK_Mode => Off is

      use Ada.Strings.Unbounded;

      --  An error is a value, not an exception.
      --  The Rust Error enum has the same variants.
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

      --  The text of the Rust Display of the error.
      function Message (E : Error) return String;

      --  The text of a number as the Rust Display of f32 or f64 writes it.
      function Number_Image (V : Real) return String;

      --  The options of the adaptive solvers (the Rust Options struct).
      type Options is record
         RTol       : Real := Real (Default_RTol_C64);
         ATol       : Real := Real (Default_ATol_C64);
         First_Step : Real := 0.0;
         Max_Step   : Real := Real'Last;
         Unbounded_Max_Step : Boolean := True;
         Max_Steps  : Positive := Default_Max_Steps;
      end record;

      --  The default options.
      --  Max_Step is unbounded (the Rust default is infinity).
      function Default_Options return Options;

   end Generic_Types;

end Ricemath_Ode;
