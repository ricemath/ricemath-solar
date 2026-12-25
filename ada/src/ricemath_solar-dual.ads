--  Forward-mode derivatives for the Measured overloads. A Dual is a value
--  and its partial derivatives with respect to up to 10 inputs.

package Ricemath_Solar.Dual
  with SPARK_Mode => Off --  Floating arithmetic in generic form.
is
   generic
      type Real is digits <>;
   package Generic_Dual is
      type Grad is array (1 .. 10) of Real;
      type Dual is record
         V : Real := 0.0;
         G : Grad := [others => 0.0];
      end record;

      function Const (X : Real) return Dual;
      function Var (X : Real; I : Positive) return Dual;
      function "+" (A, B : Dual) return Dual;
      function "-" (A, B : Dual) return Dual;
      function "-" (A : Dual) return Dual;
      function "*" (A, B : Dual) return Dual;
      function "/" (A, B : Dual) return Dual;
      function Scale (A : Dual; K : Real) return Dual;
      function Sin (A : Dual) return Dual;
      function Cos (A : Dual) return Dual;
      function Tan (A : Dual) return Dual;
      function Arcsin (A : Dual) return Dual;
      function Arccos (A : Dual) return Dual;
      function Atan2 (Y, X : Dual) return Dual;
      --  Arctangent of Y/X in radians; (0, 0) gives 0 with no derivative.
      function Sqrt (A : Dual) return Dual;
      --  Square root; at 0 or below the value is 0 with no derivative.
      function Deg (A : Dual) return Dual;
      --  Radians to degrees.
      function Exp (A : Dual) return Dual;
      function Pow_C (A : Dual; E : Real) return Dual;
      --  A to the constant power E, for a positive A.
      function Rad (A : Dual) return Dual;
      --  Degrees to radians.
      function Half_Sin_Sq (T : Dual) return Dual;
      --  2 sin(t/2)^2.
      function Gradient (A : Dual; N : Positive) return Grad;
      --  The first N derivatives, the others 0.
   end Generic_Dual;
end Ricemath_Solar.Dual;
