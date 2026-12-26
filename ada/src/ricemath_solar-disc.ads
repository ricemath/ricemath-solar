--  The DISC model of direct normal irradiance from global horizontal
--  irradiance: Maxwell, SERI/TR-215-3087 (1987), equations (3-3) and (3-8)
--  to (3-17). Irradiances are W/m2, zenith is degrees, air mass and the
--  clearness index have no units. The first constant of Knc is 0.866: the
--  scanned report prints 0.886, struck out by hand and written as 0.866.
--  Invalid_Input: the first input that breaks its rule, in argument order.
--  No_Value: a nonfinite result. Each function computes in Long_Float and
--  rounds once to Real.

package Ricemath_Solar.Disc
  with SPARK_Mode => Off --  Models use IEEE arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;

      --  1/(cos z + 0.15 (93.885 - z)**(-1.253)), z in degrees. At least 1.
      --  Errors: zenith outside [0, 90).
      function Airmass_Kasten1966 (Zenith : Real) return Result;

      --  Direct beam transmittance Kn = Knc - dKn, at least 0, for the
      --  clearness index Kt in [0, 1] and an absolute air mass above 0.
      --  An air mass above 12 is set to 12. Kt up to 0.60 uses the low
      --  coefficient set. Errors: kt, airmass.
      function Disc_Kn (Kt, Airmass : Real) return Result;

      --  Direct normal irradiance in W/m2: I0n * Kn, at least 0. Ghi is at
      --  least 0, Zenith in [0, 90), I0_Normal above 0 and Airmass_Absolute
      --  above 0 (set to 12 above 12). Kt above 1 is set to 1; Ghi = 0
      --  gives 0. Errors: ghi, zenith, i0_normal, airmass_absolute.
      function Disc
        (Ghi, Zenith, I0_Normal, Airmass_Absolute : Real) return Result;
   end Generic_Models;
end Ricemath_Solar.Disc;
