--  Ricemath_Ode: ordinary differential equation solvers.
--  This root package holds the parts that need no float arithmetic.
--  The generic child Ricemath_Ode.Generic_Types holds the error value and the options.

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

end Ricemath_Ode;
