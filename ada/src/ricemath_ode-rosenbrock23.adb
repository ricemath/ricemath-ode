with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Ode.Rosenbrock23
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Product (A, B : Natural) return Natural
   is (if B /= 0 and then A > Natural'Last / B then Natural'Last else A * B);
   function Rosenbrock23_Work_Len (N : Natural) return Natural
   is (Product (N, N)
       + Natural'Min (Product (N, 9), Natural'Last - Product (N, N)));
   function Rosenbrock23_Fd_Work_Len (N : Natural) return Natural
   is (Rosenbrock23_Work_Len (N)
       + Natural'Min
           (Product (N, 3), Natural'Last - Rosenbrock23_Work_Len (N)));
   function Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Invalid (Name, Reason : String) return Result
   is (False,
       (Invalid_Input,
        To_Unbounded_String (Name),
        To_Unbounded_String (Reason)));
   function Length_Check (Name : String; Have, Need : Natural) return Result
   is (if Have < Need
       then
         Invalid (Name, "is shorter than the length that the function needs")
       else (True, 0.0));
   function Inputs
     (T, H : Real; Y, Out_Y, Work : Vec; P : Pivots) return Result
   is (if not Finite (T)
       then Invalid ("t", "must be finite")
       elsif not Finite (H)
       then Invalid ("h", "must be finite")
       elsif Y'Length = 0
       then Invalid ("y", "must hold at least one value")
       elsif (for some V of Y => not Finite (V))
       then Invalid ("y", "each value must be finite")
       elsif Out_Y'Length < Product (Y'Length, 2)
       then Length_Check ("out", Out_Y'Length, Product (Y'Length, 2))
       elsif Work'Length < Rosenbrock23_Work_Len (Y'Length)
       then
         Length_Check ("work", Work'Length, Rosenbrock23_Work_Len (Y'Length))
       else Length_Check ("pivots", P'Length, Y'Length));
   procedure Estimate
     (H, HD                        : Real;
      W, JT, K1, K2, F1, F2, Start : Vec;
      Err                          : in out Vec;
      P                            : Pivots;
      E                            : out Result);
   procedure Estimate
     (H, HD                        : Real;
      W, JT, K1, K2, F1, F2, Start : Vec;
      Err                          : in out Vec;
      P                            : Pivots;
      E                            : out Result)
   is
      E32 : constant Real := Real (Long_Float'(6.0)) + Math.Sqrt (2.0);
   begin
      for I in 0 .. K1'Length - 1 loop
         Err (Err'First + I) :=
           F2 (F2'First + I)
           - E32 * (K2 (K2'First + I) - F1 (F1'First + I))
           - 2.0 * (K1 (K1'First + I) - Start (Start'First + I))
           + HD * JT (JT'First + I);
      end loop;
      Linear.Lu_Solve (W, K1'Length, P, Err, E);
      if not E.Success then
         return;
      end if;
      for I in 0 .. K1'Length - 1 loop
         Err (Err'First + I) :=
           (H / Real (Long_Float'(6.0)))
           * ((K1 (K1'First + I) - 2.0 * K2 (K2'First + I))
              + Err (Err'First + I));
      end loop;
   end Estimate;
   procedure Advance
     (F           :
        not null access procedure (T : Real; Y : Vec; DY : out Vec);
      Jac         :
        not null access procedure (T : Real; Y : Vec; J, JT : out Vec);
      T, H        : Real;
      Y           : Vec;
      Out_Y, Work : in out Vec;
      P           : in out Pivots;
      E           : out Result);
   procedure Advance
     (F           :
        not null access procedure (T : Real; Y : Vec; DY : out Vec);
      Jac         :
        not null access procedure (T : Real; Y : Vec; J, JT : out Vec);
      T, H        : Real;
      Y           : Vec;
      Out_Y, Work : in out Vec;
      P           : in out Pivots;
      E           : out Result)
   is
      N     : constant Natural := Y'Length;
      W     : Vec renames Work (Work'First .. Work'First + N * N - 1);
      JT    : Vec renames Work (W'Last + 1 .. W'Last + N);
      K1    : Vec renames Work (JT'Last + 1 .. JT'Last + N);
      K2    : Vec renames Work (K1'Last + 1 .. K1'Last + N);
      F1    : Vec renames Work (K2'Last + 1 .. K2'Last + N);
      F2    : Vec renames Work (F1'Last + 1 .. F1'Last + N);
      Start : Vec renames Work (F2'Last + 1 .. F2'Last + N);
      Z     : Vec renames Out_Y (Out_Y'First .. Out_Y'First + N - 1);
      Err   : Vec renames Out_Y (Z'Last + 1 .. Z'Last + N);
      HD    : constant Real := H * (1.0 / (2.0 + Math.Sqrt (2.0)));
      HH    : constant Real := H * Real (Long_Float'(0.5));
   begin
      F (T, Y, Start);
      Jac (T, Y, W, JT);
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            W (W'First + I * N + J) :=
              (if I = J then 1.0 else 0.0) - HD * W (W'First + I * N + J);
         end loop;
      end loop;
      Linear.Lu_Factor (W, N, P, E);
      if not E.Success then
         return;
      end if;
      for I in 0 .. N - 1 loop
         K1 (K1'First + I) := Start (Start'First + I) + HD * JT (JT'First + I);
      end loop;
      Linear.Lu_Solve (W, N, P, K1, E);
      if not E.Success then
         return;
      end if;
      for I in 0 .. N - 1 loop
         Z (Z'First + I) := Y (Y'First + I) + HH * K1 (K1'First + I);
      end loop;
      F (T + HH, Z, F1);
      for I in 0 .. N - 1 loop
         K2 (K2'First + I) := F1 (F1'First + I) - K1 (K1'First + I);
      end loop;
      Linear.Lu_Solve (W, N, P, K2, E);
      if not E.Success then
         return;
      end if;
      for I in 0 .. N - 1 loop
         K2 (K2'First + I) := K2 (K2'First + I) + K1 (K1'First + I);
         Z (Z'First + I) := Y (Y'First + I) + H * K2 (K2'First + I);
      end loop;
      F (T + H, Z, F2);
      Estimate (H, HD, W, JT, K1, K2, F1, F2, Start, Err, P, E);
   end Advance;
   procedure Rosenbrock23_Step
     (F           :
        not null access procedure (T : Real; Y : Vec; DY : out Vec);
      Jac         :
        not null access procedure (T : Real; Y : Vec; J, JT : out Vec);
      T, H        : Real;
      Y           : Vec;
      Out_Y, Work : in out Vec;
      P           : in out Pivots;
      E           : out Result) is
   begin
      E := Inputs (T, H, Y, Out_Y, Work, P);
      if E.Success then
         Advance (F, Jac, T, H, Y, Out_Y, Work, P, E);
      end if;
   end Rosenbrock23_Step;
   procedure Fd_Jacobian
     (F          : not null access procedure (T : Real; Y : Vec; DY : out Vec);
      T          : Real;
      Y, F0      : Vec;
      JY, JT     : in out Vec;
      Work       : Vec;
      E          : out Result)
   is
      N    : constant Natural := Y'Length;
      Root : constant Real := Math.Sqrt (Real'Model_Epsilon);
      Ys   : Vec (0 .. N - 1);
      Fp   : Vec (0 .. N - 1);
      H    : Real;
   begin
      if not Finite (T) then
         E := Invalid ("t", "must be finite");
      elsif N = 0 then
         E := Invalid ("y", "must hold at least one value");
      elsif (for some V of Y => not Finite (V)) then
         E := Invalid ("y", "each value must be finite");
      else
         E := Length_Check ("f0", F0'Length, N);
         if E.Success then
            E := Length_Check ("jy", JY'Length, Product (N, N));
         end if;
         if E.Success then
            E := Length_Check ("jt", JT'Length, N);
         end if;
         if E.Success then
            E := Length_Check ("work", Work'Length, Product (N, 2));
         end if;
      end if;
      if not E.Success then
         return;
      end if;
      for J in 0 .. N - 1 loop
         H := Root * Real'Max (abs Y (Y'First + J), 1.0);
         H := (Y (Y'First + J) + H) - Y (Y'First + J);
         Ys := Y;
         Ys (J) := Y (Y'First + J) + H;
         F (T, Ys, Fp);
         for I in 0 .. N - 1 loop
            JY (JY'First + I * N + J) := (Fp (I) - F0 (F0'First + I)) / H;
         end loop;
      end loop;
      H := Root * Real'Max (abs T, 1.0);
      H := (T + H) - T;
      F (T + H, Y, Fp);
      for I in 0 .. N - 1 loop
         JT (JT'First + I) := (Fp (I) - F0 (F0'First + I)) / H;
      end loop;
   end Fd_Jacobian;
end Ricemath_Ode.Rosenbrock23;
