with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package body Ricemath_Ode.Linalg
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   function Invalid (Name, Reason : String) return Result;
   function Invalid (Name, Reason : String) return Result
   is (False,
       (Invalid_Input,
        To_Unbounded_String (Name),
        To_Unbounded_String (Reason)));
   function Length_Check (Name : String; Have, Need : Natural) return Result;
   function Length_Check (Name : String; Have, Need : Natural) return Result
   is (if Have < Need
       then
         Invalid (Name, "is shorter than the length that the function needs")
       else (Success => True, Value => 0.0));
   function Shape (A : Vector; N : Natural) return Result;
   function Shape (A : Vector; N : Natural) return Result
   is (if N = 0
       then Invalid ("n", "must be positive")
       elsif N > Natural'Last / N
       then Invalid ("a", "matrix size overflows usize")
       else Length_Check ("a", A'Length, N * N));
   function Sat_Add (A, B : Natural) return Natural;
   function Sat_Add (A, B : Natural) return Natural
   is (A + Natural'Min (B, Natural'Last - A));
   function Sat_Mul (A, B : Natural) return Natural;
   function Sat_Mul (A, B : Natural) return Natural
   is (if B /= 0 and then A > Natural'Last / B then Natural'Last else A * B);
   function Band_Len (N, KL, KU : Natural) return Natural
   is (Sat_Mul (Sat_Add (Sat_Add (Sat_Mul (KL, 2), KU), 1), N));
   function Band_Shape (AB : Vector; N, KL, KU : Natural) return Result;
   function Band_Shape (AB : Vector; N, KL, KU : Natural) return Result
   is (if N = 0
       then Invalid ("n", "must be positive")
       else Length_Check ("ab", AB'Length, Band_Len (N, KL, KU)));
   function Check_Pivots
     (P    : Pivot_Vector;
      N    : Natural;
      Band : Boolean := False;
      KL   : Natural := 0) return Result;
   function Check_Pivots
     (P    : Pivot_Vector;
      N    : Natural;
      Band : Boolean := False;
      KL   : Natural := 0) return Result
   is
      E : constant Result := Length_Check ("pivots", P'Length, N);
   begin
      if not E.Success then
         return E;
      end if;
      for J in 0 .. N - 1 loop
         if P (P'First + J) >= N
           or else (Band
                    and then (P (P'First + J) < J
                              or else P (P'First + J) - J > KL))
         then
            return
              Invalid
                ("pivots",
                 (if Band
                  then "each pivot must be in its column band"
                  else "each pivot must be less than n"));
         end if;
      end loop;
      return (Success => True, Value => 0.0);
   end Check_Pivots;
   function Factors (A : Vector; N : Natural; P : Pivot_Vector) return Result;
   function Factors (A : Vector; N : Natural; P : Pivot_Vector) return Result
   is
      E : constant Result := Shape (A, N);
   begin
      if not E.Success then
         return E;
      end if;
      return Check_Pivots (P, N);
   end Factors;
   procedure Swap (A : in out Vector; I, J : Integer);
   procedure Swap (A : in out Vector; I, J : Integer) is
      X : constant Real := A (I);
   begin
      A (I) := A (J);
      A (J) := X;
   end Swap;
   procedure Lu_Factor
     (A      : in out Vector;
      N      : Natural;
      Pivots : in out Pivot_Vector;
      Output : out Result)
   is
      function Pos (I, J : Natural) return Integer
      is (A'First + I * N + J);
      P       : Natural;
      Largest : Real;
   begin
      Output := Shape (A, N);
      if not Output.Success then
         return;
      end if;
      Output := Length_Check ("pivots", Pivots'Length, N);
      if not Output.Success then
         return;
      end if;
      for C in 0 .. N - 1 loop
         P := C;
         Largest := 0.0;
         for R in C .. N - 1 loop
            if abs A (Pos (R, C)) > Largest then
               Largest := abs A (Pos (R, C));
               P := R;
            end if;
         end loop;
         Pivots (Pivots'First + C) := P;
         if Largest = 0.0 then
            Output := (False, (Singular_Matrix, C));
            return;
         end if;
         for J in 0 .. N - 1 loop
            Swap (A, Pos (C, J), Pos (P, J));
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
     (A      : Vector;
      N      : Natural;
      Pivots : Pivot_Vector;
      B      : in out Vector;
      Output : out Result)
   is
      function Pos (I, J : Natural) return Integer
      is (A'First + I * N + J);
      S : Real;
   begin
      Output := Factors (A, N, Pivots);
      if not Output.Success then
         return;
      end if;
      Output := Length_Check ("b", B'Length, N);
      if not Output.Success then
         return;
      end if;
      for I in 0 .. N - 1 loop
         if A (Pos (I, I)) = 0.0 then
            Output := (False, (Singular_Matrix, I));
            return;
         end if;
      end loop;
      for I in 0 .. N - 1 loop
         Swap (B, B'First + I, B'First + Pivots (Pivots'First + I));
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
   procedure Band_Lu_Factor
     (AB        : in out Vector;
      N, KL, KU : Natural;
      Pivots    : in out Pivot_Vector;
      Output    : out Result)
   is
      W, D, Below, Offset : Natural;
      Largest             : Real;
      function Pos (J, K : Natural) return Integer
      is (AB'First + J * W + K);
   begin
      Output := Band_Shape (AB, N, KL, KU);
      if not Output.Success then
         return;
      end if;
      Output := Length_Check ("pivots", Pivots'Length, N);
      if not Output.Success then
         return;
      end if;
      W := Band_Len (N, KL, KU) / N;
      D := KL + KU;
      for J in 0 .. N - 1 loop
         AB (Pos (J, 0) .. Pos (J, 0) + KL - 1) := [others => 0.0];
      end loop;
      for J in 0 .. N - 1 loop
         Below := Natural'Min (KL, N - 1 - J);
         Offset := 0;
         Largest := 0.0;
         for R in 0 .. Below loop
            if abs AB (Pos (J, D + R)) > Largest then
               Largest := abs AB (Pos (J, D + R));
               Offset := R;
            end if;
         end loop;
         Pivots (Pivots'First + J) := J + Offset;
         if Largest = 0.0 then
            Output := (False, (Singular_Matrix, J));
            return;
         end if;
         Swap (AB, Pos (J, D), Pos (J, D + Offset));
         for R in 1 .. Below loop
            AB (Pos (J, D + R)) := AB (Pos (J, D + R)) / AB (Pos (J, D));
         end loop;
         for Shift in 1 .. Natural'Min (D, N - 1 - J) loop
            Swap
              (AB,
               Pos (J + Shift, D - Shift),
               Pos (J + Shift, D - Shift + Offset));
            for R in 1 .. Below loop
               AB (Pos (J + Shift, D - Shift + R)) :=
                 AB (Pos (J + Shift, D - Shift + R))
                 - AB (Pos (J, D + R)) * AB (Pos (J + Shift, D - Shift));
            end loop;
         end loop;
      end loop;
   end Band_Lu_Factor;
   function Band_Factors
     (AB : Vector; N, KL, KU : Natural; P : Pivot_Vector) return Result;
   function Band_Factors
     (AB : Vector; N, KL, KU : Natural; P : Pivot_Vector) return Result
   is
      E : constant Result := Band_Shape (AB, N, KL, KU);
   begin
      if not E.Success then
         return E;
      end if;
      return Check_Pivots (P, N, True, KL);
   end Band_Factors;
   procedure Band_Lu_Solve
     (AB        : Vector;
      N, KL, KU : Natural;
      Pivots    : Pivot_Vector;
      B         : in out Vector;
      Output    : out Result)
   is
      W, D : Natural;
      S    : Real;
      function Pos (J, K : Natural) return Integer
      is (AB'First + J * W + K);
   begin
      Output := Band_Factors (AB, N, KL, KU, Pivots);
      if not Output.Success then
         return;
      end if;
      Output := Length_Check ("b", B'Length, N);
      if not Output.Success then
         return;
      end if;
      W := Band_Len (N, KL, KU) / N;
      D := KL + KU;
      for I in 0 .. N - 1 loop
         if AB (Pos (I, D)) = 0.0 then
            Output := (False, (Singular_Matrix, I));
            return;
         end if;
      end loop;
      for J in 0 .. N - 1 loop
         Swap (B, B'First + J, B'First + Pivots (Pivots'First + J));
         for R in 1 .. Natural'Min (KL, N - 1 - J) loop
            B (B'First + J + R) :=
              B (B'First + J + R) - AB (Pos (J, D + R)) * B (B'First + J);
         end loop;
      end loop;
      for I in reverse 0 .. N - 1 loop
         S := B (B'First + I);
         for Shift in 1 .. Natural'Min (D, N - 1 - I) loop
            S := S - AB (Pos (I + Shift, D - Shift)) * B (B'First + I + Shift);
         end loop;
         B (B'First + I) := S / AB (Pos (I, D));
      end loop;
   end Band_Lu_Solve;
   function Lu_Det
     (A : Vector; N : Natural; Pivots : Pivot_Vector) return Result
   is
      E : constant Result := Factors (A, N, Pivots);
      D : Real := 1.0;
   begin
      if not E.Success then
         return E;
      end if;
      for I in 0 .. N - 1 loop
         D := D * A (A'First + I * N + I);
         if Pivots (Pivots'First + I) /= I then
            D := -D;
         end if;
      end loop;
      return (True, D);
   end Lu_Det;
   procedure Lu_Solve_Transpose
     (A      : Vector;
      N      : Natural;
      Pivots : Pivot_Vector;
      B      : in out Vector;
      Output : out Result)
   is
      function Pos (I, J : Natural) return Integer
      is (A'First + I * N + J);
   begin
      Output := Factors (A, N, Pivots);
      if not Output.Success then
         return;
      end if;
      Output := Length_Check ("b", B'Length, N);
      if not Output.Success then
         return;
      end if;
      for I in 0 .. N - 1 loop
         if A (Pos (I, I)) = 0.0 then
            Output := (False, (Singular_Matrix, I));
            return;
         end if;
         B (B'First + I) := B (B'First + I) / A (Pos (I, I));
         for J in I + 1 .. N - 1 loop
            B (B'First + J) :=
              B (B'First + J) - A (Pos (I, J)) * B (B'First + I);
         end loop;
      end loop;
      for I in reverse 0 .. N - 1 loop
         for J in 0 .. I - 1 loop
            B (B'First + J) :=
              B (B'First + J) - A (Pos (I, J)) * B (B'First + I);
         end loop;
      end loop;
      for I in reverse 0 .. N - 1 loop
         Swap (B, B'First + I, B'First + Pivots (Pivots'First + I));
      end loop;
   end Lu_Solve_Transpose;
   function Band_Lu_Det
     (AB : Vector; N, KL, KU : Natural; Pivots : Pivot_Vector) return Result
   is
      E : constant Result := Band_Factors (AB, N, KL, KU, Pivots);
      D : Real := 1.0;
   begin
      if not E.Success then
         return E;
      end if;
      for I in 0 .. N - 1 loop
         D := D * AB (AB'First + I * (Band_Len (N, KL, KU) / N) + KL + KU);
         if Pivots (Pivots'First + I) /= I then
            D := -D;
         end if;
      end loop;
      return (True, D);
   end Band_Lu_Det;
   function Matrix_Norm1 (A : Vector; N : Natural) return Result is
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
   function Lu_Rcond1
     (A      : Vector;
      N      : Natural;
      Pivots : Pivot_Vector;
      ANorm  : Real;
      Work   : in out Vector) return Result
   is
      E            : Result := Factors (A, N, Pivots);
      Previous, J  : Natural := N;
      Est, Largest : Real := 0.0;
   begin
      if not E.Success then
         return E;
      end if;
      if not (ANorm >= 0.0 and then ANorm <= Real'Last) then
         return Invalid ("anorm", "must be finite and nonnegative");
      end if;
      E := Length_Check ("work", Work'Length, Sat_Mul (N, 2));
      if not E.Success then
         return E;
      end if;
      if ANorm = 0.0 then
         return (True, 0.0);
      end if;
      declare
         Y : Vector renames Work (Work'First .. Work'First + N - 1);
         Z : Vector renames Work (Work'First + N .. Work'First + 2 * N - 1);
      begin
         for Round in 0 .. 4 loop
            Y := [others => (if Previous = N then 1.0 / Real (N) else 0.0)];
            if Previous < N then
               Y (Y'First + Previous) := 1.0;
            end if;
            Lu_Solve (A, N, Pivots, Y, E);
            if not E.Success then
               return E;
            end if;
            Est := 0.0;
            for I in 0 .. N - 1 loop
               Est := Est + abs Y (Y'First + I);
               Z (Z'First + I) :=
                 (if Y (Y'First + I) >= 0.0 then 1.0 else -1.0);
            end loop;
            Lu_Solve_Transpose (A, N, Pivots, Z, E);
            if not E.Success then
               return E;
            end if;
            J := 0;
            Largest := 0.0;
            for I in 0 .. N - 1 loop
               if abs Z (Z'First + I) > Largest then
                  J := I;
                  Largest := abs Z (Z'First + I);
               end if;
            end loop;
            exit when Round > 0 and then Largest <= Z (Z'First + Previous);
            Previous := J;
         end loop;
      end;
      return (True, (if Est = 0.0 then 0.0 else 1.0 / (ANorm * Est)));
   end Lu_Rcond1;
end Ricemath_Ode.Linalg;
