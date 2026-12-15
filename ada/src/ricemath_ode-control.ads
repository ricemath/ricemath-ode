with Interfaces;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   with function Sqrt (X : Real) return Real;
   with function Power (X, Y : Real) return Real;
package Ricemath_Ode.Control
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   type Vector is array (Integer range <>) of Real;
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Real;
         when False =>
            Fault : Types.Error;
      end case;
   end record;

   --  Dimensionless RMS sqrt(sum((err/scale)**2)/n), in index order.
   --  scale = atol + rtol * max(abs(y0), abs(y1)); atol has state units.
   --  Empty err gives zero. No errors; invalid scales give NaN or infinity.
   --  Sqrt and Power must be the matching libm ports for the Real type.
   function Error_Norm
     (Err, Y0, Y1 : Vector; ATol, RTol : Real) return Real;

   --  Returns min(100*h0,h1,abs(t1-t0)), in time units, with one RHS probe.
   --  h0 = 0.01*d0/d1 (or 1e-6 for small norms);
   --  h1 = (0.01/max(d1,d2))**(1/(q+1)), with the constant-RHS fallback.
   --  Invalid_Input checks t0, t1, y, f0, options, then work, in that order.
   --  Work holds at least 2*y0'Length values. First/Max_Step do not cap it.
   procedure Initial_Step
     (F       : not null access procedure
        (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y0, F0  : Vector;
      Q       : Interfaces.Unsigned_32;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Result);
end Ricemath_Ode.Control;
