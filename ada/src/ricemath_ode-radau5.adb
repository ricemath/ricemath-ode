with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Ode.Radau5
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Product (A, B : Natural) return Natural
   is (if B /= 0 and then A > Natural'Last / B then Natural'Last else A * B);
   function Radau5_Work_Len (N : Natural) return Natural
   is (Product (Product (N, N), 6)
       + Natural'Min
           (Product (N, 16), Natural'Last - Product (Product (N, N), 6)));
   function Radau5_Fd_Work_Len (N : Natural) return Natural
   is (Radau5_Work_Len (N)
       + Natural'Min (Product (N, 3), Natural'Last - Radau5_Work_Len (N)));
   function Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Invalid (Name, Reason : String) return Result
   is (False,
       (Invalid_Input,
        To_Unbounded_String (Name),
        To_Unbounded_String (Reason)));
   procedure Radau5_Interp
     (Theta : Real; Y0, Z : Vec; Out_Y : in out Vec; E : out Result)
   is
      N        : constant Natural := Y0'Length;
      S6       : constant Real := Math.Sqrt (Real (Long_Float'(6.0)));
      C        : constant array (0 .. 2) of Real :=
        [(Real (Long_Float'(4.0)) - S6) / Real (Long_Float'(10.0)),
         (Real (Long_Float'(4.0)) + S6) / Real (Long_Float'(10.0)),
         1.0];
      W        : array (0 .. 2) of Real;
      P, Q, Cj : Real;
   begin
      if not Finite (Theta) then
         E := Invalid ("theta", "must be finite");
      elsif N = 0 then
         E := Invalid ("y0", "must hold at least one value");
      elsif (for some V of Y0 => not Finite (V)) then
         E := Invalid ("y0", "each value must be finite");
      elsif Z'Length < Product (N, 3) then
         E := Invalid ("z", "is shorter than the length that is needed");
      elsif Out_Y'Length < N then
         E := Invalid ("out", "is shorter than the length that is needed");
      else
         for J in 0 .. 2 loop
            case J is
               when 0      =>
                  P := C (1);
                  Q := C (2);

               when 1      =>
                  P := C (0);
                  Q := C (2);

               when others =>
                  P := C (0);
                  Q := C (1);
            end case;
            Cj := C (J);
            W (J) :=
              Theta * (Theta - P) * (Theta - Q) / (Cj * (Cj - P) * (Cj - Q));
         end loop;
         for K in 0 .. N - 1 loop
            Out_Y (Out_Y'First + K) :=
              Y0 (Y0'First + K)
              + (W (0)
                 * Z (Z'First + K)
                 + W (1) * Z (Z'First + N + K)
                 + W (2) * Z (Z'First + 2 * N + K));
         end loop;
         E := (True, 0.0);
      end if;
   end Radau5_Interp;
end Ricemath_Ode.Radau5;
