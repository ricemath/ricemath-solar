package body Ricemath_Solar.Float_Ops
  with SPARK_Mode => Off  --  Float arithmetic.
is
   Pi_64 : constant Long_Float := 3.14159265358979323846264338327950288;

   function From_F64 (V : Long_Float) return Real is (Real (V));
   function To_F64 (V : Real) return Long_Float is (Long_Float (V));
   function Min (X, Y : Real) return Real is (if X < Y then X else Y);
   function Max (X, Y : Real) return Real is (if X > Y then X else Y);
   function Is_NaN (X : Real) return Boolean is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);
   function Pi return Real is (Real (Pi_64));
   function Radians (X : Real) return Real is (X * (Pi / 180.0));
   function Degrees (X : Real) return Real is (X * (180.0 / Pi));

end Ricemath_Solar.Float_Ops;
