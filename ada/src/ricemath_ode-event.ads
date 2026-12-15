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
package Ricemath_Ode.Event with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   subtype Vector is Control.Vector;
   type Event_Options is record
      Solve     : Types.Options;
      Direction : Integer := 0;
   end record;
   --  Store solve options and dimensionless direction zero. No errors.
   function New_Event_Options (Options : Types.Options) return Event_Options
   is ((Options, 0));
   --  Store dimensionless direction; solving checks -1,0,1. No errors here.
   function With_Direction
     (Options : Event_Options; Direction : Integer) return Event_Options
   is ((Options.Solve, Direction));
   type Event is record
      Found    : Boolean;
      T        : Real;
      Counters : Stats;
   end record;
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Event;

         when False =>
            Fault : Types.Error;
      end case;
   end record;
   --  Integrate y'=f(t,y) to the first sign change; bisect cubic Hermite.
   --  T has time units, Y state units; a starting zero is ignored.
   --  Checks t0,t1,y,options,work (Work_Len+n); Solve_With errors follow.
   procedure Solve_Event
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      G       : not null access function (T : Real; Y : Vector) return Real;
      T0, T1  : Real;
      Y       : in out Vector;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Result);
   --  Same formula and units, crossing direction follows integration order.
   --  Invalid direction is checked before all inputs and callbacks.
   procedure Solve_Event_Dir
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      G       : not null access function (T : Real; Y : Vector) return Real;
      T0, T1  : Real;
      Y       : in out Vector;
      Options : Event_Options;
      Work    : in out Vector;
      Output  : out Result);
end Ricemath_Ode.Event;
