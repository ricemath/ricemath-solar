with Interfaces;
with Ada.Unchecked_Conversion;

package body Ricemath_Solar.Libm
  with SPARK_Mode => Off  --  The ports use float arithmetic and bit casts.
is
   use Interfaces;

   pragma Suppress (Validity_Check);
   --  Infinity and NaN results come from bits; -gnatVF would reject them.

   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function To_Real is new Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   Ln2_Hi : constant Long_Float := 6.93147180369123816490e-01;
   Ln2_Lo : constant Long_Float := 1.90821492927058770002e-10;
   Inv_Ln2 : constant Long_Float := 1.44269504088896338700e+00;
   P1 : constant Long_Float := 1.66666666666666019037e-01;
   P2 : constant Long_Float := -2.77777777770155933842e-03;
   P3 : constant Long_Float := 6.61375632143793436117e-05;
   P4 : constant Long_Float := -1.65339022054652515390e-06;
   P5 : constant Long_Float := 4.13813679705723846039e-08;

   function Exp (X : Long_Float) return Long_Float is
      Plus_Infinity : constant Long_Float := To_Real (16#7FF0_0000_0000_0000#);
      Bits   : constant Unsigned_64 := To_Bits (X);
      Sign   : constant Natural := Natural (Shift_Right (Bits, 63));
      HX     : constant Unsigned_32 :=
        Unsigned_32 (Shift_Right (Bits, 32)) and 16#7FFF_FFFF#;
      Arg    : Long_Float := X;
      K      : Integer := 0;
      Hi     : Long_Float;
      Lo     : Long_Float;
      C      : Long_Float;
      XX     : Long_Float;
      Y      : Long_Float;
   begin
      if HX >= 16#4086_232B# then
         if X /= X then
            return X;
         elsif X > 709.782712893383973096 then
            return Plus_Infinity;
         elsif X < -745.13321910194110842 then
            return 0.0;
         end if;
      end if;

      if HX > 16#3FD6_2E42# then
         if HX >= 16#3FF0_A2B2# then
            K := Integer (Long_Float'Truncation
                   (Inv_Ln2 * X + (if Sign = 0 then 0.5 else -0.5)));
         else
            K := 1 - Sign - Sign;
         end if;
         Hi := X - Long_Float (K) * Ln2_Hi;
         Lo := Long_Float (K) * Ln2_Lo;
         Arg := Hi - Lo;
      elsif HX > 16#3E30_0000# then
         Hi := X;
         Lo := 0.0;
      else
         return 1.0 + X;
      end if;

      XX := Arg * Arg;
      C := Arg - XX * (P1 + XX * (P2 + XX * (P3 + XX * (P4 + XX * P5))));
      Y := 1.0 + (Arg * C / (2.0 - C) - Lo + Hi);
      if K = 0 then
         return Y;
      end if;
      return Long_Float'Scaling (Y, K);
   end Exp;

end Ricemath_Solar.Libm;
