with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Solar.Libm
  with SPARK_Mode => Off  --  Float arithmetic and bit conversion.
is
   --  origin: FreeBSD /usr/src/lib/msun/src/e_exp.c
   --  Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
   --  Permission to use, copy, modify, and distribute this software is
   --  freely granted, provided that this notice is preserved.
   --  The port follows the Rust libm crate 0.2.16 (MIT licence).

   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_32;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function High_Word (X : Long_Float) return Interfaces.Unsigned_32
   is (Interfaces.Unsigned_32 (Interfaces.Shift_Right (To_Bits (X), 32)));

   X1p1023  : constant Long_Float := From_Bits (16#7FE0_0000_0000_0000#);
   X1p53    : constant Long_Float := From_Bits (16#4340_0000_0000_0000#);
   X1p_1022 : constant Long_Float := From_Bits (16#0010_0000_0000_0000#);

   function Scalbn (X : Long_Float; N : Integer) return Long_Float is
      Y : Long_Float := X;
      M : Integer := N;
   begin
      if M > 1023 then
         Y := Y * X1p1023;
         M := M - 1023;
         if M > 1023 then
            Y := Y * X1p1023;
            M := Integer'Min (M - 1023, 1023);
         end if;
      elsif M < -1022 then
         Y := Y * (X1p_1022 * X1p53);
         M := M + 1022 - 53;
         if M < -1022 then
            Y := Y * (X1p_1022 * X1p53);
            M := Integer'Max (M + 1022 - 53, -1022);
         end if;
      end if;
      return
        Y
        * From_Bits
            (Interfaces.Shift_Left (Interfaces.Unsigned_64 (16#3FF# + M), 52));
   end Scalbn;

   Ln2_Hi  : constant Long_Float := 6.93147180369123816490e-01;
   Ln2_Lo  : constant Long_Float := 1.90821492927058770002e-10;
   Inv_Ln2 : constant Long_Float := 1.44269504088896338700e+00;
   P1      : constant Long_Float := 1.66666666666666019037e-01;
   P2      : constant Long_Float := -2.77777777770155933842e-03;
   P3      : constant Long_Float := 6.61375632143793436117e-05;
   P4      : constant Long_Float := -1.65339022054652515390e-06;
   P5      : constant Long_Float := 4.13813679705723846039e-08;

   function Exp (X : Long_Float) return Long_Float is
      R      : Long_Float := X;
      Hi, Lo : Long_Float;
      K      : Integer;
      Neg    : constant Boolean := To_Bits (X) >= 16#8000_0000_0000_0000#;
      Hx     : constant Interfaces.Unsigned_32 :=
        High_Word (X) and 16#7FFF_FFFF#;
   begin
      if Hx >= 16#4086_232B# then
         if X /= X then
            return X;
         end if;
         if X > 709.782712893383973096 then
            return X * X1p1023;
         end if;
         if X < -745.13321910194110842 then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3FD6_2E42# then
         if Hx >= 16#3FF0_A2B2# then
            --  The Rust cast truncates toward zero.
            K :=
              Integer
                (Long_Float'Truncation
                   (Inv_Ln2 * X + (if Neg then -0.5 else 0.5)));
         else
            K := (if Neg then -1 else 1);
         end if;
         Hi := X - Long_Float (K) * Ln2_Hi;
         Lo := Long_Float (K) * Ln2_Lo;
         R := Hi - Lo;
      elsif Hx > 16#3E30_0000# then
         K := 0;
         Hi := X;
         Lo := 0.0;
      else
         return 1.0 + X;
      end if;
      declare
         Xx : constant Long_Float := R * R;
         C  : constant Long_Float :=
           R - Xx * (P1 + Xx * (P2 + Xx * (P3 + Xx * (P4 + Xx * P5))));
         Y  : constant Long_Float := 1.0 + (R * C / (2.0 - C) - Lo + Hi);
      begin
         return (if K = 0 then Y else Scalbn (Y, K));
      end;
   end Exp;

   function Floor (X : Long_Float) return Long_Float is
   begin
      if X /= X or else abs X >= 4.503599627370496e15 then
         return X;
      end if;
      return Long_Float'Floor (X);
   end Floor;

end Ricemath_Solar.Libm;
