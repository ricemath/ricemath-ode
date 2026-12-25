with Ricemath_Ode.Linalg;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   type Vec is array (Integer range <>) of Real;
package Ricemath_Ode.Dop853 with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package Linear is new Ricemath_Ode.Linalg (Real, Types, Vec);
   subtype Result is Linear.Result;
   --  One step of DOP853 (order 8). On entry K(0..n-1) holds f(t,y).
   --  K holds 13 stages (stage j at j*n..j*n+n-1) after the step; stage 12
   --  is f(t+h,y_new). Err5 and Err3 are the two error vectors (state units).
   --  T and H have time units; Y and Y_New have state units. F is called 12
   --  times. Invalid_Input checks t,h,y,k,y_new,err5,err3, in that order.
   procedure Dop853_Step
     (F                           :
        not null access procedure (T : Real; Y : Vec; DY : out Vec);
      T, H                        : Real;
      Y                           : Vec;
      K, Y_New, Err5, Err3        : in out Vec;
      E                           : out Result);
   --  Dense output of order 7 for the step just made by Dop853_Step.
   --  K holds 16 stages (the first 13 from the step), Rc holds 7*n values.
   --  F is called 3 times. Invalid_Input checks t,h,y,y_new,k,rc.
   procedure Dop853_Dense_Prepare
     (F        : not null access procedure (T : Real; Y : Vec; DY : out Vec);
      T, H     : Real;
      Y, Y_New : Vec;
      K, Rc    : in out Vec;
      E        : out Result);
   --  y(t) from the 7 vectors of Rc; theta=(t-t0)/h. No call of F, no
   --  errors. Out_Y gets n=Y0'Length values (state units).
   procedure Dop853_Dense_Eval
     (T0, H : Real; Y0, Rc : Vec; T : Real; Out_Y : in out Vec);
end Ricemath_Ode.Dop853;
