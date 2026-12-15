generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   type Vector is array (Integer range <>) of Real;
package Ricemath_Ode.Step with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   type Coefficients is array (Natural range <>) of Long_Float;
   type Matrix is array (Natural range <>, Natural range <>) of Long_Float;
   type Tableau (Count : Positive) is record
      A                  : Matrix (0 .. Count - 1, 0 .. Count - 1);
      B, E, C            : Coefficients (0 .. Count - 1);
      Order, Error_Order : Natural;
      FSAL               : Boolean;
   end record;
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            null;

         when False =>
            Fault : Types.Error;
      end case;
   end record;
   --  Y_new=y+h*sum(b*k), err=h*sum(e*k); stages use y+h*sum(a*k).
   --  T,H have time units, Y state units, K state/time units. K starts with f.
   --  Invalid_Input checks t,h,y,k,y_new,err in order. Extra output is kept.
   procedure Step
     (Tab           : Tableau;
      F             :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T, H          : Real;
      Y             : Vector;
      K, Y_New, Err : in out Vector;
      Output        : out Result);
end Ricemath_Ode.Step;
