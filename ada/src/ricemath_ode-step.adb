with Ada.Strings.Unbounded;

package body Ricemath_Ode.Step
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   function Invalid (Name, Reason : String) return Result;
   function Invalid (Name, Reason : String) return Result is
      use Ada.Strings.Unbounded;
   begin
      return
        (False,
         (Invalid_Input,
          To_Unbounded_String (Name),
          To_Unbounded_String (Reason)));
   end Invalid;
   procedure Step
     (Tab           : Tableau;
      F             :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T, H          : Real;
      Y             : Vector;
      K, Y_New, Err : in out Vector;
      Output        : out Result)
   is
      N     : constant Natural := Y'Length;
      function Finite (X : Real) return Boolean
      is (X >= -Real'Last and then X <= Real'Last);
      procedure Combine
        (Weights : Coefficients; Count : Natural; Dest : in out Vector);
      procedure Combine
        (Weights : Coefficients; Count : Natural; Dest : in out Vector) is
      begin
         Dest := [others => 0.0];
         for J in 0 .. Count - 1 loop
            for M in 0 .. N - 1 loop
               Dest (Dest'First + M) :=
                 Dest (Dest'First + M)
                 + Real (Weights (J + 1)) * K (K'First + J * N + M);
            end loop;
         end loop;
      end Combine;
      Short : constant String :=
        "is shorter than the length that the function needs";
   begin
      Output := (Success => True);
      if not Finite (T) then
         Output := Invalid ("t", "must be finite");
      elsif not Finite (H) then
         Output := Invalid ("h", "must be finite");
      elsif N = 0 then
         Output := Invalid ("y", "must hold at least one value");
      elsif K'Length / Tab.Count < N then
         Output := Invalid ("k", Short);
      elsif Y_New'Length < N then
         Output := Invalid ("y_new", Short);
      elsif Err'Length < N then
         Output := Invalid ("err", Short);
      else
         declare
            Z   : Vector renames Y_New (Y_New'First .. Y_New'First + N - 1);
            E   : Vector renames Err (Err'First .. Err'First + N - 1);
            Row : Coefficients (1 .. Tab.Count);
         begin
            for I in 1 .. Tab.Count - 1 loop
               for J in Row'Range loop
                  Row (J) := Tab.A (I + 1, J);
               end loop;
               Combine (Row, I, Z);
               for M in 0 .. N - 1 loop
                  Z (Z'First + M) := Y (Y'First + M) + H * Z (Z'First + M);
               end loop;
               F
                 (T + Real (Tab.C (I + 1)) * H,
                  Z,
                  K (K'First + I * N .. K'First + (I + 1) * N - 1));
            end loop;
            Combine (Tab.B, Tab.Count, Z);
            for M in 0 .. N - 1 loop
               Z (Z'First + M) := Y (Y'First + M) + H * Z (Z'First + M);
            end loop;
            Combine (Tab.E, Tab.Count, E);
            for V of E loop
               V := H * V;
            end loop;
         end;
      end if;
   end Step;
end Ricemath_Ode.Step;
