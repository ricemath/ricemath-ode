with Ada.Strings.Unbounded;
with Ricemath_Ode.Hermite;

package body Ricemath_Ode.Event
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
   function Validate
     (Tab    : Steps.Tableau;
      Stages : Positive;
      T0, T1 : Real;
      Y      : Vector;
      O      : Types.Options;
      Work   : Vector) return Solvers.Result
   is (if not Finite (T0)
       then Invalid ("t0", "must be finite")
       elsif not Finite (T1)
       then Invalid ("t1", "must be finite")
       elsif Y'Length = 0
       then Invalid ("y", "must hold at least one value")
       elsif (for some V of Y => not Finite (V))
       then Invalid ("y", "each value must be finite")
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
       elsif Work'Length < Y'Length
         or else Work'Length - Y'Length < Solvers.Work_Len (Stages, Y'Length)
       then
         Invalid ("work", "is shorter than the length that the function needs")
       else (True, (others => 0)));
   procedure Solve_Event
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      G       : not null access function (T : Real; Y : Vector) return Real;
      T0, T1  : Real;
      Y       : in out Vector;
      Options : Types.Options;
      Work    : in out Vector;
      Output  : out Result) is
   begin
      Solve_Event_Dir
        (Tab, F, G, T0, T1, Y, New_Event_Options (Options), Work, Output);
   end Solve_Event;
   procedure Solve_Event_Dir
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      G       : not null access function (T : Real; Y : Vector) return Real;
      T0, T1  : Real;
      Y       : in out Vector;
      Options : Event_Options;
      Work    : in out Vector;
      Output  : out Result)
   is
      N         : constant Natural := Y'Length;
      At_Buffer : constant Integer := Work'Last - N + 1;
      Previous  : Real;
      Found     : Boolean := False;
      Hit       : Real := T1;
      B         : Solvers.Result;
      function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean;
      function Observe (T0, T1 : Real; Y0, Y1, F0, F1 : Vector) return Boolean
      is
         Start  : constant Real := Previous;
         Finish : constant Real := G (T1, Y1);
         Left   : Real := T0;
         Right  : Real := T1;
         Value  : Real := Start;
      begin
         Previous := Finish;
         if (Options.Direction = 1
             and then not (Start < 0.0 and Finish >= 0.0))
           or else (Options.Direction = -1
                    and then not (Start > 0.0 and Finish <= 0.0))
           or else Start * Finish > 0.0
           or else Start = 0.0
         then
            return False;
         end if;
         Found := True;
         if Finish = 0.0 then
            Hit := T1;
            Work (At_Buffer .. Work'Last) := Y1;
            return True;
         end if;
         for I in 1 .. 200 loop
            declare
               Mid : constant Real := Left + (Right - Left) / 2.0;
               GM  : Real;
            begin
               exit when Mid = Left or else Mid = Right;
               H.Evaluate
                 (T0, T1, Y0, Y1, F0, F1, Mid, Work (At_Buffer .. Work'Last));
               GM := G (Mid, Work (At_Buffer .. Work'Last));
               if (GM < 0.0) = (Value < 0.0) then
                  Left := Mid;
                  Value := GM;
               else
                  Right := Mid;
               end if;
            end;
         end loop;
         H.Evaluate
           (T0, T1, Y0, Y1, F0, F1, Left, Work (At_Buffer .. Work'Last));
         Hit := Left;
         return True;
      end Observe;
   begin
      B :=
        (if Options.Direction not in -1 .. 1
         then Invalid ("direction", "must be -1, 0 or 1")
         else Validate (Tab.Count, T0, T1, Y, Options.Solve, Work));
      if not B.Success then
         Output := (False, B.Fault);
         return;
      end if;
      Previous := G (T0, Y);
      Solvers.Solve_With
        (Tab,
         F,
         T0,
         T1,
         Y,
         Options.Solve,
         Work (Work'First .. At_Buffer - 1),
         Observe'Access,
         B);
      if not B.Success then
         Output := (False, B.Fault);
         return;
      end if;
      if Found then
         Y := Work (At_Buffer .. Work'Last);
      end if;
      Output := (True, (Found, Hit, B.Value));
   end Solve_Event_Dir;
end Ricemath_Ode.Event;
