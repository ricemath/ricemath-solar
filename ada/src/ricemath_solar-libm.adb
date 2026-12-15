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

   Lg1 : constant Long_Float := 6.666666666666735130e-01;
   Lg2 : constant Long_Float := 3.999999999940941908e-01;
   Lg3 : constant Long_Float := 2.857142874366239149e-01;
   Lg4 : constant Long_Float := 2.222219843214978396e-01;
   Lg5 : constant Long_Float := 1.818357216161805012e-01;
   Lg6 : constant Long_Float := 1.531383769920937332e-01;
   Lg7 : constant Long_Float := 1.479819860511658591e-01;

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

   function Log (X : Long_Float) return Long_Float is
      X1p54 : constant Long_Float := To_Real (16#4350_0000_0000_0000#);
      Minus_Infinity : constant Long_Float :=
        To_Real (16#FFF0_0000_0000_0000#);
      Not_A_Number   : constant Long_Float :=
        To_Real (16#7FF8_0000_0000_0000#);
      Arg  : Long_Float := X;
      UI   : Unsigned_64 := To_Bits (X);
      HX   : Unsigned_32 := Unsigned_32 (Shift_Right (UI, 32));
      K    : Integer := 0;
   begin
      if HX < 16#0010_0000# or else Shift_Right (HX, 31) /= 0 then
         if Shift_Left (UI, 1) = 0 then
            return Minus_Infinity;  --  log (+-0)
         elsif Shift_Right (HX, 31) /= 0 then
            return Not_A_Number;  --  log (negative)
         end if;
         K := K - 54;
         Arg := Arg * X1p54;
         UI := To_Bits (Arg);
         HX := Unsigned_32 (Shift_Right (UI, 32));
      elsif HX >= 16#7FF0_0000# then
         return X;
      elsif HX = 16#3FF0_0000# and then Shift_Left (UI, 32) = 0 then
         return 0.0;
      end if;

      HX := HX + (16#3FF0_0000# - 16#3FE6_A09E#);
      K := K + Integer (Shift_Right (HX, 20)) - 16#3FF#;
      HX := (HX and 16#000F_FFFF#) + 16#3FE6_A09E#;
      UI := Shift_Left (Unsigned_64 (HX), 32) or (UI and 16#FFFF_FFFF#);
      Arg := To_Real (UI);

      declare
         F    : constant Long_Float := Arg - 1.0;
         Hfsq : constant Long_Float := 0.5 * F * F;
         S    : constant Long_Float := F / (2.0 + F);
         Z    : constant Long_Float := S * S;
         W    : constant Long_Float := Z * Z;
         T1   : constant Long_Float := W * (Lg2 + W * (Lg4 + W * Lg6));
         T2   : constant Long_Float :=
           Z * (Lg1 + W * (Lg3 + W * (Lg5 + W * Lg7)));
         R    : constant Long_Float := T2 + T1;
         DK   : constant Long_Float := Long_Float (K);
      begin
         return S * (Hfsq + R) + DK * Ln2_Lo - Hfsq + F + DK * Ln2_Hi;
      end;
   end Log;

end Ricemath_Solar.Libm;
