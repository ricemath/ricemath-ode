with Interfaces;
with Ricemath_Ode.Solve;

generic
   type Real is digits <>;
   with package Solvers is new Ricemath_Ode.Solve (Real, others => <>);
package Ricemath_Ode.Fixed with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   package Types renames Solvers.Types;
   package Steps renames Solvers.Steps;
   subtype Vector is Solvers.Vector;
   --  Dimensionless explicit RK weights, zero error weights, no FSAL.
   --  Order is 1 (Euler), 2 (Midpoint, Heun, Ralston), 3 (SSPRK3),
   --  or 4 (RK4, RK38). No errors; adaptive solves reject these tableaux.
   --  h=(t1-t0)/count, t=t0+i*h, y_new=y+h*sum(b*k).
   --  Times have time units, Y state units. Equal times still run all steps.
   --  Invalid_Input checks t0,t1,count,y,work; Step errors propagate.
   procedure Solve_Fixed
     (Tab    : Steps.Tableau;
      F      :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1 : Real;
      Count  : Interfaces.Unsigned_32;
      Y, W   : in out Vector;
      R      : out Solvers.Result);
   --  Work_Len(stages,n)+2*n scalar entries, saturated. No errors.
   function Richardson_Work_Len (Stages, N : Natural) return Natural;
   --  err=(fine-coarse)/(2**order-1); y=fine+err, in state units.
   --  Runs count and 2*count steps. Counters sum both runs.
   --  Checks t0,t1,count,y,doubled count,order,err,work; solve errors follow.
   procedure Solve_Fixed_Richardson
     (Tab       : Steps.Tableau;
      F         :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1    : Real;
      Count     : Interfaces.Unsigned_32;
      Y, Err, W : in out Vector;
      R         : out Solvers.Result);
   Half     : constant Long_Float := 1.0 / 2.0;
   Quarter  : constant Long_Float := 1.0 / 4.0;
   Third    : constant Long_Float := 1.0 / 3.0;
   Sixth    : constant Long_Float := 1.0 / 6.0;
   Eighth   : constant Long_Float := 1.0 / 8.0;
   function Make
     (A : Steps.Matrix; B, C : Steps.Coefficients; Order : Natural)
      return Steps.Tableau
   is ((B'Length, A, B, [others => 0.0], C, Order, 0, False));
   RK4      : constant Steps.Tableau :=
     Make
       ([[0.0, 0.0, 0.0, 0.0],
         [Half, 0.0, 0.0, 0.0],
         [0.0, Half, 0.0, 0.0],
         [0.0, 0.0, 1.0, 0.0]],
        [Sixth, Third, Third, Sixth],
        [0.0, Half, Half, 1.0],
        4);
   Euler    : constant Steps.Tableau :=
     Make ([1 => [1 => 0.0]], [1 => 1.0], [1 => 0.0], 1);
   Midpoint : constant Steps.Tableau :=
     Make ([[0.0, 0.0], [Half, 0.0]], [0.0, 1.0], [0.0, Half], 2);
   Heun     : constant Steps.Tableau :=
     Make ([[0.0, 0.0], [1.0, 0.0]], [Half, Half], [0.0, 1.0], 2);
   Ralston  : constant Steps.Tableau :=
     Make
       ([[0.0, 0.0], [2.0 / 3.0, 0.0]],
        [Quarter, 3.0 / 4.0],
        [0.0, 2.0 / 3.0],
        2);
   SSPRK3   : constant Steps.Tableau :=
     Make
       ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [Quarter, Quarter, 0.0]],
        [Sixth, Sixth, 2.0 / 3.0],
        [0.0, 1.0, Half],
        3);
   RK38     : constant Steps.Tableau :=
     Make
       ([[0.0, 0.0, 0.0, 0.0],
         [Third, 0.0, 0.0, 0.0],
         [-Third, 1.0, 0.0, 0.0],
         [1.0, -1.0, 1.0, 0.0]],
        [Eighth, 3.0 / 8.0, 3.0 / 8.0, Eighth],
        [0.0, Third, 2.0 / 3.0, 1.0],
        4);
end Ricemath_Ode.Fixed;
