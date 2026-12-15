with Ada.Strings.Unbounded;

package body Ricemath_Ode.Fixed
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   use type Interfaces.Unsigned_32;
   function Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Invalid (Name, Reason : String) return Solvers.Result;
   function Invalid (Name, Reason : String) return Solvers.Result is
      use Ada.Strings.Unbounded;
   begin
      return
        (False,
         (Invalid_Input,
          To_Unbounded_String (Name),
          To_Unbounded_String (Reason)));
   end Invalid;
   function Inputs
     (T0, T1 : Real; Count : Interfaces.Unsigned_32; Y : Vector)
      return Solvers.Result
   is (if not Finite (T0)
       then Invalid ("t0", "must be finite")
       elsif not Finite (T1)
       then Invalid ("t1", "must be finite")
       elsif Count = 0
       then Invalid ("steps", "must be at least one")
       elsif Y'Length = 0
       then Invalid ("y", "must hold at least one value")
       elsif (for some V of Y => not Finite (V))
       then Invalid ("y", "each value must be finite")
       else (True, (others => 0)));
   procedure Solve_Fixed
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Count   : Interfaces.Unsigned_32;
      Y, Work : in out Vector;
      Output  : out Solvers.Result)
   is
      N : constant Natural := Y'Length;
      K : constant Integer := Work'First;
      Z : constant Integer := K + Tab.Count * N;
      E : constant Integer := Z + N;
      H : Real;
      B : Steps.Result;
   begin
      Output := Inputs (T0, T1, Count, Y);
      if not Output.Success then
         return;
      elsif Work'Length < Solvers.Work_Len (Tab.Count, N) then
         Output :=
           Invalid
             ("work", "is shorter than the length that the function needs");
         return;
      end if;
      H := (T1 - T0) / Real (Long_Float (Count));
      for I in Interfaces.Unsigned_32 range 0 .. Count - 1 loop
         declare
            T : constant Real := T0 + Real (Long_Float (I)) * H;
         begin
            F (T, Y, Work (K .. K + N - 1));
            Steps.Step
              (Tab,
               F,
               T,
               H,
               Y,
               Work (K .. Z - 1),
               Work (Z .. E - 1),
               Work (E .. E + N - 1),
               B);
            if not B.Success then
               Output := (False, B.Fault);
               return;
            end if;
            Y := Work (Z .. E - 1);
         end;
      end loop;
      Output :=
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
     (Tab          : Steps.Tableau;
      F            :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1       : Real;
      Count        : Interfaces.Unsigned_32;
      Y, Err, Work : in out Vector;
      Output       : out Solvers.Result)
   is
      N     : constant Natural := Y'Length;
      A     : constant Integer := Work'First;
      B     : constant Integer := A + N;
      C     : constant Integer := B + N;
      D     : Real := 1.0;
      First : Solvers.Result;
   begin
      Output := Inputs (T0, T1, Count, Y);
      if not Output.Success then
         return;
      elsif Count > Interfaces.Unsigned_32'Last / 2 then
         Output := Invalid ("steps", "twice the steps does not fit u32");
      elsif Tab.Order = 0 then
         Output := Invalid ("tableau", "needs an order of at least one");
      elsif Err'Length < N then
         Output :=
           Invalid
             ("err", "is shorter than the length that the function needs");
      elsif Work'Length < Richardson_Work_Len (Tab.Count, N) then
         Output :=
           Invalid
             ("work", "is shorter than the length that the function needs");
      end if;
      if not Output.Success then
         return;
      end if;
      Work (A .. B - 1) := Y;
      Solve_Fixed (Tab, F, T0, T1, Count, Y, Work (C .. Work'Last), First);
      if not First.Success then
         Output := First;
         return;
      end if;
      Work (B .. C - 1) := Y;
      Y := Work (A .. B - 1);
      Solve_Fixed
        (Tab, F, T0, T1, 2 * Count, Y, Work (C .. Work'Last), Output);
      if not Output.Success then
         return;
      end if;
      for I in 1 .. Tab.Order loop
         D := D + D;
      end loop;
      D := D - 1.0;
      for I in 0 .. N - 1 loop
         Err (Err'First + I) := (Y (Y'First + I) - Work (B + I)) / D;
         Y (Y'First + I) := Y (Y'First + I) + Err (Err'First + I);
      end loop;
      Output.Value.Steps := Output.Value.Steps + First.Value.Steps;
      Output.Value.Accepted := Output.Value.Accepted + First.Value.Accepted;
      Output.Value.Evaluations :=
        Output.Value.Evaluations + First.Value.Evaluations;
   end Solve_Fixed_Richardson;
end Ricemath_Ode.Fixed;
