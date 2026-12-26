with Ricemath_Solar.Uncertain;

--  Transposition to a tilted plane: sky diffuse, ground-reflected and beam
--  irradiance. Angles are degrees, irradiances are W/m2. Inputs are checked
--  in argument order. Invalid_Input names the input; No_Value is a
--  nonfinite output.

package Ricemath_Solar.Transposition
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;

      --  dhi cos^2 (tilt / 2). Errors: surface_tilt in [0,180]; dhi in
      --  [0,Real'Last].
      function Isotropic_Sky_Diffuse (Surface_Tilt, Dhi : Real) return Result;

      --  ghi albedo sin^2 (tilt / 2). Errors: surface_tilt in [0,180];
      --  ghi in [0,Real'Last]; albedo in [0,1].
      function Ground_Diffuse (Surface_Tilt, Ghi, Albedo : Real) return Result;

      --  dni max (cos aoi, 0). Errors: the four angles as in
      --  Cos_Angle_Of_Incidence, then dni in [0,Real'Last].
      function Beam_Component
        (Surface_Tilt, Surface_Azimuth    : Real;
         Solar_Zenith, Solar_Azimuth, Dni : Real) return Result;

      --  dhi (ai rb + (1 - ai) cos^2 (tilt / 2)), ai = dni / dni_extra,
      --  rb = max (cos aoi, 0) / max (cos z, 0.01745).
      --  Errors: angles; dni, dhi in [0,Real'Last]; dni_extra > 0.
      function Hay_Davies_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Dni, Dhi, Dni_Extra                                        : Real)
         return Result;

      --  Hay-Davies with the factor 1 + f sin^3 (tilt / 2),
      --  f = sqrt (dni cos z / ghi), 0 for ghi = 0; at least 0.
      --  Errors: angles; dni, ghi, dhi in [0,Real'Last]; dni_extra > 0;
      --  No_Value for a nonfinite ratio.
      function Reindl_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Dni, Ghi, Dhi, Dni_Extra                                   : Real)
         return Result;

      --  dhi cos^2 (tilt / 2) (1 + f s^3) (1 + f cos^2 aoi sin^3 z),
      --  f = 1 - (dhi / ghi)^2 (1 for ghi = 0); at least 0.
      --  Errors: angles; ghi, dhi in [0,Real'Last].
      function Klucher_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Ghi, Dhi                                                   : Real)
         return Result;

      --  Isotropic + ghi (0.012 z - 0.04) sin^2 (tilt / 2), at least 0;
      --  evaluated in Long_Float and rounded once.
      --  Errors: surface_tilt, solar_zenith in [0,180]; ghi, dhi in
      --  [0,Real'Last].
      function King_Sky_Diffuse
        (Surface_Tilt, Solar_Zenith, Ghi, Dhi : Real) return Result;

      --  The three parts of the Perez 1990 sky diffuse irradiance, W/m2.
      --  The parts are not clamped.
      type Perez_Parts is record
         Isotropic   : Real := 0.0;
         Circumsolar : Real := 0.0;
         Horizon     : Real := 0.0;
      end record;

      type Perez_Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Perez_Parts;

            when False =>
               Failure : Error;
         end case;
      end record;

      --  Isotropic dhi (1 - f1) cos^2 (tilt / 2), circumsolar dhi f1 a / b,
      --  horizon dhi f2 sin tilt; all 0 for dhi = 0. Errors: the four angles
      --  as in Cos_Angle_Of_Incidence; dni, dhi in [0,Real'Last];
      --  dni_extra > 0; airmass_absolute in [0,Real'Last]. No_Value for a
      --  nonfinite result.
      function Perez_Components
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Dni, Dhi, Dni_Extra, Airmass_Absolute                      : Real)
         return Perez_Result;

      --  The sum of the Perez parts, at least 0. Errors as for
      --  Perez_Components.
      function Perez_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Dni, Dhi, Dni_Extra, Airmass_Absolute                      : Real)
         return Result;

      --  Measured overloads: same names and argument order, Measured
      --  arguments and an optional Correlation (identity by default). The
      --  nominal value is the plain result. A clamp or branch is a corner: a
      --  nominal point within two standard deviations of it gives the
      --  result with a near_limit note.
      package M is new Ricemath_Solar.Uncertain.Generic_Measured (Real);
      subtype Measured is M.Measured;
      subtype Measured_Result is M.Result;
      subtype Correlation is M.Correlation;
      function Ground_Diffuse
        (Surface_Tilt, Ghi, Albedo : Measured;
         R                         : Correlation := M.No_Correlation)
         return Measured_Result;
      function Isotropic_Sky_Diffuse
        (Surface_Tilt, Dhi : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function King_Sky_Diffuse
        (Surface_Tilt, Solar_Zenith, Ghi, Dhi : Measured;
         R                                    : Correlation :=
           M.No_Correlation) return Measured_Result;
      function Klucher_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Ghi, Dhi                                                   : Measured;
         R                                                          :
           Correlation := M.No_Correlation) return Measured_Result;
      function Perez_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Dni, Dhi, Dni_Extra, Airmass_Absolute                      : Measured;
         R                                                          :
           Correlation := M.No_Correlation) return Measured_Result;
      --  The three Perez parts, each with its own standard deviation,
      --  gradient and note. The parts are not clamped.
      type Perez_Measured_Parts is record
         Isotropic   : M.Output;
         Circumsolar : M.Output;
         Horizon     : M.Output;
      end record;

      type Perez_Measured_Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Perez_Measured_Parts;

            when False =>
               Failure : Error;
         end case;
      end record;

      function Perez_Components
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Dni, Dhi, Dni_Extra, Airmass_Absolute                      : Measured;
         R                                                          :
           Correlation := M.No_Correlation) return Perez_Measured_Result;
      function Beam_Component
        (Surface_Tilt, Surface_Azimuth    : Measured;
         Solar_Zenith, Solar_Azimuth, Dni : Measured;
         R                                : Correlation := M.No_Correlation)
         return Measured_Result;
      function Hay_Davies_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Dni, Dhi, Dni_Extra                                        : Measured;
         R                                                          :
           Correlation := M.No_Correlation) return Measured_Result;
      function Reindl_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Dni, Ghi, Dhi, Dni_Extra                                   : Measured;
         R                                                          :
           Correlation := M.No_Correlation) return Measured_Result;
   end Generic_Models;
end Ricemath_Solar.Transposition;
