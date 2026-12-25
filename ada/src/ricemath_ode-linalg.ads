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
   --  PA=LU, row-major, first largest pivot. L unitless; U matrix units.
   --  Invalid_Input: n,a,pivots; Singular_Matrix: zero pivot column.
   procedure Lu_Factor
     (A : in out Vec; N : Natural; P : in out Pivots; E : out Result);
   --  Ax=b by swaps, forward L, backward U; x has b/A units.
   --  Invalid_Input: n,a,pivots,b, then Singular_Matrix for zero U diagonal.
   procedure Lu_Solve
     (A : Vec; N : Natural; P : Pivots; B : in out Vec; E : out Result);
   --  det(A)=product(Uii)*swap signs; matrix units to power n.
   --  Invalid_Input: n,a,pivots.
   function Lu_Det (A : Vec; N : Natural; P : Pivots) return Result;
   --  max_j sum_i abs(Aij), in matrix units, rows summed in order.
   --  Invalid_Input: n,a, including matrix size overflow.
   function Matrix_Norm1 (A : Vec; N : Natural) return Result;
   --  A^T x=b from Lu_Factor output: U^T, L^T, then reversed swaps.
   --  Invalid_Input: n,a,pivots,b; Singular_Matrix: zero U diagonal.
   procedure Lu_Solve_Transpose
     (A : Vec; N : Natural; P : Pivots; B : in out Vec; E : out Result);
   --  Reciprocal 1-norm condition estimate, at most five Hager rounds.
   --  Anorm is Matrix_Norm1 of the original matrix, in matrix units.
   --  Work needs 2*n entries and is validated only; the estimate is
   --  unitless. Invalid_Input: n,a,pivots,anorm,work; Singular_Matrix.
   function Lu_Rcond1
     (A : Vec; N : Natural; P : Pivots; Anorm : Real; Work : Vec)
      return Result;
   --  (2*kl+ku+1)*n entries of the band storage, saturating; no errors.
   function Band_Len (N, Kl, Ku : Natural) return Natural;
   --  PA=LU of a band matrix (kl lower, ku upper bands). Ab is column by
   --  column, each column 2*kl+ku+1 entries (LAPACK layout); the first kl
   --  entries of a column are free space. P gets the pivot row of each column.
   --  Invalid_Input: n,ab,pivots; Singular_Matrix: zero pivot column.
   procedure Band_Lu_Factor
     (Ab : in out Vec; N, Kl, Ku : Natural; P : in out Pivots; E : out Result);
   --  Ax=b from Band_Lu_Factor output; x has b/A units.
   --  Invalid_Input: n,ab,pivots,b, then Singular_Matrix (zero U diagonal).
   procedure Band_Lu_Solve
     (Ab        : Vec;
      N, Kl, Ku : Natural;
      P         : Pivots;
      B         : in out Vec;
      E         : out Result);
   --  det(A)=product(Uii)*swap signs. Invalid_Input: n,ab,pivots.
   function Band_Lu_Det
     (Ab : Vec; N, Kl, Ku : Natural; P : Pivots) return Result;
end Ricemath_Ode.Linalg;
