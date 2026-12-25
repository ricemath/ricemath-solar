with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Solar.Dual;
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

   package D is new Ricemath_Solar.Dual.Generic_Dual (Long_Float);
   use type D.Dual;
   use M;

   function Dpoly (X : D.Dual; C : Coefficients) return D.Dual;
   function Dpoly (X : D.Dual; C : Coefficients) return D.Dual is
      T : D.Dual := D.Const (0.0);
   begin
      for I in reverse C'Range loop
         T := T * X + D.Const (C (I));
      end loop;
      return T;
   end Dpoly;

   function Dsum (T : Terms; Jme : D.Dual) return D.Dual;
   function Dsum (T : Terms; Jme : D.Dual) return D.Dual is
      S : D.Dual := D.Const (0.0);
   begin
      for K of T loop
         S := S + D.Scale (D.Cos (D.Scale (Jme, K.C) + D.Const (K.B)), K.A);
      end loop;
      return S;
   end Dsum;

   procedure Wrap (X : D.Dual; R, Dec : out D.Dual);
   --  R is X in [0,360); Dec is the signed distance to the nearest wrap.
   procedure Wrap (X : D.Dual; R, Dec : out D.Dual) is
      Kn    : constant Long_Float := Long_Float'Floor (X.V / 360.0 + 0.5);
      Dd    : constant D.Dual := X - D.Const (360.0 * Kn);
      Turns : constant Long_Float := (if Dd.V >= 0.0 then Kn else Kn - 1.0);
   begin
      R := X - D.Const (360.0 * Turns);
      Dec := Dd;
   end Wrap;

   function Out_Of
     (Nominal : Long_Float;
      Out_D   : D.Dual;
      V, S    : Real_Array;
      Dec     : D.Dual;
      R       : Correlation) return Output;
   function Out_Of
     (Nominal : Long_Float;
      Out_D   : D.Dual;
      V, S    : Real_Array;
      Dec     : D.Dual;
      R       : Correlation) return Output
   is
      Lo    : constant Real_Array := [990_557.5, -8000.0];
      Hi    : constant Real_Array := [3_912_880.5, 8000.0];
      Names : constant String := "jd,delta_t";
      Gr    : constant D.Grad := D.Gradient (Out_D, 2);
      Dr    : constant D.Grad := D.Gradient (Dec, 2);
      O     : constant Output :=
        Build (V, S, Lo, Hi, [Gr (1), Gr (2)], Names, Nominal, R);
      Dv    : constant Output :=
        Build (V, S, Lo, Hi, [Dr (1), Dr (2)], Names, Dec.V, R);
   begin
      return Seam_Note (O, 1, "jd", Dec.V, Std_Dev (Dv));
   end Out_Of;

   function Spa_Geocentric
     (Jd, Delta_T : Measured; R : Correlation := M.No_Correlation)
      return Measured_Geocentric
   is
      E                                                        :
        constant Error :=
          Check_Std_Dev ([Jd.Std_Dev, Delta_T.Std_Dev])
          or Check_Correlation (R, 2);
      Pl                                                       :
        constant Geocentric_Result := Spa_Geocentric (Jd.Value, Delta_T.Value);
      V                                                        :
        constant Real_Array := [Jd.Value, Delta_T.Value];
      S                                                        :
        constant Real_Array := [Jd.Std_Dev, Delta_T.Std_Dev];
      function C (X : Long_Float) return D.Dual renames D.Const;
      T0                                                       :
        constant D.Dual := C (2_451_545.0);
      Jdd                                                      :
        constant D.Dual := D.Var (Jd.Value, 1);
      Dtd                                                      :
        constant D.Dual := D.Var (Delta_T.Value, 2);
      Jde                                                      :
        constant D.Dual := Jdd + D.Scale (Dtd, 1.0 / 86_400.0);
      Jc                                                       :
        constant D.Dual := D.Scale (Jdd - T0, 1.0 / 36_525.0);
      Jce                                                      :
        constant D.Dual := D.Scale (Jde - T0, 1.0 / 36_525.0);
      Jme                                                      :
        constant D.Dual := D.Scale (Jce, 0.1);
      Lsum                                                     :
        constant D.Dual :=
          D.Scale
            ((((((C (0.0) * Jme + Dsum (L5, Jme)) * Jme + Dsum (L4, Jme))
                * Jme
                + Dsum (L3, Jme))
               * Jme
               + Dsum (L2, Jme))
              * Jme
              + Dsum (L1, Jme))
             * Jme
             + Dsum (L0, Jme),
             1.0E-8);
      Bsum                                                     :
        constant D.Dual :=
          D.Scale
            ((C (0.0) * Jme + Dsum (B1, Jme)) * Jme + Dsum (B0, Jme), 1.0E-8);
      Rsum                                                     :
        constant D.Dual :=
          D.Scale
            (((((C (0.0) * Jme + Dsum (R4, Jme)) * Jme + Dsum (R3, Jme))
               * Jme
               + Dsum (R2, Jme))
              * Jme
              + Dsum (R1, Jme))
             * Jme
             + Dsum (R0, Jme),
             1.0E-8);
      Longitude, D0, Theta, D1, Nu0, D2, Alpha, D3, Mean_L, D4 : D.Dual;
      Dpsi, Deps                                               : D.Dual :=
        C (0.0);
   begin
      if E.Kind /= No_Error then
         return (Ok => False, Failure => E);
      elsif not Pl.Ok then
         return (Ok => False, Failure => Pl.Failure);
      end if;
      Wrap (D.Deg (Lsum), Longitude, D0);
      Wrap (Longitude + C (180.0), Theta, D1);
      declare
         Latitude : constant D.Dual := D.Deg (Bsum);
         Beta     : constant D.Dual := -Latitude;
         A1       : constant D.Dual :=
           Dpoly
             (Jce,
              [297.850_36, 445_267.111_480, -0.001_914_2, 1.0 / 189_474.0]);
         A2       : constant D.Dual :=
           Dpoly
             (Jce,
              [357.527_72, 35_999.050_340, -0.000_160_3, -(1.0 / 300_000.0)]);
         A3       : constant D.Dual :=
           Dpoly
             (Jce, [134.962_98, 477_198.867_398, 0.008_697_2, 1.0 / 56_250.0]);
         A4       : constant D.Dual :=
           Dpoly
             (Jce,
              [93.271_91, 483_202.017_538, -0.003_682_5, 1.0 / 327_270.0]);
         A5       : constant D.Dual :=
           Dpoly
             (Jce, [125.044_52, -1_934.136_261, 0.002_070_8, 1.0 / 450_000.0]);
         Ps, Es   : D.Dual := C (0.0);
         Arg      : D.Dual;
      begin
         for Row of Spa_Terms.Nutation loop
            Arg :=
              D.Scale (A1, Row.Y0)
              + D.Scale (A2, Row.Y1)
              + D.Scale (A3, Row.Y2)
              + D.Scale (A4, Row.Y3)
              + D.Scale (A5, Row.Y4);
            Arg := D.Rad (Arg);
            Ps := Ps + (C (Row.A) + D.Scale (Jce, Row.B)) * D.Sin (Arg);
            Es := Es + (C (Row.C) + D.Scale (Jce, Row.D)) * D.Cos (Arg);
         end loop;
         Dpsi := D.Scale (Ps, 1.0 / 36_000_000.0);
         Deps := D.Scale (Es, 1.0 / 36_000_000.0);
         declare
            Eps             : constant D.Dual :=
              D.Scale
                (Dpoly
                   (D.Scale (Jme, 0.1),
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
                     2.45]),
                 1.0 / 3600.0)
              + Deps;
            Dtau            : constant D.Dual :=
              C (-20.4898) / (C (3600.0) * Rsum);
            Lambda          : constant D.Dual := Theta + Dpsi + Dtau;
            Er              : constant D.Dual := D.Rad (Eps);
            L               : constant D.Dual := D.Rad (Lambda);
            B               : constant D.Dual := D.Rad (Beta);
            Nu              : D.Dual;
            Decl            : D.Dual;
            Eot             : D.Dual;
            Minutes, Hi, Lo : D.Dual;
         begin
            Wrap
              (C (280.460_618_37)
               + D.Scale (Jdd - T0, 360.985_647_366_29)
               + Jc
                 * Jc
                 * (C (0.000_387_933) - D.Scale (Jc, 1.0 / 38_710_000.0)),
               Nu0,
               D2);
            Nu := Nu0 + Dpsi * D.Cos (Er);
            Wrap
              (D.Deg
                 (D.Atan2
                    (D.Sin (L) * D.Cos (Er) - D.Tan (B) * D.Sin (Er),
                     D.Cos (L))),
               Alpha,
               D3);
            Decl :=
              D.Deg
                (D.Arcsin
                   (D.Sin (B)
                    * D.Cos (Er)
                    + D.Cos (B) * D.Sin (Er) * D.Sin (L)));
            Wrap
              (Dpoly
                 (Jme,
                  [280.466_456_7,
                   360_007.698_277_9,
                   0.030_320_28,
                   1.0 / 49_931.0,
                   -(1.0 / 15_300.0),
                   -(1.0 / 2_000_000.0)]),
               Mean_L,
               D4);
            Minutes :=
              D.Scale
                (Mean_L - C (0.005_718_3) - Alpha + Dpsi * D.Cos (Er), 4.0);
            Hi := C (20.0) - Minutes;
            Lo := Minutes + C (20.0);
            Eot :=
              (if Hi.V < 0.0
               then Minutes - C (1440.0)
               elsif Lo.V < 0.0
               then Minutes + C (1440.0)
               else Minutes);
            declare
               --  The seam nearest to the equation of time.
               Dq : D.Dual := D3;
               function Nearer (A, B : D.Dual) return D.Dual
               is (if abs A.V <= abs B.V then A else B);
            begin
               Dq := Nearer (Dq, D4);
               Dq := Nearer (Dq, Hi);
               Dq := Nearer (Dq, Lo);
               return
                 (Ok                     => True,
                  Heliocentric_Longitude =>
                    Out_Of
                      (Pl.Value.Heliocentric_Longitude,
                       Longitude,
                       V,
                       S,
                       D0,
                       R),
                  Heliocentric_Latitude  =>
                    Out_Of
                      (Pl.Value.Heliocentric_Latitude,
                       Latitude,
                       V,
                       S,
                       D.Const (1.0E300),
                       R),
                  Radius_Vector          =>
                    Out_Of
                      (Pl.Value.Radius_Vector,
                       Rsum,
                       V,
                       S,
                       D.Const (1.0E300),
                       R),
                  Nutation_Longitude     =>
                    Out_Of
                      (Pl.Value.Nutation_Longitude,
                       Dpsi,
                       V,
                       S,
                       D.Const (1.0E300),
                       R),
                  Nutation_Obliquity     =>
                    Out_Of
                      (Pl.Value.Nutation_Obliquity,
                       Deps,
                       V,
                       S,
                       D.Const (1.0E300),
                       R),
                  True_Obliquity         =>
                    Out_Of
                      (Pl.Value.True_Obliquity,
                       Eps,
                       V,
                       S,
                       D.Const (1.0E300),
                       R),
                  Apparent_Longitude     =>
                    Out_Of (Pl.Value.Apparent_Longitude, Lambda, V, S, D1, R),
                  Apparent_Sidereal_Time =>
                    Out_Of (Pl.Value.Apparent_Sidereal_Time, Nu, V, S, D2, R),
                  Right_Ascension        =>
                    Out_Of (Pl.Value.Right_Ascension, Alpha, V, S, D3, R),
                  Declination            =>
                    Out_Of
                      (Pl.Value.Declination, Decl, V, S, D.Const (1.0E300), R),
                  Equation_Of_Time       =>
                    Out_Of (Pl.Value.Equation_Of_Time, Eot, V, S, Dq, R));
            end;
         end;
      end;
   end Spa_Geocentric;
end Ricemath_Solar.Spa_Geocentric;
