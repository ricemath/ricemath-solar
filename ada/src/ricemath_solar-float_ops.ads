--  The helpers of the Rust Float trait (src/float.rs) that need no libm.
generic
   type Real is digits <>;
package Ricemath_Solar.Float_Ops
  with SPARK_Mode => Off  --  Float arithmetic.
is

   function From_F64 (V : Long_Float) return Real;
   --  Round to nearest, ties to even (the Rust narrow function).

   function To_F64 (V : Real) return Long_Float;

   function Min (X, Y : Real) return Real;
   --  Rust text: if X < Y then X else Y.

   function Max (X, Y : Real) return Real;
   --  Rust text: if X > Y then X else Y.

   function Is_NaN (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;

   function Pi return Real;
   function Radians (X : Real) return Real;
   function Degrees (X : Real) return Real;
   --  X times (Pi / 180), and X times (180 / Pi), in the type Real.

end Ricemath_Solar.Float_Ops;
