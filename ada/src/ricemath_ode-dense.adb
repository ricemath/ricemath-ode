with Ada.Strings.Unbounded;
with Ricemath_Ode.Hermite;

package body Ricemath_Ode.Dense
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package H is new Ricemath_Ode.Hermite (Real, Vector);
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
   function State (T0 : Real; Y : Vector) return Solvers.Result
   is (if not Finite (T0)
       then Invalid ("t0", "must be finite")
       elsif Y'Length = 0
       then Invalid ("y", "must hold at least one value")
       elsif (for some V of Y => not Finite (V))
       then Invalid ("y", "each value must be finite")
       else (True, (others => 0)));
   procedure Solve_Dense
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0      : Real;
      Y       : in out Vector;
      T_Out   : Vector;
      Y_Out   : in out Vector;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Solvers.Result)
   is
      N        : constant Natural := Y'Length;
      Pending  : Integer := T_Out'First;
      Previous : Real := T0;
      function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean;
      function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean
      is
         J : Integer;
      begin
         while Pending <= T_Out'Last
           and then (T_Out (Pending) - T1) * (T1 - T0) <= 0.0
         loop
            J := Y_Out'First + (Pending - T_Out'First) * N;
            H.Evaluate
              (T0,
               T1,
               Y0,
               Y1,
               F0,
               F1,
               T_Out (Pending),
               Y_Out (J .. J + N - 1));
            Pending := Pending + 1;
         end loop;
         return False;
      end Observe;
   begin
      Output := State (T0, Y);
      if not Output.Success then
         return;
      end if;
      if T_Out'Length = 0 then
         Output := Invalid ("t_out", "must not be empty");
         return;
      end if;
      for T of T_Out loop
         if not Finite (T)
           or else (T_Out (T_Out'Last) >= T0 and then T < Previous)
           or else (T_Out (T_Out'Last) <= T0 and then T > Previous)
         then
            Output := Invalid ("t_out", "must be finite and monotone from t0");
            return;
         end if;
         Previous := T;
      end loop;
      if Y_Out'Length / N < T_Out'Length then
         Output :=
           Invalid
             ("y_out", "is shorter than the length that the function needs");
         return;
      end if;
      while Pending <= T_Out'Last and then T_Out (Pending) = T0 loop
         Y_Out
           (Y_Out'First
            + (Pending - T_Out'First) * N
            .. Y_Out'First + (Pending - T_Out'First + 1) * N - 1) :=
           Y;
         Pending := Pending + 1;
      end loop;
      if T_Out (T_Out'Last) = T0 then
         return;
      end if;
      Solvers.Solve_With
        (Tab,
         F,
         T0,
         T_Out (T_Out'Last),
         Y,
         Options,
         Work,
         Observe'Access,
         Output);
   end Solve_Dense;
   procedure Solve_Integral
     (Tab         : Steps.Tableau;
      F           :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1      : Real;
      Y, Integral : in out Vector;
      Options     : Types.Options;
      Work        : in out Vector;
      Output      : out Solvers.Result)
   is
      function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean;
      function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean
      is
         H : constant Real := T1 - T0;
      begin
         for I in 0 .. Y'Length - 1 loop
            Integral (Integral'First + I) :=
              Integral (Integral'First + I)
              + (0.5
                 * H
                 * (Y0 (Y0'First + I) + Y1 (Y1'First + I))
                 + (H * H / 12.0) * (F0 (F0'First + I) - F1 (F1'First + I)));
         end loop;
         return False;
      end Observe;
   begin
      if not Finite (T0) then
         Output := Invalid ("t0", "must be finite");
         return;
      end if;
      if not Finite (T1) then
         Output := Invalid ("t1", "must be finite");
         return;
      end if;
      Output := State (T0, Y);
      if not Output.Success then
         return;
      end if;
      if Integral'Length < Y'Length then
         Output :=
           Invalid
             ("integral",
              "is shorter than the length that the function needs");
         return;
      end if;
      Integral (Integral'First .. Integral'First + Y'Length - 1) :=
        [others => 0.0];
      if T0 = T1 then
         return;
      end if;
      Solvers.Solve_With
        (Tab, F, T0, T1, Y, Options, Work, Observe'Access, Output);
   end Solve_Integral;
end Ricemath_Ode.Dense;
