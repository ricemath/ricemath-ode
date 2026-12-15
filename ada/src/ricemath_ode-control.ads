with Interfaces;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   with function Sqrt (X : Real) return Real;
   with function Power (X, Y : Real) return Real;
package Ricemath_Ode.Control with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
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
   --  Dimensionless tolerances and positive step limits; invalid fields in order.
   function Validate_Options (O : Types.Options) return Result;
   --  Dimensionless sqrt(sum((err/(atol+rtol*max(abs(y0),abs(y1))))**2)/n).
   --  ATol has state units. Empty err gives zero; bad scales give NaN/inf.
   --  No errors. Sqrt and Power use the matching elementary functions.
   function Error_Norm (Err, Y0, Y1 : Vector; ATol, RTol : Real) return Real;
   --  Time units: min(100*h0,h1,abs(t1-t0)); one RHS probe.
   --  h0=0.01*d0/d1, h1=(0.01/max(d1,d2))**(1/(q+1)); small-norm fallbacks.
   --  Invalid_Input checks t0,t1,y,f0,options,work (2*y0 length), in order.
   procedure Initial_Step
     (F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y0, F0  : Vector;
      Q       : Interfaces.Unsigned_32;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Result);
end Ricemath_Ode.Control;
