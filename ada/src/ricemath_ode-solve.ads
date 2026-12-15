with Interfaces;
with Ricemath_Ode.Control;
with Ricemath_Ode.Step;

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
package Ricemath_Ode.Solve with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   subtype Vector is Control.Vector;
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Stats;

         when False =>
            Fault : Types.Error;
      end case;
   end record;
   --  Check finite times, Count>0, then nonempty finite state, in this order.
   function Inputs
     (T0, T1 : Real; Y : Vector; Count : Interfaces.Unsigned_32 := 1)
      return Result;
   --  Shared adaptive checks, with Extra scalar work entries for output.
   function Validate
     (Tab           : Steps.Tableau;
      T0, T1        : Real;
      Y             : Vector;
      O             : Types.Options;
      Work          : Vector;
      Extra         : Natural := 0;
      Check_Tableau : Boolean := True) return Result;
   function Invalid (Name, Reason : String) return Result;
   --  (stages+2)*n scalar entries, saturated at Natural'Last. No errors.
   function Work_Len (Stages, N : Natural) return Natural;
   --  Integrate y'=f(t,y), time T0..T1, state Y, RMS error <=1.
   --  Errors and units are those of Solve_With. No observer stops the run.
   procedure Solve
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y       : in out Vector;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Result);
   --  Accept RMS<=1; h *= clamp(0.9*RMS**(-1/(q+1)),0.2,10).
   --  Time has time units, Y state units; observer true stops at the step end.
   --  Invalid_Input checks tableau,t0,t1,y,options,work in order.
   --  Non_Finite_Value at first RHS; Too_Many_Steps; Step_Size_Too_Small.
   procedure Solve_With
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y       : in out Vector;
      Options : Types.Options;
      Work    : in out Vector;
      Observe :
        not null access function
          (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean;
      Output  : out Result);
end Ricemath_Ode.Solve;
