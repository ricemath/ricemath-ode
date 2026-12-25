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
         (Product (Product (Sum (Sum (Product (Kl, 2), Ku), 1), N), 2),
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
         Out_Y := [others => 0.0];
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
   procedure Bdf_Fixed
     (Order : Natural;
      Steps : Natural;
      F     : not null access procedure (T : Real; Y : Vec; DY : out Vec);
      Jac   : not null access procedure (T : Real; Y : Vec; J : out Vec);
      T0, H : Real;
      Hist  : Vec;
      Y     : in out Vec;
      Work  : Vec;
      P     : in out Linear.Pivots;
      E     : out Result)
   is
      N     : constant Natural := Y'Length;
      Tol   : constant Real := 16.0 * Real'Model_Epsilon;
      type Rows is array (0 .. 5) of Real;
      Gam   : Rows := [others => 0.0];
      D     : Vec (0 .. (Order + 2) * N - 1) := [others => 0.0];
      Tmp   : Vec (0 .. (Order + 1) * N - 1) := [others => 0.0];
      Yp    : Vec (0 .. N - 1) := [others => 0.0];
      Psi   : Vec (0 .. N - 1) := [others => 0.0];
      Dc    : Vec (0 .. N - 1) := [others => 0.0];
      Dl    : Vec (0 .. N - 1) := [others => 0.0];
      Er    : Vec (0 .. N - 1) := [others => 0.0];
      Fv    : Vec (0 .. N - 1) := [others => 0.0];
      Jm    : Vec (0 .. N * N - 1) := [others => 0.0];
      Lu    : Vec (0 .. N * N - 1) := [others => 0.0];
      T     : Real;
      Tn    : Real;
      Ok    : Boolean;
      R     : Result;
      function Check return Result;
      function Check return Result is
      begin
         if not Finite (T0) then
            return Invalid ("t0", "must be finite");
         elsif not Finite (H) then
            return Invalid ("h", "must be finite");
         elsif H = 0.0 then
            return Invalid ("h", "must not be 0");
         elsif Order = 0 or else Order > 5 then
            return Invalid ("order", "must be 1 to 5");
         elsif N = 0 then
            return Invalid ("y", "must hold at least one value");
         elsif (for some V of Y => not Finite (V)) then
            return Invalid ("y", "each value must be finite");
         elsif Hist'Length < Product (N, Order + 1) then
            return Invalid ("hist", "is shorter than the length it needs");
         elsif Work'Length < Bdf_Work_Len (N) then
            return Invalid ("work", "is shorter than the length it needs");
         elsif P'Length < N then
            return Invalid ("pivots", "is shorter than the length it needs");
         end if;
         return (True, 0.0);
      end Check;
      procedure Newton (Order_K : Natural; Ok : out Boolean);
      procedure Newton (Order_K : Natural; Ok : out Boolean) is
         Gk   : constant Real := Gam (Order_K);
         Size : Real;
         Lp   : Linear.Pivots (0 .. N - 1) := [others => 0];
         Rl   : Result;
      begin
         Ok := False;
         Dc := [others => 0.0];
         for It in 1 .. 20 loop
            for K in 0 .. N - 1 loop
               Er (K) := Yp (K) + Dc (K);
            end loop;
            F (Tn, Er, Fv);
            Jac (Tn, Er, Jm);
            for K in 0 .. N * N - 1 loop
               Lu (K) := -(H / Gk) * Jm (K);
            end loop;
            for K in 0 .. N - 1 loop
               Lu (K * N + K) := Lu (K * N + K) + 1.0;
            end loop;
            Linear.Lu_Factor (Lu, N, Lp, Rl);
            if not Rl.Success then
               return;
            end if;
            for K in 0 .. N - 1 loop
               Dl (K) := -(Dc (K) + (Psi (K) - H * Fv (K)) / Gk);
            end loop;
            Linear.Lu_Solve (Lu, N, Lp, Dl, Rl);
            if not Rl.Success then
               return;
            end if;
            Size := 0.0;
            for K in 0 .. N - 1 loop
               Dc (K) := Dc (K) + Dl (K);
               Size :=
                 Real'Max (Size, abs Dl (K) / Real'Max (abs Yp (K), 1.0));
            end loop;
            if Size <= Tol then
               Ok := True;
               return;
            end if;
         end loop;
      end Newton;
   begin
      R := Check;
      if not R.Success then
         E := R;
         return;
      end if;
      P := [others => 0];
      for J in 1 .. 5 loop
         Gam (J) := Gam (J - 1) + 1.0 / Real (J);
      end loop;
      for K in 0 .. (Order + 1) * N - 1 loop
         Tmp (K) := Hist (Hist'First + K);
      end loop;
      for J in 0 .. Order loop
         for K in 0 .. N - 1 loop
            D (J * N + K) := Tmp ((Order - J) * N + K);
         end loop;
         for K in 0 .. Order * N - 1 loop
            Tmp (K) := Tmp (K + N) - Tmp (K);
         end loop;
      end loop;
      T := T0 + H * Real (Order);
      for Step in 1 .. Steps loop
         Tn := T + H;
         for K in 0 .. N - 1 loop
            declare
               Sy : Real := 0.0;
               Ss : Real := 0.0;
            begin
               for J in 0 .. Order loop
                  Sy := Sy + D (J * N + K);
                  Ss := Ss + Gam (J) * D (J * N + K);
               end loop;
               Yp (K) := Sy;
               Psi (K) := Ss;
            end;
         end loop;
         Newton (Order, Ok);
         if not Ok then
            E := (False, (Too_Many_Steps, T));
            return;
         end if;
         for K in 0 .. N - 1 loop
            D ((Order + 1) * N + K) := Dc (K);
            for J in reverse 0 .. Order loop
               D (J * N + K) := D (J * N + K) + D ((J + 1) * N + K);
            end loop;
         end loop;
         T := Tn;
      end loop;
      for K in 0 .. N - 1 loop
         Y (Y'First + K) := D (K);
      end loop;
      E := (True, 0.0);
   end Bdf_Fixed;
end Ricemath_Ode.Bdf;
