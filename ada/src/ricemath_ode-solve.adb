with Ada.Strings.Unbounded;
with Interfaces;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Ode.Solve
  with SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   use type Interfaces.Unsigned_32;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Work_Len (Stages, N : Natural) return Natural is
      S : constant Natural := Stages + Natural'Min (2, Natural'Last - Stages);
   begin
      return (if N > Natural'Last / S then Natural'Last else S * N);
   end Work_Len;
   function Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Invalid (Name, Reason : String) return Result is
      use Ada.Strings.Unbounded;
   begin
      return
        (False,
         (Invalid_Input,
          To_Unbounded_String (Name),
          To_Unbounded_String (Reason)));
   end Invalid;
   function Validate
     (Tab           : Steps.Tableau;
      T0, T1        : Real;
      Y             : Vector;
      O             : Types.Options;
      Work          : Vector;
      Fixed         : Boolean := False;
      Count         : Interfaces.Unsigned_32 := 1;
      Check_Tableau : Boolean := True) return Result
   is (if Check_Tableau and then Tab.Error_Order = 0
       then Invalid ("tableau", "has no error estimate")
       elsif not Finite (T0)
       then Invalid ("t0", "must be finite")
       elsif not Finite (T1)
       then Invalid ("t1", "must be finite")
       elsif Fixed and then Count = 0
       then Invalid ("steps", "must be at least one")
       elsif Y'Length = 0
       then Invalid ("y", "must hold at least one value")
       elsif (for some V of Y => not Finite (V))
       then Invalid ("y", "each value must be finite")
       elsif Fixed
       then (True, (others => 0))
       elsif not Finite (O.RTol) or else O.RTol < 0.0
       then Invalid ("rtol", "must be finite and at least 0")
       elsif not Finite (O.ATol) or else O.ATol < 0.0
       then Invalid ("atol", "must be finite and at least 0")
       elsif O.RTol + O.ATol <= 0.0
       then Invalid ("atol", "rtol + atol must be greater than 0")
       elsif not Finite (O.First_Step) or else O.First_Step < 0.0
       then Invalid ("first_step", "must be finite and at least 0")
       elsif not O.Unbounded_Max_Step
         and then (O.Max_Step /= O.Max_Step or else O.Max_Step <= 0.0)
       then Invalid ("max_step", "must be greater than 0")
       elsif O.Max_Steps = 0
       then Invalid ("max_steps", "must be at least 1")
       elsif Work'Length < Work_Len (Tab.Count, Y'Length)
       then
         Invalid ("work", "is shorter than the length that the function needs")
       else (True, (others => 0)));
   --  A zero norm gives an infinite shrink factor. Growth caps it at ten.
   function Factor (EN, Expo : Real) return Real
   is (if EN = 0.0
       then 1.0 / EN
       elsif not Finite (EN)
       then Real (Long_Float'(0.2))
       else
         Real'Max
           (Real (Long_Float'(0.2)),
            Real (Long_Float'(0.9)) * Math."**" (EN, Expo)));
   procedure Solve
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y       : in out Vector;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Result)
   is
      function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean;
      function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean
      is (False);
   begin
      Solve_With (Tab, F, T0, T1, Y, Options, Work, Observe'Access, Output);
   end Solve;
   procedure Advance
     (Tab          : Steps.Tableau;
      F            :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      Observe      :
        not null access function
          (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean;
      T0, T1, Expo : Real;
      T, H         : in out Real;
      S            : in out Stats;
      Rejected     : in out Boolean;
      Y, K, Z, E   : in out Vector;
      Options      : Types.Options;
      Output       : out Result);
   procedure Advance
     (Tab          : Steps.Tableau;
      F            :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      Observe      :
        not null access function
          (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean;
      T0, T1, Expo : Real;
      T, H         : in out Real;
      S            : in out Stats;
      Rejected     : in out Boolean;
      Y, K, Z, E   : in out Vector;
      Options      : Types.Options;
      Output       : out Result)
   is
      N       : constant Natural := Y'Length;
      K0      : Vector renames K (K'First .. K'First + N - 1);
      Last    : constant Boolean := H >= abs (T1 - T);
      TN      : constant Real :=
        (if Last then T1 elsif T1 > T0 then T + H else T - H);
      HS      : constant Real := TN - T;
      B       : Steps.Result;
      EN, Fac : Real;
      Stop    : Boolean;
   begin
      Steps.Step (Tab, F, T, HS, Y, K, Z, E, B);
      if not B.Success then
         Output := (False, B.Fault);
         return;
      end if;
      S.Evaluations :=
        S.Evaluations
        + Natural'Min (Tab.Count - 1, Natural'Last - S.Evaluations);
      S.Steps := S.Steps + 1;
      EN := Control.Error_Norm (E, Y, Z, Options.ATol, Options.RTol);
      Output := (True, (others => 0));
      if EN <= 1.0 and then (for all V of Z => Finite (V)) then
         S.Accepted := S.Accepted + 1;
         if Tab.FSAL then
            E := K (K'Last - N + 1 .. K'Last);
         else
            F (TN, Z, E);
            S.Evaluations :=
              S.Evaluations + Natural'Min (1, Natural'Last - S.Evaluations);
         end if;
         Stop := Observe (T, TN, Y, Z, K0, E);
         Y := Z;
         K0 := E;
         T := TN;
         if Stop or Last then
            Output := (True, S);
            return;
         end if;
         Fac := Real'Min (10.0, Factor (EN, Expo));
         if Rejected then
            Fac := Real'Min (Fac, 1.0);
         end if;
         H := abs HS * Fac;
         if not Options.Unbounded_Max_Step then
            H := Real'Min (H, Options.Max_Step);
         end if;
         Rejected := False;
      else
         S.Rejected := S.Rejected + 1;
         H := abs HS * Factor (EN, Expo);
         Rejected := True;
      end if;
   end Advance;
   function Start_Step
     (F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y       : Vector;
      K0      : in out Vector;
      Q       : Natural;
      Options : Types.Options;
      Tail    : in out Vector) return Control.Result;
   function Start_Step
     (F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y       : Vector;
      K0      : in out Vector;
      Q       : Natural;
      Options : Types.Options;
      Tail    : in out Vector) return Control.Result
   is
      Output : Control.Result;
   begin
      F (T0, Y, K0);
      if (for some V of K0 => not Finite (V)) then
         return (False, (Non_Finite_Value, T0));
      end if;
      if Options.First_Step > 0.0 then
         return (True, Options.First_Step);
      end if;
      Control.Initial_Step
        (F, T0, T1, Y, K0, Interfaces.Unsigned_32 (Q), Options, Tail, Output);
      return Output;
   end Start_Step;
   procedure Solve_With
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Y       : in out Vector;
      Options : Types.Options;
      Work    : in out Vector;
      Observe :
        not null access function
          (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean;
      Output  : out Result)
   is
      N        : constant Natural := Y'Length;
      Q        : constant Natural := Natural'Min (Tab.Order, Tab.Error_Order);
      Expo     : constant Real :=
        -(1.0 / Real (Q + Natural'Min (1, Natural'Last - Q)));
      T        : Real := T0;
      H        : Real := Options.First_Step;
      S        : Stats;
      Rejected : Boolean := False;
      Start    : Control.Result;
   begin
      Output := Validate (Tab, T0, T1, Y, Options, Work);
      if not Output.Success or else T0 = T1 then
         return;
      end if;
      declare
         K  : Vector renames
           Work (Work'First .. Work'First + Tab.Count * N - 1);
         Z  : Vector renames Work (K'Last + 1 .. K'Last + N);
         E  : Vector renames Work (Z'Last + 1 .. Z'Last + N);
         K0 : Vector renames K (K'First .. K'First + N - 1);
      begin
         Start :=
           Start_Step (F, T0, T1, Y, K0, Q, Options, Work (Z'First .. E'Last));
         if not Start.Success then
            Output := (False, Start.Fault);
            return;
         end if;
         H := Start.Value;
         S.Evaluations := (if Options.First_Step > 0.0 then 1 else 2);
         if not Options.Unbounded_Max_Step then
            H := Real'Min (H, Options.Max_Step);
         end if;
         loop
            if S.Steps >= Options.Max_Steps then
               Output := (False, (Too_Many_Steps, T));
               return;
            end if;
            if H <= 16.0 * Real'Model_Epsilon * abs T then
               Output := (False, (Step_Size_Too_Small, T, H));
               return;
            end if;
            Advance
              (Tab,
               F,
               Observe,
               T0,
               T1,
               Expo,
               T,
               H,
               S,
               Rejected,
               Y,
               K,
               Z,
               E,
               Options,
               Output);
            if not Output.Success or else Output.Value.Steps > 0 then
               return;
            end if;
         end loop;
      end;
   end Solve_With;
end Ricemath_Ode.Solve;
