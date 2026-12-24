with Ricemath_Ode.Linalg;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   type Vec is array (Integer range <>) of Real;
package Ricemath_Ode.Radau5 with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package Linear is new Ricemath_Ode.Linalg (Real, Types, Vec);
   subtype Result is Linear.Result;
   --  6*n*n+16*n scalar entries, saturating on overflow; no errors.
   function Radau5_Work_Len (N : Natural) return Natural;
   --  Radau5_Work_Len(n)+3*n scalar entries, saturating on overflow.
   function Radau5_Fd_Work_Len (N : Natural) return Natural;
   --  State inside a step: out=y0+sum_k L_k(theta)*z_k, with the Lagrange
   --  basis of the nodes 0, c1, c2, c3 for the nodes c1, c2, c3.
   --  Theta is unit-free; Y0 and Out_Y are state units; Z holds 3*n values.
   --  Invalid_Input checks theta, y0, z and out.
   procedure Radau5_Interp
     (Theta : Real; Y0, Z : Vec; Out_Y : in out Vec; E : out Result);
end Ricemath_Ode.Radau5;
