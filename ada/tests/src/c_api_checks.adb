with AUnit.Assertions;   use AUnit.Assertions;
with Interfaces;
with Interfaces.C;
with System;
with Fixture_Reader;     use Fixture_Reader;
with Ricemath_Ode.C_Api; use Ricemath_Ode.C_Api;
with Ricemath_Ode.Libm;

package body C_Api_Checks is
   use type Interfaces.C.double;
   use type Interfaces.C.int;
   use type Interfaces.C.size_t;
   use type Interfaces.Unsigned_32;

   procedure Decay
     (Unused_T   : Scalar;
      Y, Dy      : System.Address;
      N          : Count;
      Unused_Ctx : System.Address)
   with Convention => C;
   procedure Decay
     (Unused_T   : Scalar;
      Y, Dy      : System.Address;
      N          : Count;
      Unused_Ctx : System.Address)
   is
      State : Vector (0 .. Natural (N) - 1)
      with Import, Address => Y;
      Rate  : Vector (0 .. Natural (N) - 1)
      with Import, Address => Dy;
   begin
      for I in State'Range loop
         Rate (I) := -State (I);
      end loop;
   end Decay;

   procedure Robertson
     (Unused_T   : Scalar;
      Y, Dy      : System.Address;
      N          : Count;
      Unused_Ctx : System.Address)
   with Convention => C;
   procedure Robertson
     (Unused_T   : Scalar;
      Y, Dy      : System.Address;
      N          : Count;
      Unused_Ctx : System.Address)
   is
      V : Vector (0 .. Natural (N) - 1)
      with Import, Address => Y;
      D : Vector (0 .. Natural (N) - 1)
      with Import, Address => Dy;
   begin
      D (0) := -0.04 * V (0) + 1.0e4 * V (1) * V (2);
      D (2) := 3.0e7 * V (1) * V (1);
      D (1) := -D (0) - D (2);
   end Robertson;

   procedure Jac
     (Unused_T   : Scalar;
      Y, J       : System.Address;
      N          : Count;
      Unused_Ctx : System.Address)
   with Convention => C;
   procedure Jac
     (Unused_T   : Scalar;
      Y, J       : System.Address;
      N          : Count;
      Unused_Ctx : System.Address)
   is
      V : Vector (0 .. Natural (N) - 1)
      with Import, Address => Y;
      A : Vector (0 .. Natural (N * N) - 1)
      with Import, Address => J;
   begin
      A :=
        [-0.04,
         1.0e4 * V (2),
         1.0e4 * V (1),
         0.04,
         -1.0e4 * V (2) - 6.0e7 * V (1),
         -1.0e4 * V (1),
         0.0,
         6.0e7 * V (1),
         0.0];
   end Jac;

   procedure Band_Jac
     (T : Scalar; Y, J : System.Address; N : Count; Ctx : System.Address)
   with Convention => C;
   procedure Band_Jac
     (T : Scalar; Y, J : System.Address; N : Count; Ctx : System.Address)
   is
      A : Vector (0 .. Natural (N * N) - 1) := [others => 0.0];
      B : Vector (0 .. 7 * Natural (N) - 1)
      with Import, Address => J;
   begin
      Jac (T, Y, A'Address, N, Ctx);
      B := [others => 0.0];
      for I in 0 .. 2 loop
         for K in 0 .. 2 loop
            B (4 + I - K + 7 * K) := A (3 * I + K);
         end loop;
      end loop;
   end Band_Jac;

   procedure Res
     (T             : Scalar;
      Y, Yp, Output : System.Address;
      N             : Count;
      Unused_Ctx    : System.Address)
   with Convention => C;
   procedure Res
     (T             : Scalar;
      Y, Yp, Output : System.Address;
      N             : Count;
      Unused_Ctx    : System.Address)
   is
      V : Vector (0 .. Natural (N) - 1)
      with Import, Address => Y;
      P : Vector (0 .. Natural (N) - 1)
      with Import, Address => Yp;
      R : Vector (0 .. Natural (N) - 1)
      with Import, Address => Output;
   begin
      R (0) := P (0) + V (0);
      R (1) := V (1) - Scalar (Ricemath_Ode.Libm.Exp (0.0 * Long_Float (T)));
   --  Use the known DAE y1=sin(t), with a native C math call below.
   end Res;

   function Sin (X : Scalar) return Scalar
   with Import, Convention => C, External_Name => "sin";

   procedure Known_Res
     (T             : Scalar;
      Y, Yp, Output : System.Address;
      N             : Count;
      Ctx           : System.Address)
   with Convention => C;
   procedure Known_Res
     (T             : Scalar;
      Y, Yp, Output : System.Address;
      N             : Count;
      Ctx           : System.Address)
   is
      R : Vector (0 .. Natural (N) - 1)
      with Import, Address => Output;
   begin
      Res (T, Y, Yp, Output, N, Ctx);
      R (1) := R (1) + 1.0 - Sin (T);
   end Known_Res;

   procedure Dae_Jac
     (Unused_T            : Scalar;
      Unused_Y, Unused_Yp : System.Address;
      C                   : Scalar;
      Output              : System.Address;
      N                   : Count;
      Unused_Ctx          : System.Address)
   with Convention => C;
   procedure Dae_Jac
     (Unused_T            : Scalar;
      Unused_Y, Unused_Yp : System.Address;
      C                   : Scalar;
      Output              : System.Address;
      N                   : Count;
      Unused_Ctx          : System.Address)
   is
      A : Vector (0 .. Natural (N * N) - 1)
      with Import, Address => Output;
   begin
      A := [1.0 + C, 0.0, 0.0, 1.0];
   end Dae_Jac;

   procedure Dae_Band_Jac
     (Unused_T            : Scalar;
      Unused_Y, Unused_Yp : System.Address;
      C                   : Scalar;
      Output              : System.Address;
      N                   : Count;
      Unused_Ctx          : System.Address)
   with Convention => C;
   procedure Dae_Band_Jac
     (Unused_T            : Scalar;
      Unused_Y, Unused_Yp : System.Address;
      C                   : Scalar;
      Output              : System.Address;
      N                   : Count;
      Unused_Ctx          : System.Address)
   is
      A : Vector (0 .. Natural (N) - 1)
      with Import, Address => Output;
   begin
      A := [1.0 + C, 1.0];
   end Dae_Band_Jac;

   procedure Observe_Bdf
     (T0, T1 : Scalar;
      Order  : Count;
      D      : System.Address;
      N      : Count;
      Ctx    : System.Address)
   with Convention => C;
   procedure Observe_Bdf
     (T0, T1 : Scalar;
      Order  : Count;
      D      : System.Address;
      N      : Count;
      Ctx    : System.Address)
   is
      Calls : Interfaces.Unsigned_32
      with Import, Address => Ctx;
      V     : Vector (0 .. Natural ((Order + 1) * N) - 1)
      with Import, Address => D;
   begin
      if T1 > T0 and then Order in 1 .. 5 and then V (0) = V (0) then
         Calls := Calls + 1;
      end if;
   end Observe_Bdf;

   procedure Observe_Radau
     (T0, T1 : Scalar; Y0, Z : System.Address; N : Count; Ctx : System.Address)
   with Convention => C;
   procedure Observe_Radau
     (T0, T1 : Scalar; Y0, Z : System.Address; N : Count; Ctx : System.Address)
   is
      Calls      : Interfaces.Unsigned_32
      with Import, Address => Ctx;
      V          : Vector (0 .. Natural (N) - 1)
      with Import, Address => Y0;
      Increments : Vector (0 .. Natural (3 * N) - 1)
      with Import, Address => Z;
   begin
      if T1 > T0 and then V (0) + Increments (0) = V (0) + Increments (0) then
         Calls := Calls + 1;
      end if;
   end Observe_Radau;

   function Crossing
     (Unused_T : Scalar; Y : System.Address; N : Count; Ctx : System.Address)
      return Scalar
   with Convention => C;
   function Crossing
     (Unused_T : Scalar; Y : System.Address; N : Count; Ctx : System.Address)
      return Scalar
   is
      V      : Vector (0 .. Natural (N) - 1)
      with Import, Address => Y;
      Target : Scalar
      with Import, Address => Ctx;
   begin
      return V (0) - Target;
   end Crossing;

   --  Given generated DOP853 rows, when each adaptive driver runs, then
   --  its final, dense or event state agrees with the independent reference.
   procedure Replay_Dop853;
   procedure Replay_Dop853 is
      Tab    : constant Table := Read ("tests/data/dop853.tsv");
      Rows   : Natural := 0;
      O      : Options := (RTol => 1.0e-9, ATol => 1.0e-12, others => <>);
      Y      : Vector (0 .. 0) := [1.0];
      Work   : Vector (0 .. 99) := [others => 0.0];
      Times  : Vector (0 .. 2) := [others => 0.0];
      Values : Vector (0 .. 2) := [others => 0.0];
      S      : Counters;
      E      : Event;
      D      : Detail;
      C      : Status;
      Length : Count := 0;
   begin
      C := Dop853_Work_Len (1, Length'Address, D'Address);
      Assert (C = Ok and then Length <= Work'Length, "DOP853 work size");
      for Row of Tab.Rows loop
         if Row.Element (Column (Tab, "problem")) = "decay" then
            declare
               T    : constant Scalar :=
                 Scalar (Number (Row.Element (Column (Tab, "t"))));
               Want : Scalar :=
                 Scalar (Number (Row.Element (Column (Tab, "value"))));
            begin
               Y := [1.0];
               C :=
                 Dop853_Solve
                   (Decay'Access,
                    System.Null_Address,
                    0.0,
                    T,
                    Y'Address,
                    1,
                    O'Address,
                    Work'Address,
                    Work'Length,
                    S'Address,
                    D'Address);
               Assert (C = Ok, "DOP853 solve status");
               Assert (abs (Y (0) - Want) < 1.0e-8, "DOP853 solve replay");
               Times := [0.0, T, T];
               Y := [1.0];
               C :=
                 Dop853_Solve_Dense
                   (Decay'Access,
                    System.Null_Address,
                    0.0,
                    Y'Address,
                    1,
                    Times'Address,
                    Times'Length,
                    Values'Address,
                    Values'Length,
                    O'Address,
                    Work'Address,
                    Work'Length,
                    S'Address,
                    D'Address);
               Assert (C = Ok and then Values (0) = 1.0, "dense initial");
               Assert
                 (abs (Values (1) - Want) < 1.0e-8
                  and then Values (1) = Values (2),
                  "DOP853 dense replay and repeat");
               Y := [1.0];
               C :=
                 Dop853_Solve_Event
                   (Decay'Access,
                    Crossing'Access,
                    Want'Address,
                    0.0,
                    2.0 * T,
                    Y'Address,
                    1,
                    O'Address,
                    Work'Address,
                    Work'Length,
                    E'Address,
                    D'Address);
               Assert (C = Ok and then E.Found = 1, "DOP853 event found");
               Assert
                 (abs (E.T - T) < 1.0e-6 and then abs (Y (0) - Want) < 1.0e-8,
                  "DOP853 event replay");
               Rows := Rows + 1;
            end;
         end if;
      end loop;
      Assert (Rows > 0, "DOP853 replay rows");
      declare
         Err5 : Vector (0 .. 0) := [2.0];
         Err3 : Vector (0 .. 0) := [0.0];
         Zero : Vector (0 .. 0) := [0.0];
         Norm : Scalar := 0.0;
      begin
         C :=
           Dop853_Error_Norm
             (Err5'Address,
              Err3'Address,
              Zero'Address,
              Zero'Address,
              1,
              1.0,
              0.0,
              Norm'Address,
              D'Address);
         Assert (C = Ok and then Norm = 2.0, "DOP853 one component norm");
         C :=
           Dop853_Error_Norm
             (Err3'Address,
              Err3'Address,
              Zero'Address,
              Zero'Address,
              1,
              1.0,
              0.0,
              Norm'Address,
              D'Address);
         Assert (C = Ok and then Norm = 0.0, "DOP853 zero error");
      end;
   end Replay_Dop853;

   --  Given Robertson oracle rows, when BDF and Radau variants run,
   --  then each result meets the reference and observers count all steps.
   procedure Replay_Stiff;
   procedure Replay_Stiff is
      O     : Options := (RTol => 1.0e-7, ATol => 1.0e-10, others => <>);
      Y     : Vector (0 .. 2) := [1.0, 0.0, 0.0];
      Work  : Vector (0 .. 999) := [others => 0.0];
      P     : Pivots (0 .. 2) := [others => 0];
      Mass  : Vector (0 .. 8) := [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
      S     : Counters;
      D     : Detail;
      C     : Status;
      Calls : Interfaces.Unsigned_32 := 0;
      Rows  : Natural := 0;
   begin
      for Method in 1 .. 7 loop
         declare
            Tab : constant Table :=
              Read
                ((if Method <= 3
                  then "tests/data/bdf_reference.tab"
                  else "tests/data/radau5.tsv"));
         begin
            for Row of Tab.Rows loop
               if Row.Element (Column (Tab, "problem")) = "robertson" then
                  declare
                     T    : constant Scalar :=
                       Scalar (Number (Row.Element (Column (Tab, "t"))));
                     Want : constant Scalar :=
                       Scalar (Number (Row.Element (Column (Tab, "value"))));
                     I    : constant Natural :=
                       Natural'Value (Row.Element (Column (Tab, "index")));
                  begin
                     Y := [1.0, 0.0, 0.0];
                     Calls := 0;
                     case Method is
                        when 1 =>
                           C :=
                             Bdf_Fd
                               (Robertson'Access,
                                System.Null_Address,
                                0.0,
                                T,
                                Y'Address,
                                3,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);

                        when 2 =>
                           C :=
                             Bdf_Band
                               (Robertson'Access,
                                Band_Jac'Access,
                                System.Null_Address,
                                2,
                                2,
                                0.0,
                                T,
                                Y'Address,
                                3,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);

                        when 3 =>
                           C :=
                             Bdf_Observe
                               (Robertson'Access,
                                Jac'Access,
                                Observe_Bdf'Access,
                                Calls'Address,
                                0.0,
                                T,
                                Y'Address,
                                3,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);

                        when 4 =>
                           C :=
                             Radau5_Fd
                               (Robertson'Access,
                                System.Null_Address,
                                0.0,
                                T,
                                Y'Address,
                                3,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);

                        when 5 =>
                           C :=
                             Radau5_Mass
                               (Robertson'Access,
                                Jac'Access,
                                Mass'Address,
                                Mass'Length,
                                System.Null_Address,
                                0.0,
                                T,
                                Y'Address,
                                3,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);

                        when 6 =>
                           C :=
                             Radau5_Mass_Fd
                               (Robertson'Access,
                                Mass'Address,
                                Mass'Length,
                                System.Null_Address,
                                0.0,
                                T,
                                Y'Address,
                                3,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);

                        when 7 =>
                           C :=
                             Radau5_Observe
                               (Robertson'Access,
                                Jac'Access,
                                Observe_Radau'Access,
                                Calls'Address,
                                0.0,
                                T,
                                Y'Address,
                                3,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);
                     end case;
                     Assert (C = Ok, "stiff status" & Method'Image);
                     Assert
                       (abs (Y (I) - Want) < 2.0e-5,
                        "stiff oracle" & Method'Image);
                     Assert
                       (S.Steps = S.Accepted + S.Rejected, "stiff counts");
                     if Method = 3 or else Method = 7 then
                        Assert
                          (Calls = S.Accepted and then Calls > 0,
                           "observer and accepted counts");
                     end if;
                     Rows := Rows + 1;
                  end;
               end if;
            end loop;
         end;
      end loop;
      Assert (Rows = 21, "all stiff variants replayed");
   end Replay_Stiff;

   --  Given known index-one DAE rows, when all six DAE variants run,
   --  then states and repaired starts meet the independent row values.
   procedure Replay_Dae;
   procedure Replay_Dae is
      Tab          : constant Table := Read ("tests/data/dae_reference.tab");
      O            : Options := (RTol => 1.0e-6, ATol => 1.0e-9, others => <>);
      Y            : Vector (0 .. 1) := [1.0, 0.0];
      Yp           : Vector (0 .. 1) := [-1.0, 1.0];
      Work         : Vector (0 .. 199) := [others => 0.0];
      P            : Pivots (0 .. 1) := [others => 0];
      Differential : Mask := [1, 0];
      S            : Counters;
      D            : Detail;
      C            : Status;
      Calls        : Interfaces.Unsigned_32 := 0;
      Rows         : Natural := 0;
   begin
      for Row of Tab.Rows loop
         if Row.Element (Column (Tab, "problem")) = "known" then
            declare
               T    : constant Scalar :=
                 Scalar (Number (Row.Element (Column (Tab, "t"))));
               Want : constant Scalar :=
                 Scalar (Number (Row.Element (Column (Tab, "value"))));
               I    : constant Natural :=
                 Natural'Value (Row.Element (Column (Tab, "index")));
            begin
               for Method in 1 .. 6 loop
                  Y := [1.0, 0.0];
                  Yp := [-1.0, 1.0];
                  Calls := 0;
                  case Method is
                     when 1     =>
                        C :=
                          Dae_Fd
                            (Known_Res'Access,
                             System.Null_Address,
                             0.0,
                             T,
                             Y'Address,
                             Yp'Address,
                             2,
                             O'Address,
                             Work'Address,
                             Work'Length,
                             P'Address,
                             P'Length,
                             S'Address,
                             D'Address);

                     when 2     =>
                        C :=
                          Dae_Band
                            (Known_Res'Access,
                             Dae_Band_Jac'Access,
                             System.Null_Address,
                             0,
                             0,
                             0.0,
                             T,
                             Y'Address,
                             Yp'Address,
                             2,
                             O'Address,
                             Work'Address,
                             Work'Length,
                             P'Address,
                             P'Length,
                             S'Address,
                             D'Address);

                     when 3     =>
                        C :=
                          Dae_Differential
                            (Known_Res'Access,
                             Dae_Jac'Access,
                             System.Null_Address,
                             Differential'Address,
                             Differential'Length,
                             0.0,
                             T,
                             Y'Address,
                             Yp'Address,
                             2,
                             O'Address,
                             Work'Address,
                             Work'Length,
                             P'Address,
                             P'Length,
                             S'Address,
                             D'Address);

                     when 4     =>
                        C :=
                          Dae_Observe
                            (Known_Res'Access,
                             Dae_Jac'Access,
                             Observe_Bdf'Access,
                             Calls'Address,
                             0.0,
                             T,
                             Y'Address,
                             Yp'Address,
                             2,
                             O'Address,
                             Work'Address,
                             Work'Length,
                             P'Address,
                             P'Length,
                             S'Address,
                             D'Address);

                     when 5 | 6 =>
                        Y :=
                          [Scalar (Ricemath_Ode.Libm.Exp (-Long_Float (T))),
                           0.0];
                        Yp := [0.0, 0.0];
                        if Method = 5 then
                           C :=
                             Dae_Consistent_Start
                               (Known_Res'Access,
                                Dae_Jac'Access,
                                System.Null_Address,
                                T,
                                Y'Address,
                                Yp'Address,
                                2,
                                Differential'Address,
                                Differential'Length,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);
                        else
                           C :=
                             Dae_Consistent_Start_Fd
                               (Known_Res'Access,
                                System.Null_Address,
                                T,
                                Y'Address,
                                Yp'Address,
                                2,
                                Differential'Address,
                                Differential'Length,
                                O'Address,
                                Work'Address,
                                Work'Length,
                                P'Address,
                                P'Length,
                                S'Address,
                                D'Address);
                        end if;
                  end case;
                  Assert (C = Ok, "DAE status" & Method'Image);
                  Assert
                    (abs (Y (I) - Want) < 2.0e-4, "DAE oracle" & Method'Image);
                  if Method = 4 then
                     Assert
                       (Calls = S.Accepted and then Calls > 0,
                        "DAE observer counts");
                  elsif Method >= 5 then
                     Assert (abs (Yp (0) + Y (0)) < 1.0e-8, "repaired rate");
                  end if;
                  Rows := Rows + 1;
               end loop;
            end;
         end if;
      end loop;
      Assert (Rows = 36, "all DAE variants replayed");
   end Replay_Dae;

   --  Given generated tableau rows and method codes, when queried,
   --  then nodes, matrix entries and stage counts agree with their API.
   procedure Metadata;
   procedure Metadata is
      Tab      : constant Table := Read ("tests/data/radau5.tsv");
      Nodes    : Vector (0 .. 2) := [others => 0.0];
      A        : Vector (0 .. 8) := [others => 0.0];
      D        : Detail;
      C        : Status;
      Stages   : Count := 0;
      Expected : constant array (0 .. 10) of Count :=
        [4, 7, 6, 6, 4, 1, 2, 2, 2, 3, 4];
      Rows     : Natural := 0;
   begin
      C := Radau5_Tableau (Nodes'Address, A'Address, D'Address);
      Assert (C = Ok, "tableau status");
      for Row of Tab.Rows loop
         declare
            Prob : constant String := Row.Element (Column (Tab, "problem"));
         begin
            if Prob = "node" or else Prob = "matrix" then
               declare
                  I    : constant Natural :=
                    Natural'Value (Row.Element (Column (Tab, "t")));
                  J    : constant Natural :=
                    Natural'Value (Row.Element (Column (Tab, "index")));
                  Want : constant Scalar :=
                    Scalar (Number (Row.Element (Column (Tab, "value"))));
                  Got  : constant Scalar :=
                    (if Prob = "node" then Nodes (I) else A (3 * I + J));
               begin
                  Assert
                    (abs (Got - Want)
                     <= Scalar (8.0 * Long_Float'Model_Epsilon),
                     "tableau oracle");
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Rows = 12, "tableau rows");
      for I in Expected'Range loop
         C := Method_Stages (Status (I), Stages'Address, D'Address);
         Assert (C = Ok and then Stages = Expected (I), "method stages");
      end loop;
      Stages := 123;
      C := Method_Stages (99, Stages'Address, D'Address);
      Assert
        (C /= Ok and then Stages = 123 and then D.Code = C,
         "invalid method preserves output and writes detail");
      C := Radau5_Tableau (System.Null_Address, A'Address, D'Address);
      Assert (C /= Ok and then D.Code = C, "null nodes rejected");
      C := Dop853_Work_Len (1, Stages'Address, System.Null_Address);
      Assert (C = Ok, "null detail accepted");
   end Metadata;

   procedure Stiff_Linear
     (Unused_T   : Scalar;
      Y, Dy      : System.Address;
      N          : Count;
      Unused_Ctx : System.Address)
   with Convention => C;
   procedure Stiff_Linear
     (Unused_T   : Scalar;
      Y, Dy      : System.Address;
      N          : Count;
      Unused_Ctx : System.Address)
   is
      V : Vector (0 .. Natural (N) - 1)
      with Import, Address => Y;
      R : Vector (0 .. Natural (N) - 1)
      with Import, Address => Dy;
   begin
      R (0) := -501.0 * V (0) + 500.0 * V (1);
      R (1) := 500.0 * V (0) - 501.0 * V (1);
   end Stiff_Linear;

   --  Given FD Rosenbrock reference rows, when the binding runs,
   --  then both independent routes meet their recorded tolerance bounds.
   procedure Replay_Rosenbrock;
   procedure Replay_Rosenbrock is
      Tab  : constant Table := Read ("tests/data/rosenbrock23_fd.tsv");
      Y    : Vector (0 .. 1) := [2.0, 0.0];
      Work : Vector (0 .. 27) := [others => 0.0];
      P    : Pivots (0 .. 1) := [others => 0];
      O    : Options;
      S    : Counters;
      D    : Detail;
      C    : Status;
      Rows : Natural := 0;
   begin
      for Row of Tab.Rows loop
         if Row.Element (Column (Tab, "problem")) = "stiff_linear" then
            declare
               T     : constant Scalar :=
                 Scalar (Number (Row.Element (Column (Tab, "t1"))));
               I     : constant Natural :=
                 Natural'Value (Row.Element (Column (Tab, "i")));
               Want  : constant Scalar :=
                 Scalar (Number (Row.Element (Column (Tab, "o"))));
               K     : constant Scalar :=
                 Scalar (Number (Row.Element (Column (Tab, "k"))));
               Scale : constant Scalar :=
                 Scalar (Number (Row.Element (Column (Tab, "scale"))));
            begin
               O.RTol := Scalar (Number (Row.Element (Column (Tab, "rtol"))));
               O.ATol := Scalar (Number (Row.Element (Column (Tab, "atol"))));
               Y := [2.0, 0.0];
               C :=
                 Rosenbrock23_Fd
                   (Stiff_Linear'Access,
                    System.Null_Address,
                    0.0,
                    T,
                    Y'Address,
                    2,
                    O'Address,
                    Work'Address,
                    Work'Length,
                    P'Address,
                    P'Length,
                    S'Address,
                    D'Address);
               Assert (C = Ok, "Rosenbrock status");
               Assert
                 (abs (Y (I) - Want) <= K * (O.ATol + O.RTol * Scale),
                  "Rosenbrock reference bound");
               Rows := Rows + 1;
            end;
         end if;
      end loop;
      Assert (Rows > 0, "Rosenbrock replay rows");
   end Replay_Rosenbrock;

   procedure Run is
   begin
      Metadata;
      Replay_Dop853;
      Replay_Stiff;
      Replay_Dae;
      Replay_Rosenbrock;
   end Run;
end C_Api_Checks;
