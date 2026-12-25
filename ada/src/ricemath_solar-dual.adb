with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Solar.Dual
  with SPARK_Mode => Off --  Floating arithmetic in generic form.
is
   package body Generic_Dual is
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Deg_Rad : constant Real := Real (0.017_453_292_519_943_295);

      function Chain (A : Dual; F, D : Real) return Dual;
      function Chain (A : Dual; F, D : Real) return Dual is
         R : Dual;
      begin
         R.V := F;
         for I in Grad'Range loop
            R.G (I) := D * A.G (I);
         end loop;
         return R;
      end Chain;

      function Const (X : Real) return Dual
      is ((V => X, G => [others => 0.0]));

      function Var (X : Real; I : Positive) return Dual is
         R : Dual;
      begin
         R.V := X;
         R.G (I) := 1.0;
         return R;
      end Var;

      function "+" (A, B : Dual) return Dual is
         R : Dual;
      begin
         R.V := A.V + B.V;
         for I in Grad'Range loop
            R.G (I) := A.G (I) + B.G (I);
         end loop;
         return R;
      end "+";

      function "-" (A, B : Dual) return Dual is
         R : Dual;
      begin
         R.V := A.V - B.V;
         for I in Grad'Range loop
            R.G (I) := A.G (I) - B.G (I);
         end loop;
         return R;
      end "-";

      function "-" (A : Dual) return Dual
      is (Chain (A, -A.V, -1.0));

      function "*" (A, B : Dual) return Dual is
         R : Dual;
      begin
         R.V := A.V * B.V;
         for I in Grad'Range loop
            R.G (I) := A.G (I) * B.V + A.V * B.G (I);
         end loop;
         return R;
      end "*";

      function "/" (A, B : Dual) return Dual is
         R : Dual;
      begin
         R.V := A.V / B.V;
         for I in Grad'Range loop
            R.G (I) := (A.G (I) - R.V * B.G (I)) / B.V;
         end loop;
         return R;
      end "/";

      function Scale (A : Dual; K : Real) return Dual
      is (Chain (A, A.V * K, K));

      function Sin (A : Dual) return Dual
      is (Chain (A, Fn.Sin (A.V), Fn.Cos (A.V)));

      function Cos (A : Dual) return Dual
      is (Chain (A, Fn.Cos (A.V), -Fn.Sin (A.V)));

      function Tan (A : Dual) return Dual is
         T : constant Real := Fn.Tan (A.V);
      begin
         return Chain (A, T, 1.0 + T * T);
      end Tan;

      function Arcsin (A : Dual) return Dual
      is (Chain (A, Fn.Arcsin (A.V), 1.0 / Fn.Sqrt (1.0 - A.V * A.V)));

      function Arccos (A : Dual) return Dual
      is (Chain (A, Fn.Arccos (A.V), -1.0 / Fn.Sqrt (1.0 - A.V * A.V)));

      function Atan2 (Y, X : Dual) return Dual is
         R   : Dual;
         Den : constant Real := X.V * X.V + Y.V * Y.V;
      begin
         if Den = 0.0 then
            return Const (0.0);
         end if;
         R.V := Fn.Arctan (Y.V, X.V);
         for I in Grad'Range loop
            R.G (I) := (X.V * Y.G (I) - Y.V * X.G (I)) / Den;
         end loop;
         return R;
      end Atan2;

      function Sqrt (A : Dual) return Dual is
      begin
         if A.V <= 0.0 then
            return Const (0.0);
         end if;
         return Chain (A, Fn.Sqrt (A.V), 0.5 / Fn.Sqrt (A.V));
      end Sqrt;

      function Deg (A : Dual) return Dual
      is (Scale (A, 1.0 / Deg_Rad));

      function Exp (A : Dual) return Dual is
         E : constant Real := Fn.Exp (A.V);
      begin
         return Chain (A, E, E);
      end Exp;

      function Pow_C (A : Dual; E : Real) return Dual is
      begin
         return Chain (A, Fn."**" (A.V, E), E * Fn."**" (A.V, E - 1.0));
      end Pow_C;

      function Rad (A : Dual) return Dual
      is (Scale (A, Deg_Rad));

      function Half_Sin_Sq (T : Dual) return Dual is
         S : constant Dual := Sin (Scale (T, 0.5));
      begin
         return Scale (S * S, 2.0);
      end Half_Sin_Sq;

      function Gradient (A : Dual; N : Positive) return Grad is
         R : Grad := [others => 0.0];
      begin
         for I in 1 .. Integer'Min (N, 10) loop
            R (I) := A.G (I);
         end loop;
         return R;
      end Gradient;
   end Generic_Dual;
end Ricemath_Solar.Dual;
