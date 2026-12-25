with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader;        use Fixture_Reader;
with Ricemath_Ode.Dop853;

package body Dop853_Checks is
   package Types is new Ricemath_Ode.Generic_Types (Long_Float);
   type Vec is array (Integer range <>) of Long_Float;
   package D is new Ricemath_Ode.Dop853 (Long_Float, Types, Vec);
   use D;
   use type Ricemath_Ode.Error_Kind;

   procedure Decay (T : Long_Float; Y : Vec; Dy : out Vec);
   procedure Decay (T : Long_Float; Y : Vec; Dy : out Vec) is
   begin
      Dy := [others => 0.0];
      Dy (Dy'First) := -Y (Y'First);
      Assert (T = T, "time is a number");
   end Decay;

   procedure Oscillator (T : Long_Float; Y : Vec; Dy : out Vec);
   procedure Oscillator (T : Long_Float; Y : Vec; Dy : out Vec) is
   begin
      Dy := [others => 0.0];
      Dy (Dy'First) := Y (Y'First + 1);
      Dy (Dy'First + 1) := -Y (Y'First);
      Assert (T = T, "time is a number");
   end Oscillator;

   function Input_Name (E : Result) return String
   is (if not E.Success and then E.Fault.Kind = Ricemath_Ode.Invalid_Input
       then To_String (E.Fault.Name)
       else "");

   --  Given the mpmath rows of tests/data/dop853.tsv, when fixed steps run
   --  with Dop853_Step, then the value is within 1.0e-10 of the row, and the
   --  dense value at the middle of the last step is within 1.0e-9.
   procedure Replay;
   procedure Replay is
      Tab   : constant Table := Read ("tests/data/dop853.tsv");
      Count : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            Prob                : constant String :=
              Row.Element (Column (Tab, "problem"));
            Tend                : constant Long_Float :=
              Number (Row.Element (Column (Tab, "t")));
            Index               : constant Natural :=
              Natural'Value (Row.Element (Column (Tab, "index")));
            Want                : constant Long_Float :=
              Number (Row.Element (Column (Tab, "value")));
            N                   : constant Natural :=
              (if Prob = "decay" then 1 else 2);
            Steps               : constant Positive :=
              Positive (Tend * 40.0 + 1.0);
            H                   : constant Long_Float :=
              Tend / Long_Float (Steps);
            Y                   : Vec (0 .. N - 1) := [others => 0.0];
            K                   : Vec (0 .. 16 * N - 1) := [others => 0.0];
            Rc                  : Vec (0 .. 7 * N - 1) := [others => 0.0];
            Yn, E5, E3, Y0, Mid : Vec (0 .. N - 1) := [others => 0.0];
            E                   : Result;
            Tt                  : Long_Float := 0.0;
         begin
            Y (0) := 1.0;
            for I in 1 .. Steps loop
               Y0 := Y;
               if Prob = "decay" then
                  Decay (Tt, Y, K (0 .. N - 1));
                  Dop853_Step (Decay'Access, Tt, H, Y, K, Yn, E5, E3, E);
               else
                  Oscillator (Tt, Y, K (0 .. N - 1));
                  Dop853_Step (Oscillator'Access, Tt, H, Y, K, Yn, E5, E3, E);
               end if;
               Assert (E.Success, "dop853 step status");
               if I = Steps then
                  if Prob = "decay" then
                     Dop853_Dense_Prepare
                       (Decay'Access, Tt, H, Y, Yn, K, Rc, E);
                  else
                     Dop853_Dense_Prepare
                       (Oscillator'Access, Tt, H, Y, Yn, K, Rc, E);
                  end if;
                  Assert (E.Success, "dop853 dense status");
                  Dop853_Dense_Eval (Tt, H, Y0, Rc, Tt + H, Mid);
                  Assert
                    (abs (Mid (Index) - Yn (Index)) < 1.0e-13,
                     "dense end equals the step");
                  Dop853_Dense_Eval (Tt, H, Y0, Rc, Tt, Mid);
                  Assert (Mid (Index) = Y0 (Index), "dense start");
               end if;
               Y := Yn;
               Tt := Tt + H;
            end loop;
            if Index < N then
               Assert (abs (Y (Index) - Want) < 1.0e-10, "dop853 reference");
            end if;
            Count := Count + 1;
         end;
      end loop;
      Assert (Count = Natural (Tab.Rows.Length), "dop853 row count");
   end Replay;

   --  Given a dense step of exp(-t), when evaluated inside the step, then
   --  the value is within 1.0e-9 of the exact one.
   procedure Dense_Inside;
   procedure Dense_Inside is
      Y, Yn, E5, E3, Out_Y : Vec (0 .. 0) := [others => 0.0];
      K                    : Vec (0 .. 15) := [others => 0.0];
      Rc                   : Vec (0 .. 6) := [others => 0.0];
      E                    : Result;
   begin
      Y (0) := 1.0;
      K (0) := -1.0;
      Dop853_Step (Decay'Access, 0.0, 0.2, Y, K, Yn, E5, E3, E);
      Dop853_Dense_Prepare (Decay'Access, 0.0, 0.2, Y, Yn, K, Rc, E);
      Dop853_Dense_Eval (0.0, 0.2, Y, Rc, 0.1, Out_Y);
      Assert (abs (Out_Y (0) - 0.904_837_418_035_959_6) < 1.0e-9, "dense mid");
   end Dense_Inside;

   --  Given invalid input, when a function runs, then the error names the
   --  first bad argument, in the order of the arguments.
   procedure Edges;
   procedure Edges is
      Y          : constant Vec := [1.0];
      K          : Vec (0 .. 15) := [others => 0.0];
      Short_K    : Vec (0 .. 3) := [others => 0.0];
      Yn, E5, E3 : Vec (0 .. 0) := [others => 0.0];
      Rc         : Vec (0 .. 6) := [others => 0.0];
      Short_Rc   : Vec (0 .. 2) := [others => 0.0];
      E          : Result;
      Empty      : constant Vec (1 .. 0) := [others => 0.0];
   begin
      Dop853_Step (Decay'Access, Number ("nan"), 0.1, Y, K, Yn, E5, E3, E);
      Assert (Input_Name (E) = "t", "step t");
      Dop853_Step (Decay'Access, 0.0, Number ("nan"), Y, K, Yn, E5, E3, E);
      Assert (Input_Name (E) = "h", "step h");
      Dop853_Step (Decay'Access, 0.0, 0.1, Empty, K, Yn, E5, E3, E);
      Assert (Input_Name (E) = "y", "step y");
      Dop853_Step (Decay'Access, 0.0, 0.1, Y, Short_K, Yn, E5, E3, E);
      Assert (Input_Name (E) = "k", "step k");
      declare
         Short_Y : Vec (1 .. 0) := [others => 0.0];
      begin
         Dop853_Step (Decay'Access, 0.0, 0.1, Y, K, Short_Y, E5, E3, E);
         Assert (Input_Name (E) = "y_new", "step y_new");
         Dop853_Step (Decay'Access, 0.0, 0.1, Y, K, Yn, Short_Y, E3, E);
         Assert (Input_Name (E) = "err5", "step err5");
         Dop853_Step (Decay'Access, 0.0, 0.1, Y, K, Yn, E5, Short_Y, E);
         Assert (Input_Name (E) = "err3", "step err3");
      end;
      Dop853_Dense_Prepare
        (Decay'Access, Number ("nan"), 0.1, Y, Yn, K, Rc, E);
      Assert (Input_Name (E) = "t", "prepare t");
      Dop853_Dense_Prepare (Decay'Access, 0.0, 0.1, Y, Yn, Short_K, Rc, E);
      Assert (Input_Name (E) = "k", "prepare k");
      Dop853_Dense_Prepare (Decay'Access, 0.0, 0.1, Y, Yn, K, Short_Rc, E);
      Assert (Input_Name (E) = "rc", "prepare rc");
   end Edges;

   procedure Run is
   begin
      Replay;
      Dense_Inside;
      Edges;
   end Run;
end Dop853_Checks;
