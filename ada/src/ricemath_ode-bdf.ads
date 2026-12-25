with Ricemath_Ode.Linalg;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   type Vec is array (Integer range <>) of Real;
package Ricemath_Ode.Bdf with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package Linear is new Ricemath_Ode.Linalg (Real, Types, Vec);
   subtype Result is Linear.Result;
   --  2*n*n+23*n scalar entries, saturating on overflow; no errors.
   function Bdf_Work_Len (N : Natural) return Natural;
   --  Bdf_Work_Len(n)+3*n scalar entries, saturating on overflow.
   function Bdf_Fd_Work_Len (N : Natural) return Natural;
   --  2*(2*kl+ku+1)*n+23*n scalar entries, saturating on overflow.
   function Bdf_Band_Work_Len (N, Kl, Ku : Natural) return Natural;
   --  State inside a step: out=sum_j d_j*s(s+1)..(s+j-1)/j! for j=0..order.
   --  S is unit-free; D holds (order+1)*n differences, row by row, in state
   --  units; Out_Y has n values. Order is 1 to 5.
   --  Invalid_Input checks s, order, out and d.
   procedure Bdf_Interp
     (S : Real; Order : Natural; D : Vec; Out_Y : in out Vec; E : out Result);
end Ricemath_Ode.Bdf;
