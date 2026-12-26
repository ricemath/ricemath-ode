package Ricemath_Ode.Dae
  with
    SPARK_Mode => Off  --  Saturating arithmetic follows the Rust operations.
is
   --  n*n+24*n scalar entries, saturating on overflow; no errors.
   function Dae_Work_Len (N : Natural) return Natural;
   --  Dae_Work_Len(n)+4*n scalar entries, saturating on overflow.
   function Dae_Fd_Work_Len (N : Natural) return Natural;
   --  Band_Len(n,kl,ku)+24*n scalar entries, saturating on overflow, with
   --  Band_Len = (2*kl+ku+1)*n.
   function Dae_Band_Work_Len (N, Kl, Ku : Natural) return Natural;
   --  2*n*n+6*n scalar entries, saturating on overflow.
   function Dae_Consistent_Start_Work_Len (N : Natural) return Natural;
   --  Dae_Consistent_Start_Work_Len(n)+4*n scalar entries, saturating.
   function Dae_Consistent_Start_Fd_Work_Len (N : Natural) return Natural;
end Ricemath_Ode.Dae;
