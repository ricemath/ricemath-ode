with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ricemath_Ode.Dop853_Coeffs;

package body Ricemath_Ode.Dop853
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package C renames Ricemath_Ode.Dop853_Coeffs;
   Kept : constant := 13;
   All_Stages : constant := 16;
   Dense : constant := 7;

   function Product (A, B : Natural) return Natural
   is (if B /= 0 and then A > Natural'Last / B then Natural'Last else A * B);
   function Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Invalid (Name, Reason : String) return Result
   is (False,
       (Invalid_Input,
        To_Unbounded_String (Name),
        To_Unbounded_String (Reason)));
   function Short (Name : String) return Result
   is (Invalid (Name, "is shorter than the length that is needed"));

   --  Out_V = sum over the first Count stages of A(Row,j)*stage j.
   procedure Combine_A
     (Row : Natural; K : Vec; N, Count : Natural; Out_V : out Vec);
   procedure Combine_A
     (Row : Natural; K : Vec; N, Count : Natural; Out_V : out Vec) is
   begin
      for M in 0 .. N - 1 loop
         Out_V (Out_V'First + M) := 0.0;
      end loop;
      for J in 0 .. Count - 1 loop
         declare
            Cj : constant Real := Real (C.A (Row, J));
         begin
            for M in 0 .. N - 1 loop
               Out_V (Out_V'First + M) :=
                 Out_V (Out_V'First + M) + Cj * K (K'First + J * N + M);
            end loop;
         end;
      end loop;
   end Combine_A;

   procedure Combine_E
     (W : C.Vec13; K : Vec; N : Natural; Out_V : out Vec);
   procedure Combine_E
     (W : C.Vec13; K : Vec; N : Natural; Out_V : out Vec) is
   begin
      for M in 0 .. N - 1 loop
         Out_V (Out_V'First + M) := 0.0;
      end loop;
      for J in 0 .. Kept - 1 loop
         declare
            Cj : constant Real := Real (W (J));
         begin
            for M in 0 .. N - 1 loop
               Out_V (Out_V'First + M) :=
                 Out_V (Out_V'First + M) + Cj * K (K'First + J * N + M);
            end loop;
         end;
      end loop;
   end Combine_E;

   procedure Dop853_Step
     (F                           :
        not null access procedure (T : Real; Y : Vec; DY : out Vec);
      T, H                        : Real;
      Y                           : Vec;
      K, Y_New, Err5, Err3        : in out Vec;
      E                           : out Result)
   is
      N : constant Natural := Y'Length;
   begin
      if not Finite (T) then
         E := Invalid ("t", "must be finite");
      elsif not Finite (H) then
         E := Invalid ("h", "must be finite");
      elsif N = 0 then
         E := Invalid ("y", "must hold at least one value");
      elsif K'Length < Product (Kept, N) then
         E := Short ("k");
      elsif Y_New'Length < N then
         E := Short ("y_new");
      elsif Err5'Length < N then
         E := Short ("err5");
      elsif Err3'Length < N then
         E := Short ("err3");
      else
         declare
            Tmp : Vec (0 .. N - 1) := [others => 0.0];
            Ki  : Vec (0 .. N - 1) := [others => 0.0];
         begin
            for I in 1 .. Kept - 2 loop
               Combine_A (I, K, N, I, Tmp);
               for M in 0 .. N - 1 loop
                  Tmp (M) := Y (Y'First + M) + H * Tmp (M);
               end loop;
               F (T + Real (C.C (I)) * H, Tmp, Ki);
               for M in 0 .. N - 1 loop
                  K (K'First + I * N + M) := Ki (M);
               end loop;
            end loop;
            Combine_A (Kept - 1, K, N, Kept - 1, Tmp);
            for M in 0 .. N - 1 loop
               Tmp (M) := Y (Y'First + M) + H * Tmp (M);
               Y_New (Y_New'First + M) := Tmp (M);
            end loop;
            F (T + H, Tmp, Ki);
            for M in 0 .. N - 1 loop
               K (K'First + (Kept - 1) * N + M) := Ki (M);
            end loop;
            Combine_E (C.E5, K, N, Tmp);
            for M in 0 .. N - 1 loop
               Err5 (Err5'First + M) := H * Tmp (M);
            end loop;
            Combine_E (C.E3, K, N, Tmp);
            for M in 0 .. N - 1 loop
               Err3 (Err3'First + M) := H * Tmp (M);
            end loop;
         end;
         E := (True, 0.0);
      end if;
   end Dop853_Step;

   procedure Dop853_Dense_Prepare
     (F        : not null access procedure (T : Real; Y : Vec; DY : out Vec);
      T, H     : Real;
      Y, Y_New : Vec;
      K, Rc    : in out Vec;
      E        : out Result)
   is
      N : constant Natural := Y'Length;
   begin
      if not Finite (T) then
         E := Invalid ("t", "must be finite");
      elsif not Finite (H) then
         E := Invalid ("h", "must be finite");
      elsif N = 0 then
         E := Invalid ("y", "must hold at least one value");
      elsif Y_New'Length < N then
         E := Short ("y_new");
      elsif K'Length < Product (All_Stages, N) then
         E := Short ("k");
      elsif Rc'Length < Product (Dense, N) then
         E := Short ("rc");
      else
         declare
            Tmp : Vec (0 .. N - 1) := [others => 0.0];
            Ki  : Vec (0 .. N - 1) := [others => 0.0];
            R0  : constant Integer := Rc'First;
            K0  : constant Integer := K'First;
         begin
            for I in Kept .. All_Stages - 1 loop
               Combine_A (I, K, N, I, Tmp);
               for M in 0 .. N - 1 loop
                  Tmp (M) := Y (Y'First + M) + H * Tmp (M);
               end loop;
               F (T + Real (C.C (I)) * H, Tmp, Ki);
               for M in 0 .. N - 1 loop
                  K (K0 + I * N + M) := Ki (M);
               end loop;
            end loop;
            for Row in 0 .. 3 loop
               for M in 0 .. N - 1 loop
                  Tmp (M) := 0.0;
               end loop;
               for J in 0 .. All_Stages - 1 loop
                  declare
                     Cj : constant Real := Real (C.D (Row, J));
                  begin
                     for M in 0 .. N - 1 loop
                        Tmp (M) := Tmp (M) + Cj * K (K0 + J * N + M);
                     end loop;
                  end;
               end loop;
               for M in 0 .. N - 1 loop
                  Rc (R0 + (3 + Row) * N + M) := H * Tmp (M);
               end loop;
            end loop;
            for M in 0 .. N - 1 loop
               declare
                  D  : constant Real :=
                    Y_New (Y_New'First + M) - Y (Y'First + M);
                  B  : constant Real := H * K (K0 + M) - D;
                  F1 : constant Real := K (K0 + (Kept - 1) * N + M);
               begin
                  Rc (R0 + M) := D;
                  Rc (R0 + N + M) := B;
                  Rc (R0 + 2 * N + M) := D - H * F1 - B;
               end;
            end loop;
         end;
         E := (True, 0.0);
      end if;
   end Dop853_Dense_Prepare;

   procedure Dop853_Dense_Eval
     (T0, H : Real; Y0, Rc : Vec; T : Real; Out_Y : in out Vec)
   is
      N     : constant Natural := Y0'Length;
      Theta : constant Real := (T - T0) / H;
      S     : constant Real := 1.0 - Theta;
      Acc, W : Real;
   begin
      for M in 0 .. Natural'Min (N, Out_Y'Length) - 1 loop
         Acc := 0.0;
         for I in reverse 0 .. Dense - 1 loop
            W := (if I mod 2 = 0 then S else Theta);
            Acc := Rc (Rc'First + I * N + M) + W * Acc;
         end loop;
         Out_Y (Out_Y'First + M) := Y0 (Y0'First + M) + Theta * Acc;
      end loop;
   end Dop853_Dense_Eval;
end Ricemath_Ode.Dop853;
