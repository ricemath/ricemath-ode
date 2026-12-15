with Ricemath_Ode.Control;
with Ricemath_Ode.Step;
with Ricemath_Ode.Solve;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   with package Control is new
     Ricemath_Ode.Control
       (Real  => Real,
        Types => Types,
        Sqrt  => <>,
        Power => <>);
   with package Steps is new Ricemath_Ode.Step (Real, Types, Control.Vector);
   with package Solvers is new
     Ricemath_Ode.Solve (Real, Types, Control, Steps);
package Ricemath_Ode.Dense with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   subtype Vector is Control.Vector;
   --  Sample cubic Hermite steps, local error O(h**4), at T_Out (time units).
   --  Y_Out groups have state units. Extra output entries are kept.
   --  Invalid_Input checks t0,y,t_out,y_out; then Solve_With errors apply.
   procedure Solve_Dense
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0      : Real;
      Y       : in out Vector;
      T_Out   : Vector;
      Y_Out   : in out Vector;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Solvers.Result);
   --  Sum h*(y0+y1)/2+h*h*(f0-f1)/12 in state*time units. Reset integral.
   --  Checks t0,t1,y,integral; nonzero duration has Solve_With errors.
   procedure Solve_Integral
     (Tab         : Steps.Tableau;
      F           :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1      : Real;
      Y, Integral : in out Vector;
      Options     : Types.Options;
      Work        : in out Vector;
      Output      : out Solvers.Result);
end Ricemath_Ode.Dense;
