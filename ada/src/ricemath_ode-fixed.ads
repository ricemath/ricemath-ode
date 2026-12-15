with Interfaces;
with Ricemath_Ode.Control;
with Ricemath_Ode.Step;
with Ricemath_Ode.Solve;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ode.Generic_Types (Real);
   with package Control is new
     Ricemath_Ode.Control
       (Real  => Real,
        Types => Types,
        Sqrt  => <>,
        Power => <>);
   with package Steps is new Ricemath_Ode.Step (Real, Types, Control.Vector);
   with package Solvers is new
     Ricemath_Ode.Solve (Real, Types, Control, Steps);
package Ricemath_Ode.Fixed with
    SPARK_Mode => Off  --  Float arithmetic follows the Rust operations.
is
   subtype Vector is Control.Vector;
   --  Dimensionless explicit RK weights, zero error weights, no FSAL.
   --  Order is 1 (Euler), 2 (Midpoint, Heun, Ralston), 3 (SSPRK3),
   --  or 4 (RK4, RK38). No errors; adaptive solves reject these tableaux.
   RK4      : constant Steps.Tableau (4) :=
     (Count       => 4,
      A           =>
        [[0.0, 0.0, 0.0, 0.0],
         [1.0 / 2.0, 0.0, 0.0, 0.0],
         [0.0, 1.0 / 2.0, 0.0, 0.0],
         [0.0, 0.0, 1.0, 0.0]],
      B           => [1.0 / 6.0, 1.0 / 3.0, 1.0 / 3.0, 1.0 / 6.0],
      E           => [others => 0.0],
      C           => [0.0, 1.0 / 2.0, 1.0 / 2.0, 1.0],
      Order       => 4,
      Error_Order => 0,
      FSAL        => False);
   Euler    : constant Steps.Tableau (1) :=
     (Count       => 1,
      A           => [1 => [1 => 0.0]],
      B           => [1 => 1.0],
      E           => [others => 0.0],
      C           => [1 => 0.0],
      Order       => 1,
      Error_Order => 0,
      FSAL        => False);
   Midpoint : constant Steps.Tableau (2) :=
     (Count       => 2,
      A           => [[0.0, 0.0], [1.0 / 2.0, 0.0]],
      B           => [0.0, 1.0],
      E           => [others => 0.0],
      C           => [0.0, 1.0 / 2.0],
      Order       => 2,
      Error_Order => 0,
      FSAL        => False);
   Heun     : constant Steps.Tableau (2) :=
     (Count       => 2,
      A           => [[0.0, 0.0], [1.0, 0.0]],
      B           => [1.0 / 2.0, 1.0 / 2.0],
      E           => [others => 0.0],
      C           => [0.0, 1.0],
      Order       => 2,
      Error_Order => 0,
      FSAL        => False);
   Ralston  : constant Steps.Tableau (2) :=
     (Count       => 2,
      A           => [[0.0, 0.0], [2.0 / 3.0, 0.0]],
      B           => [1.0 / 4.0, 3.0 / 4.0],
      E           => [others => 0.0],
      C           => [0.0, 2.0 / 3.0],
      Order       => 2,
      Error_Order => 0,
      FSAL        => False);
   SSPRK3   : constant Steps.Tableau (3) :=
     (Count       => 3,
      A           =>
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0 / 4.0, 1.0 / 4.0, 0.0]],
      B           => [1.0 / 6.0, 1.0 / 6.0, 2.0 / 3.0],
      E           => [others => 0.0],
      C           => [0.0, 1.0, 1.0 / 2.0],
      Order       => 3,
      Error_Order => 0,
      FSAL        => False);
   RK38     : constant Steps.Tableau (4) :=
     (Count       => 4,
      A           =>
        [[0.0, 0.0, 0.0, 0.0],
         [1.0 / 3.0, 0.0, 0.0, 0.0],
         [-1.0 / 3.0, 1.0, 0.0, 0.0],
         [1.0, -1.0, 1.0, 0.0]],
      B           => [1.0 / 8.0, 3.0 / 8.0, 3.0 / 8.0, 1.0 / 8.0],
      E           => [others => 0.0],
      C           => [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0],
      Order       => 4,
      Error_Order => 0,
      FSAL        => False);
   --  h=(t1-t0)/count, t=t0+i*h, y_new=y+h*sum(b*k).
   --  Times have time units, Y state units. Equal times still run all steps.
   --  Invalid_Input checks t0,t1,count,y,work; Step errors propagate.
   procedure Solve_Fixed
     (Tab     : Steps.Tableau;
      F       :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1  : Real;
      Count   : Interfaces.Unsigned_32;
      Y, Work : in out Vector;
      Output  : out Solvers.Result);
   --  Work_Len(stages,n)+2*n scalar entries, saturated. No errors.
   function Richardson_Work_Len (Stages, N : Natural) return Natural;
   --  err=(fine-coarse)/(2**order-1); y=fine+err, in state units.
   --  Runs count and 2*count steps. Counters sum both runs.
   --  Checks t0,t1,count,y,doubled count,order,err,work; solve errors follow.
   procedure Solve_Fixed_Richardson
     (Tab          : Steps.Tableau;
      F            :
        not null access procedure (T : Real; Y : Vector; DY : out Vector);
      T0, T1       : Real;
      Count        : Interfaces.Unsigned_32;
      Y, Err, Work : in out Vector;
      Output       : out Solvers.Result);
end Ricemath_Ode.Fixed;
