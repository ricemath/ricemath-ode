generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   type Vector is array (Integer range <>) of Real;
package Ricemath_Ode.Linalg with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   type Pivot_Vector is array (Integer range <>) of Natural;
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Real := 0.0;

         when False =>
            Fault : Types.Error;
      end case;
   end record;
   --  PA=LU by Doolittle, first largest pivot; row-major storage.
   --  L is dimensionless, U has matrix units. Invalid_Input: n,a,pivots;
   --  Singular_Matrix: zero pivot column. Extra storage is untouched.
   procedure Lu_Factor
     (A      : in out Vector;
      N      : Natural;
      Pivots : in out Pivot_Vector;
      Output : out Result);
   --  Ax=b by swaps, forward L, backward U; x has b/A units.
   --  Invalid_Input: n,a,pivots,b, then Singular_Matrix for zero U diagonal.
   procedure Lu_Solve
     (A      : Vector;
      N      : Natural;
      Pivots : Pivot_Vector;
      B      : in out Vector;
      Output : out Result);
   --  (2*kl+ku+1)*n dimensionless entries, saturating. No errors.
   function Band_Len (N, KL, KU : Natural) return Natural;
   --  PA=LU in band columns: ab[j*w+kl+ku+i-j]=A[i,j].
   --  L is dimensionless, U has matrix units. Invalid_Input: n,ab,pivots;
   --  Singular_Matrix: zero pivot. Fill slots are cleared before use.
   procedure Band_Lu_Factor
     (AB        : in out Vector;
      N, KL, KU : Natural;
      Pivots    : in out Pivot_Vector;
      Output    : out Result);
   --  Ax=b from band factors; x has b/A units.
   --  Invalid_Input: n,ab,pivots (within column band),b;
   --  Singular_Matrix: first zero diagonal. Errors leave b unchanged.
   procedure Band_Lu_Solve
     (AB        : Vector;
      N, KL, KU : Natural;
      Pivots    : Pivot_Vector;
      B         : in out Vector;
      Output    : out Result);
   --  det(A)=product(Uii)*swap signs; matrix units to power n.
   --  Invalid_Input checks n,a,pivots in order. Zero determinant is valid.
   function Lu_Det
     (A : Vector; N : Natural; Pivots : Pivot_Vector) return Result;
   --  A^T x=b by U^T,L^T,reversed swaps; x has b/A units.
   --  Invalid_Input: n,a,pivots,b; Singular_Matrix at zero U diagonal.
   --  A late zero diagonal can leave b partly changed, as in Rust.
   procedure Lu_Solve_Transpose
     (A      : Vector;
      N      : Natural;
      Pivots : Pivot_Vector;
      B      : in out Vector;
      Output : out Result);
   --  det(A)=product(Uii)*swap signs; matrix units to power n.
   --  Invalid_Input: n,ab,pivots, including column band checks.
   function Band_Lu_Det
     (AB : Vector; N, KL, KU : Natural; Pivots : Pivot_Vector) return Result;
   --  max_j sum_i abs(Aij), in matrix units, rows summed in order.
   --  Invalid_Input: n,a, including matrix size overflow.
   function Matrix_Norm1 (A : Vector; N : Natural) return Result;
   --  Five Hager rounds estimate 1/(anorm*norm1(inv(A))), dimensionless.
   --  Invalid_Input: n,a,pivots,finite nonnegative anorm,2*n work;
   --  Singular_Matrix: zero U diagonal. Zero anorm returns zero.
   function Lu_Rcond1
     (A      : Vector;
      N      : Natural;
      Pivots : Pivot_Vector;
      ANorm  : Real;
      Work   : in out Vector) return Result;
end Ricemath_Ode.Linalg;
