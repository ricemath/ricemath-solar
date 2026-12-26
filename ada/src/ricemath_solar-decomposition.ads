with Ricemath_Solar.Uncertain;

--  Irradiances are W/m2 and zenith is degrees. Indices have no units.
--  Invalid_Input: nonfinite inputs or stated domain violations, checked
--  in signature order. No_Value: nonfinite output, unless stated below.

package Ricemath_Solar.Decomposition
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;
      subtype Components_Result is Types.Components_Result;
      --  min(ghi/(extra*max(cos(z),0.065)),1). Dimensionless.
      --  Errors: ghi < 0, z outside [0,180], extra <= 0; common errors.
      function Clearness_Index (Ghi, Zenith, Dni_Extra : Real) return Result;
      --  1-0.09*k through 0.22; Horner quartic through 0.8; else 0.165.
      --  Quartic coefficients: 12.336,-16.638,4.388,-0.1604,0.9511.
      --  Dimensionless. Errors: index outside [0,1]; common errors.
      function Erbs_Diffuse_Fraction (Clearness_Index : Real) return Result;
      --  DNI=ghi*(1-df)/cos(z), DHI=ghi*df. At z>=87, DNI=0, DHI=ghi.
      --  df is Erbs_Diffuse_Fraction(Clearness_Index). Output: W/m2.
      --  Errors: Clearness_Index errors, then common output errors.
      function Erbs (Ghi, Zenith, Dni_Extra : Real) return Components_Result;
      --  1/(1+exp(a*(k-b))). Dimensionless; a and b have no units.
      --  Errors: index outside [0,1], nonfinite a or b; common errors.
      function Boland_Diffuse_Fraction
        (Clearness_Index, A, B : Real) return Result;
      --  Erbs component formula with the Boland fraction. Output: W/m2.
      --  Errors: Clearness_Index errors, then nonfinite a, b; common errors.
      function Boland
        (Ghi, Zenith, Dni_Extra, A, B : Real) return Components_Result;
      --  1-0.249*k below 0.35, 1.557-1.84*k through 0.75, else 0.177.
      --  Dimensionless. Errors: index outside [0,1]; common errors.
      function Orgill_Hollands_Diffuse_Fraction
        (Clearness_Index : Real) return Result;
      --  Erbs component formula with Orgill-Hollands df. Output: W/m2.
      --  Errors: Clearness_Index errors, then common output errors.
      function Orgill_Hollands
        (Ghi, Zenith, Dni_Extra : Real) return Components_Result;
      --  (ghi-dhi)/cos(z), W/m2; ghi>=0, dhi in [0,ghi], z in [0,180].
      --  Common errors; No_Value also for z>=90.
      function Closure_Dni (Ghi, Dhi, Zenith : Real) return Result;
      --  dhi+dni*max(cos(z),0), W/m2; dni,dhi>=0, z in [0,180].
      function Closure_Ghi (Dni, Dhi, Zenith : Real) return Result;
      --  ghi-dni*max(cos(z),0), W/m2; ghi,dni>=0, z in [0,180].
      --  Common errors; No_Value also for a negative result.
      function Closure_Dhi (Ghi, Dni, Zenith : Real) return Result;
      --  min(ghi/clear,max_index), or zero for clear=0. Dimensionless.
      --  Errors: ghi,clear<0 or max_index<=0, even if clear=0; common errors.
      function Clearsky_Index
        (Ghi, Clearsky_Ghi, Max_Index : Real) return Result;

      --  DISC model, Maxwell, SERI/TR-215-3087 (1987). Computed in
      --  Long_Float and rounded once. The first constant of Knc is 0.866.
      --  1/(cos z + 0.15 (93.885 - z)^-1.253), z in [0,90) degrees;
      --  dimensionless, at least 1. Errors: z outside [0,90).
      function Airmass_Kasten1966 (Zenith : Real) return Result;
      --  Kn = max (Knc - dKn, 0), dimensionless. Kt in [0,1]; air mass
      --  above 0, a value above 12 is set to 12. Kt <= 0.60 uses the low
      --  coefficient set. Errors: Kt, then Airmass.
      function Disc_Kn (Kt, Airmass : Real) return Result;
      --  I0n * Kn, W/m2. Ghi >= 0; zenith in [0,90); I0n > 0; absolute
      --  air mass > 0. Kt above 1 is set to 1; Ghi = 0 gives 0.
      --  Errors: in argument order.
      function Disc
        (Ghi, Zenith, I0_Normal, Airmass_Absolute : Real) return Result;

      --  Measured overloads: same names and argument order, Measured
      --  arguments and an optional Correlation (identity by default). The
      --  nominal value is the plain result. A branch or clamp is a corner: a
      --  nominal point within two standard deviations of it gives the
      --  result with a near_limit note.
      package M is new Ricemath_Solar.Uncertain.Generic_Measured (Real);
      subtype Measured is M.Measured;
      subtype Measured_Result is M.Result;
      subtype Correlation is M.Correlation;
      type Measured_Components (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Ghi : M.Output;
               Dni : M.Output;
               Dhi : M.Output;

            when False =>
               Failure : Error;
         end case;
      end record;
      function Clearness_Index
        (Ghi, Zenith, Dni_Extra : Measured;
         R                      : Correlation := M.No_Correlation)
         return Measured_Result;
      function Erbs_Diffuse_Fraction
        (Clearness_Index : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Boland_Diffuse_Fraction
        (Clearness_Index, A, B : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Orgill_Hollands_Diffuse_Fraction
        (Clearness_Index : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Erbs
        (Ghi, Zenith, Dni_Extra : Measured;
         R                      : Correlation := M.No_Correlation)
         return Measured_Components;
      function Boland
        (Ghi, Zenith, Dni_Extra, A, B : Measured;
         R                            : Correlation := M.No_Correlation)
         return Measured_Components;
      function Orgill_Hollands
        (Ghi, Zenith, Dni_Extra : Measured;
         R                      : Correlation := M.No_Correlation)
         return Measured_Components;
      function Closure_Dni
        (Ghi, Dhi, Zenith : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Closure_Ghi
        (Dni, Dhi, Zenith : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Closure_Dhi
        (Ghi, Dni, Zenith : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Clearsky_Index
        (Ghi, Clearsky_Ghi, Max_Index : Measured;
         R                            : Correlation := M.No_Correlation)
         return Measured_Result;
   end Generic_Models;
end Ricemath_Solar.Decomposition;
