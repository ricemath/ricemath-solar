--  Ports of functions of the libm crate 0.2.16 (Rust), for Long_Float. Same
--  bits as the Rust function. Origin of the algorithms: FreeBSD msun, see the
--  notice in each body.
package Ricemath_Solar.Libm
  with SPARK_Mode => Off  --  Float arithmetic and bit conversion.
is

   function Scalbn (X : Long_Float; N : Integer) return Long_Float;
   --  libm scalbn: X times 2 to the power N.

   function Exp (X : Long_Float) return Long_Float;
   --  libm exp (f64).

   function Floor (X : Long_Float) return Long_Float;
   --  libm floor (f64): exact for every finite value.

end Ricemath_Solar.Libm;
