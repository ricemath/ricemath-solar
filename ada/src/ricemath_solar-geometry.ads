with Ricemath_Solar.Uncertain;

--  Sun-surface geometry, air mass, extraterrestrial irradiance, trackers
--  and row shading. Angles are degrees, pressure is Pa, irradiance W/m2.
--  Inputs are checked in argument order. An out-of-range or nonfinite
--  input gives Invalid_Input. A nonfinite output gives No_Value.

package Ricemath_Solar.Geometry
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;

      type Surface is record
         Tilt    : Real := 0.0;
         Azimuth : Real := 0.0;
      end record;
      --  Tilt in [0,180]; azimuth in [0,360), both degrees.

      type Surface_Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Surface;

            when False =>
               Failure : Error;
         end case;
      end record;

      --  cos = cos b cos z + sin b sin z cos (az_sun - az_surf), limited
      --  to [-1,1]. Errors: tilt, zenith outside [0,180]; azimuths
      --  outside [-360,360].
      function Cos_Angle_Of_Incidence
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real)
         return Result;

      --  Kasten and Young: 1/(cos z + 0.50572 (96.07995 - z)^-1.6364),
      --  in Long_Float, rounded once. Errors: zenith outside [0,180];
      --  No_Value above 90 degrees.
      function Relative_Air_Mass (Zenith : Real) return Result;

      --  Relative air mass * pressure / 101325. Unitless.
      --  Errors: relative air mass or pressure not finite and > 0.
      function Absolute_Air_Mass
        (Relative_Air_Mass, Pressure : Real) return Result;

      --  S * (1.00011 + 0.034221 cos g + 0.00128 sin g + 0.000719 cos 2g
      --  + 0.000077 sin 2g), g = 2 pi (d - 1) / 365, in Long_Float. W/m2.
      --  Errors: day outside [1,367); solar constant not > 0.
      function Extraterrestrial_Irradiance
        (Day_Of_Year, Solar_Constant : Real) return Result;

      --  Rotation about the axis: atan2 (sin z sin d, cos b cos z
      --  - sin b sin z cos d), degrees. Errors: frame inputs outside
      --  their intervals (zenith, azimuth, axis tilt in [0,90), axis
      --  azimuth).
      function Tracker_Ideal_Rotation
        (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Real)
         return Result;

      --  Ideal rotation, backtracked when asked (ratio = |cos theta|/gcr),
      --  theta -= sign (theta) acos (ratio), in degrees, then clamped.
      --  Errors: frame, max angle in (0,90],
      --  gcr in (0,1]; No_Value at zenith >= 90.
      function Tracker_Rotation
        (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Real;
         Max_Angle, Gcr                                       : Real;
         Backtrack                                            : Boolean)
         return Result;

      --  Panel normal: e = cos a sin r - sin b sin a cos r,
      --  n = -sin b cos a cos r - sin a sin r, u = cos b cos r.
      --  Tilt = atan2 (sqrt (e^2 + n^2), u); azimuth = atan2 (e, n),
      --  reduced to [0,360). Both outputs are degrees.
      --  Errors: rotation in [-180,180], axis tilt in [0,90), axis
      --  azimuth in [-360,360].
      function Tracker_Surface
        (Rotation, Axis_Tilt, Axis_Azimuth : Real) return Surface_Result;

      --  atan2 (max (cos z, 0), sin z cos (az_sun - az_surf)), degrees.
      --  Errors: ranges of zenith and azimuths; No_Value above 90.
      function Profile_Angle
        (Solar_Zenith, Solar_Azimuth, Surface_Azimuth : Real) return Result;

      --  atan2 (s sin b, 1 - s cos b), s = gcr (1 - slant height), degrees.
      --  Errors: tilt in [0,90], gcr in (0,1], slant height in [0,1].
      function Masking_Angle
        (Surface_Tilt, Gcr, Slant_Height : Real) return Result;

      --  1 - sin p / (gcr sin (p + b)), limited to [0,1]. Unitless.
      --  Errors: profile in [0,180], tilt in [0,90], gcr in (0,1];
      --  No_Value when p + b >= 180 or p + b = 0.
      function Row_Shaded_Fraction
        (Profile_Angle, Surface_Tilt, Gcr : Real) return Result;

      --  cos^2 ((tilt + masking angle) / 2). Unitless.
      --  Errors: tilt and masking angle in [0,90].
      function Masked_Sky_View_Factor
        (Surface_Tilt, Masking_Angle : Real) return Result;
      --  Measured overloads: same names and argument order, Measured
      --  arguments and an optional Correlation (identity by default). The
      --  nominal value is the plain result. A branch or clamp is a corner: a
      --  nominal point within two standard deviations of it gives the
      --  result with a near_limit note.
      package M is new Ricemath_Solar.Uncertain.Generic_Measured (Real);
      subtype Measured is M.Measured;
      subtype Measured_Result is M.Result;
      subtype Correlation is M.Correlation;
      function Cos_Angle_Of_Incidence
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         R                                                          :
           Correlation := M.No_Correlation) return Measured_Result;
      type Measured_Surface (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Tilt    : M.Output;
               Azimuth : M.Output;

            when False =>
               Failure : Error;
         end case;
      end record;
      function Tracker_Ideal_Rotation
        (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Measured;
         R                                                    : Correlation :=
           M.No_Correlation) return Measured_Result;
      function Tracker_Rotation
        (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Measured;
         Max_Angle, Gcr                                       : Measured;
         Backtrack                                            : Boolean;
         R                                                    : Correlation :=
           M.No_Correlation) return Measured_Result;
      function Tracker_Surface
        (Rotation, Axis_Tilt, Axis_Azimuth : Measured;
         R                                 : Correlation := M.No_Correlation)
         return Measured_Surface;
      function Absolute_Air_Mass
        (Relative_Air_Mass, Pressure : Measured;
         R                           : Correlation := M.No_Correlation)
         return Measured_Result;
      function Relative_Air_Mass
        (Zenith : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Profile_Angle
        (Solar_Zenith, Solar_Azimuth, Surface_Azimuth : Measured;
         R                                            : Correlation :=
           M.No_Correlation) return Measured_Result;
      function Masking_Angle
        (Surface_Tilt, Gcr, Slant_Height : Measured;
         R                               : Correlation := M.No_Correlation)
         return Measured_Result;
      function Masked_Sky_View_Factor
        (Surface_Tilt, Masking_Angle : Measured;
         R                           : Correlation := M.No_Correlation)
         return Measured_Result;
      function Row_Shaded_Fraction
        (Profile_Angle, Surface_Tilt, Gcr : Measured;
         R                                : Correlation := M.No_Correlation)
         return Measured_Result;
      function Extraterrestrial_Irradiance
        (Day_Of_Year, Solar_Constant : Measured;
         R                           : Correlation := M.No_Correlation)
         return Measured_Result;
   end Generic_Models;
end Ricemath_Solar.Geometry;
