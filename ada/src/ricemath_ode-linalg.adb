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
   procedure Lu_Solve_Transpose
     (A : Vec; N : Natural; P : Pivots; B : in out Vec; E : out Result)
   is
      function Pos (I, J : Natural) return Integer
      is (A'First + I * N + J);
      F : constant Integer := B'First;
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
         B (F + I) := B (F + I) / A (Pos (I, I));
         for J in I + 1 .. N - 1 loop
            B (F + J) := B (F + J) - A (Pos (I, J)) * B (F + I);
         end loop;
      end loop;
      for I in reverse 0 .. N - 1 loop
         for J in 0 .. I - 1 loop
            B (F + J) := B (F + J) - A (Pos (I, J)) * B (F + I);
         end loop;
      end loop;
      for I in reverse 0 .. N - 1 loop
         Swap (B, F + I, F + P (P'First + I));
      end loop;
   end Lu_Solve_Transpose;
   function Rcond1_Check
     (A : Vec; N : Natural; P : Pivots; Anorm : Real; Work : Vec)
      return Result;
   function Rcond1_Check
     (A : Vec; N : Natural; P : Pivots; Anorm : Real; Work : Vec) return Result
   is
      E : Result := Factors (A, N, P);
   begin
      if not E.Success then
         return E;
      end if;
      if Anorm /= Anorm or else abs Anorm > Real'Last or else Anorm < 0.0 then
         return Invalid ("anorm", "must be finite and nonnegative");
      end if;
      E :=
        Length_Check
          ("work",
           Work'Length,
           (if N > Natural'Last / 2 then Natural'Last else 2 * N));
      return E;
   end Rcond1_Check;
   procedure Largest_Entry (Z : Vec; J : out Natural; Largest : out Real);
   procedure Largest_Entry (Z : Vec; J : out Natural; Largest : out Real) is
   begin
      J := 0;
      Largest := 0.0;
      for I in Z'Range loop
         if abs Z (I) > Largest then
            J := I;
            Largest := abs Z (I);
         end if;
      end loop;
   end Largest_Entry;
   function Lu_Rcond1
     (A : Vec; N : Natural; P : Pivots; Anorm : Real; Work : Vec) return Result
   is
      E        : Result := Rcond1_Check (A, N, P, Anorm, Work);
      Previous : Natural := N;
      Est      : Real := 0.0;
      J        : Natural;
      Largest  : Real;
   begin
      if not E.Success then
         return E;
      end if;
      if Anorm = 0.0 then
         return (True, 0.0);
      end if;
      declare
         Y : Vec (0 .. N - 1);
         Z : Vec (0 .. N - 1);
      begin
         for Round in 0 .. 4 loop
            Y := [others => (if Previous = N then 1.0 / Real (N) else 0.0)];
            if Previous < N then
               Y (Previous) := 1.0;
            end if;
            Lu_Solve (A, N, P, Y, E);
            if not E.Success then
               return E;
            end if;
            Est := 0.0;
            for V of Y loop
               Est := Est + abs V;
            end loop;
            for I in Y'Range loop
               Z (I) := (if Y (I) >= 0.0 then 1.0 else -1.0);
            end loop;
            Lu_Solve_Transpose (A, N, P, Z, E);
            if not E.Success then
               return E;
            end if;
            Largest_Entry (Z, J, Largest);
            if Round > 0 and then Previous < N and then Largest <= Z (Previous)
            then
               exit;
            end if;
            Previous := J;
         end loop;
      end;
      return (True, (if Est = 0.0 then 0.0 else 1.0 / (Anorm * Est)));
   end Lu_Rcond1;
   function Band_Len (N, Kl, Ku : Natural) return Natural is
      W : constant Long_Long_Integer :=
        2 * Long_Long_Integer (Kl) + Long_Long_Integer (Ku) + 1;
   begin
      if N /= 0
        and then W > Long_Long_Integer (Natural'Last) / Long_Long_Integer (N)
      then
         return Natural'Last;
      end if;
      return Natural (W * Long_Long_Integer (N));
   end Band_Len;
   function Band_Shape (Ab : Vec; N, Kl, Ku : Natural) return Result
   is (if N = 0
       then Invalid ("n", "must be positive")
       else Length_Check ("ab", Ab'Length, Band_Len (N, Kl, Ku)));
   --  Each pivot must be in its column band: j <= p <= n-1 and p-j <= kl.
   function Band_Pivots (P : Pivots; N, Kl : Natural) return Result;
   function Band_Pivots (P : Pivots; N, Kl : Natural) return Result is
      L : constant Result := Length_Check ("pivots", P'Length, N);
   begin
      if not L.Success then
         return L;
      end if;
      for J in 0 .. N - 1 loop
         declare
            V : constant Natural := P (P'First + J);
         begin
            if V < J or else V >= N or else V - J > Kl then
               return
                 Invalid ("pivots", "each pivot must be in its column band");
            end if;
         end;
      end loop;
      return (Success => True, Value => 0.0);
   end Band_Pivots;
   procedure Band_Lu_Factor
     (Ab : in out Vec; N, Kl, Ku : Natural; P : in out Pivots; E : out Result)
   is
      Diag                   : constant Natural := Kl + Ku;
      W                      : constant Natural := Diag + Kl + 1;
      function Col (J : Natural) return Integer
      is (Ab'First + J * W);
      Below, Off, Pos, Other : Natural;
      Big, Upper             : Real;
   begin
      E := Band_Shape (Ab, N, Kl, Ku);
      if E.Success then
         E := Length_Check ("pivots", P'Length, N);
      end if;
      if not E.Success then
         return;
      end if;
      for J in 0 .. N - 1 loop
         for R in 0 .. Kl - 1 loop
            Ab (Col (J) + R) := 0.0;
         end loop;
      end loop;
      for J in 0 .. N - 1 loop
         Below := Natural'Min (Kl, N - 1 - J);
         Pos := Col (J) + Diag;
         Big := 0.0;
         Off := 0;
         for R in 0 .. Below loop
            if abs Ab (Pos + R) > Big then
               Big := abs Ab (Pos + R);
               Off := R;
            end if;
         end loop;
         P (P'First + J) := J + Off;
         if Big = 0.0 then
            E := (False, (Singular_Matrix, J));
            return;
         end if;
         Swap (Ab, Pos, Pos + Off);
         for R in 1 .. Below loop
            Ab (Pos + R) := Ab (Pos + R) / Ab (Pos);
         end loop;
         for S in 1 .. Natural'Min (Diag, N - 1 - J) loop
            Other := Col (J + S) + Diag - S;
            Swap (Ab, Other, Other + Off);
            Upper := Ab (Other);
            for R in 1 .. Below loop
               Ab (Other + R) := Ab (Other + R) - Ab (Pos + R) * Upper;
            end loop;
         end loop;
      end loop;
   end Band_Lu_Factor;
   procedure Band_Lu_Solve
     (Ab        : Vec;
      N, Kl, Ku : Natural;
      P         : Pivots;
      B         : in out Vec;
      E         : out Result)
   is
      Diag : constant Natural := Kl + Ku;
      W    : constant Natural := Diag + Kl + 1;
      function Col (J : Natural) return Integer
      is (Ab'First + J * W);
      S    : Real;
      X    : Real;
   begin
      E := Band_Shape (Ab, N, Kl, Ku);
      if E.Success then
         E := Band_Pivots (P, N, Kl);
      end if;
      if E.Success then
         E := Length_Check ("b", B'Length, N);
      end if;
      if not E.Success then
         return;
      end if;
      for J in 0 .. N - 1 loop
         if Ab (Col (J) + Diag) = 0.0 then
            E := (False, (Singular_Matrix, J));
            return;
         end if;
      end loop;
      for J in 0 .. N - 1 loop
         Swap (B, B'First + J, B'First + P (P'First + J));
         X := B (B'First + J);
         for R in 1 .. Natural'Min (Kl, N - 1 - J) loop
            B (B'First + J + R) :=
              B (B'First + J + R) - Ab (Col (J) + Diag + R) * X;
         end loop;
      end loop;
      for I in reverse 0 .. N - 1 loop
         S := B (B'First + I);
         for K in 1 .. Natural'Min (Diag, N - 1 - I) loop
            S := S - Ab (Col (I + K) + Diag - K) * B (B'First + I + K);
         end loop;
         B (B'First + I) := S / Ab (Col (I) + Diag);
      end loop;
   end Band_Lu_Solve;
   function Band_Lu_Det
     (Ab : Vec; N, Kl, Ku : Natural; P : Pivots) return Result
   is
      Diag : constant Natural := Kl + Natural'Min (Ku, Natural'Last - Kl);
      W    : constant Natural :=
        Diag
        + Natural'Min
            (Natural'Min (Kl, Natural'Last - 1) + 1, Natural'Last - Diag);
      E    : Result := Band_Shape (Ab, N, Kl, Ku);
      D    : Real := 1.0;
   begin
      if E.Success then
         E := Band_Pivots (P, N, Kl);
      end if;
      if not E.Success then
         return E;
      end if;
      for J in 0 .. N - 1 loop
         D := D * Ab (Ab'First + J * W + Diag);
         if P (P'First + J) /= J then
            D := -D;
         end if;
      end loop;
      return (True, D);
   end Band_Lu_Det;
end Ricemath_Ode.Linalg;
