with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Solar.Spa_Terms;

package body Ricemath_Solar.Spa_Geocentric
  with SPARK_Mode => Off --  Float arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   package Math renames Ada.Numerics.Long_Elementary_Functions;
   use Spa_Terms;
   Rad : constant Long_Float := 0.017453292519943295;
   Deg : constant Long_Float := 57.29577951308232;

   type Coefficients is array (Positive range <>) of Long_Float;

   function Limit (X : Long_Float) return Long_Float
   is (X - 360.0 * Long_Float'Floor (X / 360.0));

   function Poly (X : Long_Float; C : Coefficients) return Long_Float;
   --  Horner's rule, lowest power first.
   function Poly (X : Long_Float; C : Coefficients) return Long_Float is
      T : Long_Float := 0.0;
   begin
      for I in reverse C'Range loop
         T := T * X + C (I);
      end loop;
      return T;
   end Poly;

   function Sum (T : Terms; Jme : Long_Float) return Long_Float;
   function Sum (T : Terms; Jme : Long_Float) return Long_Float is
      S : Long_Float := 0.0;
   begin
      for K of T loop
         S := S + K.A * Math.Cos (K.B + K.C * Jme);
      end loop;
      return S;
   end Sum;

   function Nutation_Angles (Jce : Long_Float) return Coefficients;
   --  The five fundamental arguments in degrees.
   function Nutation_Angles (Jce : Long_Float) return Coefficients
   is ([Poly
          (Jce, [297.850_36, 445_267.111_480, -0.001_914_2, 1.0 / 189_474.0]),
        Poly
          (Jce,
           [357.527_72, 35_999.050_340, -0.000_160_3, -(1.0 / 300_000.0)]),
        Poly (Jce, [134.962_98, 477_198.867_398, 0.008_697_2, 1.0 / 56_250.0]),
        Poly
          (Jce, [93.271_91, 483_202.017_538, -0.003_682_5, 1.0 / 327_270.0]),
        Poly
          (Jce, [125.044_52, -1_934.136_261, 0.002_070_8, 1.0 / 450_000.0])]);

   procedure Nutation (Jce : Long_Float; Dpsi, Deps : out Long_Float);
   procedure Nutation (Jce : Long_Float; Dpsi, Deps : out Long_Float) is
      X    : constant Coefficients := Nutation_Angles (Jce);
      Arg  : Long_Float;
      R    : Long_Float;
      P, E : Long_Float := 0.0;
   begin
      for Row of Spa_Terms.Nutation loop
         Arg := 0.0 + Row.Y0 * X (1);
         Arg := Arg + Row.Y1 * X (2);
         Arg := Arg + Row.Y2 * X (3);
         Arg := Arg + Row.Y3 * X (4);
         Arg := Arg + Row.Y4 * X (5);
         R := Arg * Rad;
         P := P + (Row.A + Row.B * Jce) * Math.Sin (R);
         E := E + (Row.C + Row.D * Jce) * Math.Cos (R);
      end loop;
      Dpsi := P / 36_000_000.0;
      Deps := E / 36_000_000.0;
   end Nutation;

   function Equation_Of_Time
     (Jme, Alpha, Dpsi, E : Long_Float) return Long_Float
   is
      L0 : constant Long_Float :=
        Limit
          (Poly
             (Jme,
              [280.466_456_7,
               360_007.698_277_9,
               0.030_320_28,
               1.0 / 49_931.0,
               -(1.0 / 15_300.0),
               -(1.0 / 2_000_000.0)]));
      M  : constant Long_Float :=
        4.0 * (L0 - 0.005_718_3 - Alpha + Dpsi * Math.Cos (E));
   begin
      if M > 20.0 then
         return M - 1440.0;
      elsif M < -20.0 then
         return M + 1440.0;
      end if;
      return M;
   end Equation_Of_Time;

   function Atan2 (Y, X : Long_Float) return Long_Float
   is (if Y = 0.0 and then X = 0.0 then 0.0 else Math.Arctan (Y, X));
   --  Rust gives 0 for (0, 0); Ada raises an exception.

   function Spa_Geocentric (Jd, Delta_T : Long_Float) return Geocentric_Result
   is
      E : constant Error :=
        Check_Range ("jd", Jd, 990_557.5, 3_912_880.5)
        or Check_Range ("delta_t", Delta_T, -8000.0, 8000.0);
   begin
      if E.Kind /= No_Error then
         return (False, E);
      end if;
      declare
         Jde        : constant Long_Float := Jd + Delta_T / 86_400.0;
         Jc         : constant Long_Float := (Jd - 2_451_545.0) / 36_525.0;
         Jce        : constant Long_Float := (Jde - 2_451_545.0) / 36_525.0;
         Jme        : constant Long_Float := Jce / 10.0;
         Lsum       : constant Long_Float :=
           (((((0.0 * Jme + Sum (L5, Jme)) * Jme + Sum (L4, Jme))
              * Jme
              + Sum (L3, Jme))
             * Jme
             + Sum (L2, Jme))
            * Jme
            + Sum (L1, Jme))
           * Jme
           + Sum (L0, Jme);
         Bsum       : constant Long_Float :=
           (0.0 * Jme + Sum (B1, Jme)) * Jme + Sum (B0, Jme);
         Rsum       : constant Long_Float :=
           ((((0.0 * Jme + Sum (R4, Jme)) * Jme + Sum (R3, Jme))
             * Jme
             + Sum (R2, Jme))
            * Jme
            + Sum (R1, Jme))
           * Jme
           + Sum (R0, Jme);
         Longitude  : constant Long_Float := Limit ((Lsum / 1.0E8) * Deg);
         Latitude   : constant Long_Float := (Bsum / 1.0E8) * Deg;
         Radius     : constant Long_Float := Rsum / 1.0E8;
         Theta      : constant Long_Float := Limit (Longitude + 180.0);
         Beta       : constant Long_Float := -Latitude;
         Dpsi, Deps : Long_Float;
      begin
         Nutation (Jce, Dpsi, Deps);
         declare
            Eps     : constant Long_Float :=
              Poly
                (Jme / 10.0,
                 [84_381.448,
                  -4680.93,
                  -1.55,
                  1999.25,
                  -51.38,
                  -249.67,
                  -39.05,
                  7.12,
                  27.87,
                  5.79,
                  2.45])
              / 3600.0
              + Deps;
            Dtau    : constant Long_Float := -20.4898 / (3600.0 * Radius);
            Lambda  : constant Long_Float := Theta + Dpsi + Dtau;
            Nu0     : constant Long_Float :=
              Limit
                (280.460_618_37
                 + 360.985_647_366_29 * (Jd - 2_451_545.0)
                 + Jc * Jc * (0.000_387_933 - Jc / 38_710_000.0));
            Er      : constant Long_Float := Eps * Rad;
            Nu      : constant Long_Float := Nu0 + Dpsi * Math.Cos (Er);
            L       : constant Long_Float := Lambda * Rad;
            B       : constant Long_Float := Beta * Rad;
            Alpha   : constant Long_Float :=
              Limit
                (Atan2
                   (Math.Sin (L)
                    * Math.Cos (Er)
                    - Math.Tan (B) * Math.Sin (Er),
                    Math.Cos (L))
                 * Deg);
            Decl    : constant Long_Float :=
              Math.Arcsin
                (Math.Sin (B)
                 * Math.Cos (Er)
                 + Math.Cos (B) * Math.Sin (Er) * Math.Sin (L))
              * Deg;
            Minutes : constant Long_Float :=
              Equation_Of_Time (Jme, Alpha, Dpsi, Er);
            R       : constant Geocentric :=
              (Longitude,
               Latitude,
               Radius,
               Dpsi,
               Deps,
               Eps,
               Lambda,
               Nu,
               Alpha,
               Decl,
               Minutes);
         begin
            for V of
              Coefficients'
                ([R.Heliocentric_Longitude,
                  R.Heliocentric_Latitude,
                  R.Radius_Vector,
                  R.Nutation_Longitude,
                  R.Nutation_Obliquity,
                  R.True_Obliquity,
                  R.Apparent_Longitude,
                  R.Apparent_Sidereal_Time,
                  R.Right_Ascension,
                  R.Declination,
                  R.Equation_Of_Time])
            loop
               if not (V >= -Long_Float'Last and then V <= Long_Float'Last)
               then
                  return
                    (False,
                     No_Value_Error
                       ("the result is not a finite value of the type"));
               end if;
            end loop;
            return (True, R);
         end;
      end;
   end Spa_Geocentric;
end Ricemath_Solar.Spa_Geocentric;
