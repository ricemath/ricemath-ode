with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package body Ricemath_Ode.Bdf
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   function Product (A, B : Natural) return Natural
   is (if B /= 0 and then A > Natural'Last / B then Natural'Last else A * B);
   function Sum (A, B : Natural) return Natural
   is (A + Natural'Min (B, Natural'Last - A));
   function Bdf_Work_Len (N : Natural) return Natural
   is (Sum (Product (Product (N, N), 2), Product (N, 23)));
   function Bdf_Fd_Work_Len (N : Natural) return Natural
   is (Sum (Bdf_Work_Len (N), Product (N, 3)));
   function Bdf_Band_Work_Len (N, Kl, Ku : Natural) return Natural
   is (Sum
         (Product
            (Product (Sum (Sum (Product (Kl, 2), Ku), 1), N), 2),
          Product (N, 23)));
   function Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Invalid (Name, Reason : String) return Result
   is (False,
       (Invalid_Input,
        To_Unbounded_String (Name),
        To_Unbounded_String (Reason)));
   procedure Bdf_Interp
     (S : Real; Order : Natural; D : Vec; Out_Y : in out Vec; E : out Result)
   is
      N : constant Natural := Out_Y'Length;
      W : Real := 1.0;
   begin
      if not Finite (S) then
         E := Invalid ("s", "must be finite");
      elsif Order = 0 or else Order > 5 then
         E := Invalid ("order", "must be 1 to 5");
      elsif N = 0 then
         E := Invalid ("out", "must hold at least one value");
      elsif D'Length < Product (N, Order + 1) then
         E := Invalid ("d", "is shorter than the length that is needed");
      else
         Out_Y := (others => 0.0);
         for J in 0 .. Order loop
            if J > 0 then
               W := W * (S + Real (J - 1)) / Real (J);
            end if;
            for K in 0 .. N - 1 loop
               Out_Y (Out_Y'First + K) :=
                 Out_Y (Out_Y'First + K) + W * D (D'First + J * N + K);
            end loop;
         end loop;
         E := (True, 0.0);
      end if;
   end Bdf_Interp;
end Ricemath_Ode.Bdf;
