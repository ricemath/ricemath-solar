--  Ports of functions of the Rust libm crate 0.2.16 (the Float trait of
--  src/float.rs calls them). The Ada library gives other bits, so each
--  function follows the algorithm of the crate.
--
--  Licence of the origin (FreeBSD msun, as copied in the crate):
--  Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
--  Permission to use, copy, modify, and distribute this software is freely
--  granted, provided that this notice is preserved.

package Ricemath_Solar.Libm
  with SPARK_Mode => Off  --  The ports use float arithmetic and bit casts.
is

   function Exp (X : Long_Float) return Long_Float;
   --  e to the power X (libm exp). Also the base of the Float instance:
   --  the Float variant of Rust uses expf, which is not yet ported.

   function Log (X : Long_Float) return Long_Float;
   --  Natural logarithm (libm log).

end Ricemath_Solar.Libm;
