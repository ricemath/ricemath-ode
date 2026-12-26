package body Ricemath_Ode.Dae
  with SPARK_Mode => Off  --  Saturating arithmetic follows the Rust operations.
is
   function Product (A, B : Natural) return Natural
   is (if B /= 0 and then A > Natural'Last / B then Natural'Last else A * B);
   function Sum (A, B : Natural) return Natural
   is (A + Natural'Min (B, Natural'Last - A));
   function Dae_Work_Len (N : Natural) return Natural
   is (Sum (Product (N, N), Product (N, 24)));
   function Dae_Fd_Work_Len (N : Natural) return Natural
   is (Sum (Dae_Work_Len (N), Product (N, 4)));
   function Dae_Band_Work_Len (N, Kl, Ku : Natural) return Natural
   is (Sum
         (Product (Sum (Sum (Product (Kl, 2), Ku), 1), N), Product (N, 24)));
   function Dae_Consistent_Start_Work_Len (N : Natural) return Natural
   is (Sum (Product (Product (N, N), 2), Product (N, 6)));
   function Dae_Consistent_Start_Fd_Work_Len (N : Natural) return Natural
   is (Sum (Dae_Consistent_Start_Work_Len (N), Product (N, 4)));
end Ricemath_Ode.Dae;
