package body Ricemath_Ode.Fixed
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   use type Interfaces.Unsigned_32;
   function Invalid (Name, Reason : String) return Solvers.Result
   renames Solvers.Invalid;
   procedure Solve_Fixed
     (Tab    : Steps.Tableau;
      F      :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1 : Real;
      Count  : Interfaces.Unsigned_32;
      Y, W   : in out Vector;
      R      : out Solvers.Result)
   is
      N : constant Natural := Y'Length;
      K : constant Integer := W'First;
      Z : constant Integer := K + Tab.Count * N;
      E : constant Integer := Z + N;
      H : Real;
      B : Steps.Result;
   begin
      R := Solvers.Inputs (T0, T1, Y, Count);
      if not R.Success then
         return;
      elsif W'Length < Solvers.Work_Len (Tab.Count, N) then
         R :=
           Invalid
             ("work", "is shorter than the length that the function needs");
         return;
      end if;
      H := (T1 - T0) / Real (Long_Float (Count));
      for I in Interfaces.Unsigned_32 range 0 .. Count - 1 loop
         declare
            T : constant Real := T0 + Real (Long_Float (I)) * H;
         begin
            F (T, Y, W (K .. K + N - 1));
            Steps.Step
              (Tab,
               F,
               T,
               H,
               Y,
               W (K .. Z - 1),
               W (Z .. E - 1),
               W (E .. E + N - 1),
               B);
            if not B.Success then
               R := (False, B.Fault);
               return;
            end if;
            Y := W (Z .. E - 1);
         end;
      end loop;
      R :=
        (True,
         (Steps       => Natural (Count),
          Accepted    => Natural (Count),
          Evaluations => Natural (Count) * Tab.Count,
          others      => 0));
   end Solve_Fixed;
   function Richardson_Work_Len (Stages, N : Natural) return Natural is
      Base : constant Natural := Solvers.Work_Len (Stages, N);
   begin
      return
        (if N > (Natural'Last - Base) / 2 then Natural'Last else Base + 2 * N);
   end Richardson_Work_Len;
   procedure Solve_Fixed_Richardson
     (Tab       : Steps.Tableau;
      F         :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1    : Real;
      Count     : Interfaces.Unsigned_32;
      Y, Err, W : in out Vector;
      R         : out Solvers.Result)
   is
      N     : constant Natural := Y'Length;
      A     : constant Integer := W'First;
      B     : constant Integer := A + N;
      C     : constant Integer := B + N;
      D     : Real := 1.0;
      First : Solvers.Result;
   begin
      R := Solvers.Inputs (T0, T1, Y, Count);
      if not R.Success then
         return;
      elsif Count > Interfaces.Unsigned_32'Last / 2 then
         R := Invalid ("steps", "twice the steps does not fit u32");
      elsif Tab.Order = 0 then
         R := Invalid ("tableau", "needs an order of at least one");
      elsif Err'Length < N then
         R :=
           Invalid
             ("err", "is shorter than the length that the function needs");
      elsif W'Length < Richardson_Work_Len (Tab.Count, N) then
         R :=
           Invalid
             ("work", "is shorter than the length that the function needs");
      end if;
      if not R.Success then
         return;
      end if;
      W (A .. B - 1) := Y;
      Solve_Fixed (Tab, F, T0, T1, Count, Y, W (C .. W'Last), First);
      if not First.Success then
         R := First;
         return;
      end if;
      W (B .. C - 1) := Y;
      Y := W (A .. B - 1);
      Solve_Fixed (Tab, F, T0, T1, 2 * Count, Y, W (C .. W'Last), R);
      if not R.Success then
         return;
      end if;
      for I in 1 .. Tab.Order loop
         D := D + D;
      end loop;
      D := D - 1.0;
      for I in 0 .. N - 1 loop
         Err (Err'First + I) := (Y (Y'First + I) - W (B + I)) / D;
         Y (Y'First + I) := Y (Y'First + I) + Err (Err'First + I);
      end loop;
      R.Value.Steps := R.Value.Steps + First.Value.Steps;
      R.Value.Accepted := R.Value.Accepted + First.Value.Accepted;
      R.Value.Evaluations := R.Value.Evaluations + First.Value.Evaluations;
   end Solve_Fixed_Richardson;
end Ricemath_Ode.Fixed;
