with Ricemath_Ode.Linalg;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   type Vec is array (Integer range <>) of Real;
package Ricemath_Ode.Rosenbrock23 with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package Linear is new Ricemath_Ode.Linalg (Real, Types, Vec);
   subtype Pivots is Linear.Pivots;
   subtype Result is Linear.Result;
   --  n*n+9*n scalar entries, saturating on overflow; no errors.
   function Rosenbrock23_Work_Len (N : Natural) return Natural;
   --  n*n+12*n scalar entries, saturating on overflow; no errors.
   function Rosenbrock23_Fd_Work_Len (N : Natural) return Natural;
   --  W=I-h*J/(2+sqrt(2)); order two, order-three error estimate.
   --  y_new=y+h*k2; err=(h/6)*(k1-2*k2+k3), with W stage solves.
   --  T,H have time units; Out_Y holds n states then n state errors.
   --  Jac writes row-major df/dy (1/time) and df/dt (state/time**2).
   --  Invalid_Input checks t,h,y,out,work,pivots; zero W pivot is singular.
   procedure Rosenbrock23_Step
     (F           :
        not null access procedure (T : Real; Y : Vec; DY : out Vec);
      Jac         :
        not null access procedure (T : Real; Y : Vec; J, JT : out Vec);
      T, H        : Real;
      Y           : Vec;
      Out_Y, Work : in out Vec;
      P           : in out Pivots;
      E           : out Result);
   --  Forward-difference Jacobian with n+1 calls of F. F0=F(t,y).
   --  Column j: h=sqrt(eps)*max(|yj|,1), h=(yj+h)-yj. JT: same step in t.
   --  JY is row-major df/dy (1/time); JT is df/dt (state/time**2).
   --  Work (2*n entries) is validated only. F cannot report errors.
   --  Invalid_Input: t,y,f0,jy,jt,work, in that order.
   procedure Fd_Jacobian
     (F          : not null access procedure (T : Real; Y : Vec; DY : out Vec);
      T          : Real;
      Y, F0      : Vec;
      JY, JT     : in out Vec;
      Work       : Vec;
      E          : out Result);
end Ricemath_Ode.Rosenbrock23;
