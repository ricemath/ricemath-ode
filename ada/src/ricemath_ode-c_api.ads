--  Optional double-precision C ABI. Link with ricemath_ode_capi.
--  Buffers and callback contexts belong to the caller; no state is stored.
with Interfaces.C;
with Interfaces;
with System;

package Ricemath_Ode.C_Api
  with SPARK_Mode => Off  --  Foreign calls and caller-owned C buffers.
is
   subtype Scalar is Interfaces.C.double;
   subtype Count is Interfaces.C.size_t;
   subtype Status is Interfaces.C.int;
   Ok : constant Status := 0;
   type Vector is array (Natural range <>) of aliased Scalar
   with Convention => C;
   type Pivots is array (Natural range <>) of aliased Count
   with Convention => C;
   type Mask is array (Natural range <>) of aliased Interfaces.Unsigned_8
   with Convention => C;
   type Options is record
      RTol       : Scalar := 1.0e-3;
      ATol       : Scalar := 1.0e-6;
      First_Step : Scalar := 0.0;
      Max_Step   : Scalar := Scalar'Last;
      Max_Steps  : Interfaces.Unsigned_32 := 100_000;
   end record
   with Convention => C;
   type Counters is record
      Steps, Accepted, Rejected, Evaluations, Jacobians :
        Interfaces.Unsigned_32 := 0;
   end record
   with Convention => C;
   type Event is record
      T     : Scalar := 0.0;
      Found : Interfaces.C.int := 0;
      Stats : Counters;
   end record
   with Convention => C;
   type Detail is record
      Code                        : Interfaces.C.int := 0;
      Bits                        : Interfaces.Unsigned_32 := 0;
      Expected, Found, Index      : Interfaces.Unsigned_64 := 0;
      Expected_Value, Found_Value : Scalar := 0.0;
      Field                       : Interfaces.C.char_array (0 .. 31) :=
        [others => Interfaces.C.nul];
      Reason                      : Interfaces.C.char_array (0 .. 127) :=
        [others => Interfaces.C.nul];
   end record
   with Convention => C;
   type Rhs is
     access procedure
       (T : Scalar; Y, Dy : System.Address; N : Count; Ctx : System.Address)
   with Convention => C;
   type Jacobian is
     access procedure
       (T : Scalar; Y, J : System.Address; N : Count; Ctx : System.Address)
   with Convention => C;
   type Residual is
     access procedure
       (T             : Scalar;
        Y, Yp, Output : System.Address;
        N             : Count;
        Ctx           : System.Address)
   with Convention => C;
   type Dae_Jacobian is
     access procedure
       (T      : Scalar;
        Y, Yp  : System.Address;
        C      : Scalar;
        Output : System.Address;
        N      : Count;
        Ctx    : System.Address)
   with Convention => C;
   type Bdf_Observer is
     access procedure
       (T0, T1 : Scalar;
        Order  : Count;
        D      : System.Address;
        N      : Count;
        Ctx    : System.Address)
   with Convention => C;
   type Radau_Observer is
     access procedure
       (T0, T1 : Scalar;
        Y0, Z  : System.Address;
        N      : Count;
        Ctx    : System.Address)
   with Convention => C;
   type Event_Fn is
     access function
       (T : Scalar; Y : System.Address; N : Count; Ctx : System.Address)
        return Scalar
   with Convention => C;

   --  Every function returns a status value. Zero means success.
   --  Detail may be System.Null_Address; all other buffers must be nonnull.
   --  Lengths count elements, not bytes. Native C layouts are required.
   function Bdf_Band
     (F            : Rhs;
      Jac          : Jacobian;
      Ctx          : System.Address;
      Kl           : Count;
      Ku           : Count;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_bdf_band";

   function Bdf_Fd
     (F            : Rhs;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_bdf_fd";

   function Bdf_Observe
     (F            : Rhs;
      Jac          : Jacobian;
      Observe      : Bdf_Observer;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_bdf_observe";

   function Dae_Band
     (F            : Residual;
      Jac          : Dae_Jacobian;
      Ctx          : System.Address;
      Kl           : Count;
      Ku           : Count;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      Yp           : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_dae_band";

   function Dae_Consistent_Start
     (F                : Residual;
      Jac              : Dae_Jacobian;
      Ctx              : System.Address;
      T0               : Scalar;
      Y                : System.Address;
      Yp               : System.Address;
      N                : Count;
      Differential     : System.Address;
      Differential_Len : Count;
      Settings         : System.Address;
      Work             : System.Address;
      Work_Len         : Count;
      Pivots           : System.Address;
      Pivots_Len       : Count;
      Output           : System.Address;
      Error_Detail     : System.Address) return Status
   with
     Import,
     Convention    => C,
     External_Name => "rm_ode_dae_consistent_start";

   function Dae_Consistent_Start_Fd
     (F                : Residual;
      Ctx              : System.Address;
      T0               : Scalar;
      Y                : System.Address;
      Yp               : System.Address;
      N                : Count;
      Differential     : System.Address;
      Differential_Len : Count;
      Settings         : System.Address;
      Work             : System.Address;
      Work_Len         : Count;
      Pivots           : System.Address;
      Pivots_Len       : Count;
      Output           : System.Address;
      Error_Detail     : System.Address) return Status
   with
     Import,
     Convention    => C,
     External_Name => "rm_ode_dae_consistent_start_fd";

   function Dae_Differential
     (F                : Residual;
      Jac              : Dae_Jacobian;
      Ctx              : System.Address;
      Differential     : System.Address;
      Differential_Len : Count;
      T0               : Scalar;
      T1               : Scalar;
      Y                : System.Address;
      Yp               : System.Address;
      N                : Count;
      Settings         : System.Address;
      Work             : System.Address;
      Work_Len         : Count;
      Pivots           : System.Address;
      Pivots_Len       : Count;
      Output           : System.Address;
      Error_Detail     : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_dae_differential";

   function Dae_Fd
     (F            : Residual;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      Yp           : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_dae_fd";

   function Dae_Observe
     (F            : Residual;
      Jac          : Dae_Jacobian;
      Observe      : Bdf_Observer;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      Yp           : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_dae_observe";

   function Dop853_Error_Norm
     (Err5         : System.Address;
      Err3         : System.Address;
      Y0           : System.Address;
      Y1           : System.Address;
      N            : Count;
      Atol         : Scalar;
      Rtol         : Scalar;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_dop853_error_norm";

   function Dop853_Solve
     (F            : Rhs;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_dop853_solve";

   function Dop853_Solve_Dense
     (F            : Rhs;
      Ctx          : System.Address;
      T0           : Scalar;
      Y            : System.Address;
      N            : Count;
      T_Out        : System.Address;
      T_Out_Len    : Count;
      Y_Out        : System.Address;
      Y_Out_Len    : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_dop853_solve_dense";

   function Dop853_Solve_Event
     (F            : Rhs;
      G            : Event_Fn;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_dop853_solve_event";

   function Dop853_Work_Len
     (N : Count; Output : System.Address; Error_Detail : System.Address)
      return Status
   with Import, Convention => C, External_Name => "rm_ode_dop853_work_len";

   function Method_Stages
     (Method : Status; Output : System.Address; Error_Detail : System.Address)
      return Status
   with Import, Convention => C, External_Name => "rm_ode_method_stages";

   function Radau5_Fd
     (F            : Rhs;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_radau5_fd";

   function Radau5_Mass
     (F            : Rhs;
      Jac          : Jacobian;
      Mass         : System.Address;
      Mass_Len     : Count;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_radau5_mass";

   function Radau5_Mass_Fd
     (F            : Rhs;
      Mass         : System.Address;
      Mass_Len     : Count;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_radau5_mass_fd";

   function Radau5_Observe
     (F            : Rhs;
      Jac          : Jacobian;
      Observe      : Radau_Observer;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_radau5_observe";

   function Radau5_Tableau
     (C : System.Address; A : System.Address; Error_Detail : System.Address)
      return Status
   with Import, Convention => C, External_Name => "rm_ode_radau5_tableau";

   function Rosenbrock23_Fd
     (F            : Rhs;
      Ctx          : System.Address;
      T0           : Scalar;
      T1           : Scalar;
      Y            : System.Address;
      N            : Count;
      Settings     : System.Address;
      Work         : System.Address;
      Work_Len     : Count;
      Pivots       : System.Address;
      Pivots_Len   : Count;
      Output       : System.Address;
      Error_Detail : System.Address) return Status
   with Import, Convention => C, External_Name => "rm_ode_rosenbrock23_fd";

end Ricemath_Ode.C_Api;
