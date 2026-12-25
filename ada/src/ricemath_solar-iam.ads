with Ricemath_Solar.Uncertain;

--  Incidence angle modifiers (IAM), without units. The angle of incidence
--  (Aoi) is in degrees. Every model gives 0 at Aoi >= 90.
--  Invalid_Input: checks in signature order. No_Value: a nonfinite output.

package Ricemath_Solar.Iam
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;
      type Reals is array (Positive range <>) of Real;
      type Coefficients is array (1 .. 6) of Real;

      --  max(1 - b0*(2*sin(t/2)^2)/cos(t), 0), t = Aoi in radians.
      --  Invalid_Input: aoi outside [0,180]; b0 outside [0,Real'Last].
      function Ashrae_Iam (Aoi, B0 : Real) return Result;

      --  expm1(-cos(t)/a_r) / expm1(-1/a_r).
      --  Invalid_Input: aoi outside [0,180]; a_r <= 0.
      function Martin_Ruiz_Iam (Aoi, A_R : Real) return Result;

      --  Fresnel losses and absorption; tr = asin(sin(t)/n), 1 at Aoi = 0.
      --  absorb*(1-(rs+rp)/2)*((n+1)^2/(4n)), n is the refractive index,
      --  extinction is in 1/m, thickness in m.
      --  Invalid_Input: aoi outside [0,180]; n < 1; extinction or
      --  thickness outside [0,Real'Last].
      function Physical_Iam
        (Aoi, N, Extinction, Thickness : Real) return Result;

      --  1 - (2*sin(t/2)^2)^5. Invalid_Input: aoi outside [0,180].
      function Schlick_Iam (Aoi : Real) return Result;

      --  max(b0 + b1*aoi + ... + b5*aoi^5, 0) by Horner's rule.
      --  Invalid_Input: aoi outside [0,180], then a nonfinite "b".
      function Sapm_Iam (Aoi : Real; B : Coefficients) return Result;

      --  Linear interpolation of knots (Angles in degrees, Values >= 0);
      --  the end value outside the table. Invalid_Input, in this order:
      --  aoi; "angles" (fewer than 2); "values" (other length);
      --  "angles" (outside [0,90]); "angles" (not strictly rising);
      --  "values" (outside [0,Real'Last]).
      function Table_Iam (Aoi : Real; Angles, Values : Reals) return Result;

      --  Measured overloads: same names and argument order, Measured
      --  arguments and an optional Correlation (identity by default). The
      --  nominal value is the plain result. The branch at 90 degrees and the
      --  clamp at 0 are corners: a nominal point within two standard
      --  deviations gives the result with a near_limit note.
      package M is new Ricemath_Solar.Uncertain.Generic_Measured (Real);
      subtype Measured is M.Measured;
      subtype Measured_Result is M.Result;
      subtype Correlation is M.Correlation;
      function Ashrae_Iam
        (Aoi, B0 : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Martin_Ruiz_Iam
        (Aoi, A_R : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Physical_Iam
        (Aoi, N, Extinction, Thickness : Measured;
         R                             : Correlation := M.No_Correlation)
         return Measured_Result;
      function Schlick_Iam
        (Aoi : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
   end Generic_Models;
end Ricemath_Solar.Iam;
