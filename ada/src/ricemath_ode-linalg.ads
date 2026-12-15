generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   type Vec is array (Integer range <>) of Real;
package Ricemath_Ode.Linalg with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   type Pivots is array (Integer range <>) of Natural;
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Real := 0.0;

         when False =>
            Fault : Types.Error;
      end case;
   end record;
   --  PA=LU, first largest pivot. L is unitless; U has matrix units.
   --  Invalid_Input: n,a,pivots; Singular_Matrix: zero pivot column.
   procedure Lu_Factor
     (A : in out Vec; N : Natural; P : in out Pivots; E : out Result);
   --  Ax=b by swaps, forward L, backward U; x has b/A units.
   --  Invalid_Input: n,a,pivots,b, then Singular_Matrix for zero U diagonal.
   procedure Lu_Solve
     (A : Vec;
      N : Natural;
      P : Pivots;
      B : in out Vec;
      E : out Result);
   --  (2*kl+ku+1)*n dimensionless entries, saturating. No errors.
   function Band_Len (N, KL, KU : Natural) return Natural;
   --  PA=LU: ab[j*w+kl+ku+i-j]=Aij. L unitless; U has matrix units.
   --  Invalid_Input: n,ab,pivots; Singular_Matrix: zero pivot.
   procedure Band_Lu_Factor
     (AB        : in out Vec;
      N, KL, KU : Natural;
      P         : in out Pivots;
      E         : out Result);
   --  Ax=b from band factors; x has b/A units.
   --  Invalid_Input: n,ab,pivots (within column band),b;
   --  Singular_Matrix: first zero diagonal. Errors leave b unchanged.
   procedure Band_Lu_Solve
     (AB        : Vec;
      N, KL, KU : Natural;
      P         : Pivots;
      B         : in out Vec;
      E         : out Result);
   --  det(A)=product(Uii)*swap signs; matrix units to power n.
   --  Invalid_Input: n,a,pivots.
   function Lu_Det (A : Vec; N : Natural; P : Pivots) return Result;
   --  A^T x=b by U^T,L^T,reversed swaps; x has b/A units.
   --  Invalid_Input: n,a,pivots,b; Singular_Matrix at zero U diagonal.
   procedure Lu_Solve_Transpose
     (A : Vec;
      N : Natural;
      P : Pivots;
      B : in out Vec;
      E : out Result);
   --  det(A)=product(Uii)*swap signs; matrix units to power n.
   --  Invalid_Input: n,ab,pivots, including column band checks.
   function Band_Lu_Det
     (AB : Vec; N, KL, KU : Natural; P : Pivots) return Result;
   --  max_j sum_i abs(Aij), in matrix units, rows summed in order.
   --  Invalid_Input: n,a, including matrix size overflow.
   function Matrix_Norm1 (A : Vec; N : Natural) return Result;
   --  Five Hager rounds estimate 1/(anorm*norm1(inv(A))), dimensionless.
   --  Invalid_Input: n,a,pivots,finite nonnegative anorm,2*n work;
   --  Singular_Matrix: zero U diagonal.
   function Lu_Rcond1
     (A     : Vec;
      N     : Natural;
      P     : Pivots;
      ANorm : Real;
      Work  : in out Vec) return Result;
end Ricemath_Ode.Linalg;
