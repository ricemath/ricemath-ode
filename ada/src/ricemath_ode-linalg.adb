with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package body Ricemath_Ode.Linalg
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   function Invalid (Name, Reason : String) return Result
   is (False,
       (Invalid_Input,
        To_Unbounded_String (Name),
        To_Unbounded_String (Reason)));
   function Length_Check (Name : String; Have, Need : Natural) return Result
   is (if Have < Need
       then
         Invalid (Name, "is shorter than the length that the function needs")
       else (Success => True, Value => 0.0));
   function Shape (A : Vec; N : Natural) return Result
   is (if N = 0
       then Invalid ("n", "must be positive")
       elsif N > Natural'Last / N
       then Invalid ("a", "matrix size overflows usize")
       else Length_Check ("a", A'Length, N * N));
   function Factors (A : Vec; N : Natural; P : Pivots) return Result;
   function Factors (A : Vec; N : Natural; P : Pivots) return Result is
      E : constant Result := Shape (A, N);
   begin
      if not E.Success then
         return E;
      end if;
      declare
         L : constant Result := Length_Check ("pivots", P'Length, N);
      begin
         if not L.Success then
            return L;
         end if;
      end;
      for J in 0 .. N - 1 loop
         if P (P'First + J) >= N then
            return Invalid ("pivots", "each pivot must be less than n");
         end if;
      end loop;
      return E;
   end Factors;
   procedure Swap (A : in out Vec; I, J : Integer);
   procedure Swap (A : in out Vec; I, J : Integer) is
      X : constant Real := A (I);
   begin
      A (I) := A (J);
      A (J) := X;
   end Swap;
   procedure Lu_Factor
     (A : in out Vec; N : Natural; P : in out Pivots; E : out Result)
   is
      function Pos (I, J : Natural) return Integer
      is (A'First + I * N + J);
      Pivot : Natural;
      Big   : Real;
   begin
      E := Shape (A, N);
      if E.Success then
         E := Length_Check ("pivots", P'Length, N);
      end if;
      if not E.Success then
         return;
      end if;
      for C in 0 .. N - 1 loop
         Pivot := C;
         Big := 0.0;
         for R in C .. N - 1 loop
            if abs A (Pos (R, C)) > Big then
               Big := abs A (Pos (R, C));
               Pivot := R;
            end if;
         end loop;
         P (P'First + C) := Pivot;
         if Big = 0.0 then
            E := (False, (Singular_Matrix, C));
            return;
         end if;
         for J in 0 .. N - 1 loop
            Swap (A, Pos (C, J), Pos (Pivot, J));
         end loop;
         for R in C + 1 .. N - 1 loop
            A (Pos (R, C)) := A (Pos (R, C)) / A (Pos (C, C));
            for J in C + 1 .. N - 1 loop
               A (Pos (R, J)) :=
                 A (Pos (R, J)) - A (Pos (R, C)) * A (Pos (C, J));
            end loop;
         end loop;
      end loop;
   end Lu_Factor;
   procedure Lu_Solve
     (A : Vec; N : Natural; P : Pivots; B : in out Vec; E : out Result)
   is
      function Pos (I, J : Natural) return Integer
      is (A'First + I * N + J);
      S : Real;
   begin
      E := Factors (A, N, P);
      if E.Success then
         E := Length_Check ("b", B'Length, N);
      end if;
      if not E.Success then
         return;
      end if;
      for I in 0 .. N - 1 loop
         if A (Pos (I, I)) = 0.0 then
            E := (False, (Singular_Matrix, I));
            return;
         end if;
      end loop;
      for I in 0 .. N - 1 loop
         Swap (B, B'First + I, B'First + P (P'First + I));
      end loop;
      for I in 0 .. N - 1 loop
         S := B (B'First + I);
         for J in 0 .. I - 1 loop
            S := S - A (Pos (I, J)) * B (B'First + J);
         end loop;
         B (B'First + I) := S;
      end loop;
      for I in reverse 0 .. N - 1 loop
         S := B (B'First + I);
         for J in I + 1 .. N - 1 loop
            S := S - A (Pos (I, J)) * B (B'First + J);
         end loop;
         B (B'First + I) := S / A (Pos (I, I));
      end loop;
   end Lu_Solve;
   function Lu_Det (A : Vec; N : Natural; P : Pivots) return Result is
      E : constant Result := Factors (A, N, P);
      D : Real := 1.0;
   begin
      if not E.Success then
         return E;
      end if;
      for I in 0 .. N - 1 loop
         D := D * A (A'First + I * N + I);
         D := (if P (P'First + I) = I then D else -D);
      end loop;
      return (True, D);
   end Lu_Det;
   function Matrix_Norm1 (A : Vec; N : Natural) return Result is
      E       : constant Result := Shape (A, N);
      Norm, S : Real := 0.0;
   begin
      if not E.Success then
         return E;
      end if;
      for J in 0 .. N - 1 loop
         S := 0.0;
         for I in 0 .. N - 1 loop
            S := S + abs A (A'First + I * N + J);
         end loop;
         if not (Norm > S) then
            Norm := S;
         end if;
      end loop;
      return (True, Norm);
   end Matrix_Norm1;
end Ricemath_Ode.Linalg;
