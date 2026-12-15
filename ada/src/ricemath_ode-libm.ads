--  Ports of exp and scalbn from the libm crate 0.2.16 (Rust), for both float
--  types. The routines come from FreeBSD msun (e_exp.c, s_scalbn.c).
--  Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
--  Permission to use, copy, modify, and distribute this software is freely
--  granted, provided that this notice is preserved.

package Ricemath_Ode.Libm
  with SPARK_Mode => Off  --  Bit casts and float arithmetic.
is
   function Scalbn (X : Long_Float; N : Integer) return Long_Float;
   function Scalbn (X : Float; N : Integer) return Float;
   function Exp (X : Long_Float) return Long_Float;
   function Exp (X : Float) return Float;
end Ricemath_Ode.Libm;
