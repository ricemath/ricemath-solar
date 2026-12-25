--  Geocentric solar position by the solar position algorithm (periodic
--  terms of Ricemath_Solar.Spa_Terms). All values are Long_Float (Rust f64).
--  Angles are degrees, the radius vector is in AU, the equation of time is
--  in minutes, the Julian day is in days and delta T is in seconds.

with Ricemath_Solar.Uncertain;

package Ricemath_Solar.Spa_Geocentric
  with SPARK_Mode => Off --  Float arithmetic and error strings.
is
   use Long_Float_Types;

   type Geocentric_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Geocentric;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  A position or an error.

   function Limit (X : Long_Float) return Long_Float;
   --  x - 360*floor(x/360): an angle in [0,360).

   function Equation_Of_Time
     (Jme, Alpha, Dpsi, E : Long_Float) return Long_Float;
   --  4*(L0 - 0.0057183 - alpha + dpsi*cos(e)) in minutes, L0 the mean
   --  longitude in degrees; alpha and dpsi in degrees, e in radians.
   --  A value above 20 or below -20 moves by a day
   --  (1440 minutes); the limits themselves stay. No errors.

   function Spa_Geocentric (Jd, Delta_T : Long_Float) return Geocentric_Result;
   --  Position of the sun from the Julian day Jd (UT, days) and Delta_T
   --  (TT - UT, seconds): heliocentric position, nutation, true obliquity,
   --  apparent longitude, apparent sidereal time, right ascension,
   --  declination and equation of time. Invalid_Input: "jd" outside
   --  [990557.5, 3912880.5], then "delta_t" outside [-8000, 8000].
   --  No_Value: a nonfinite field.

   --  Measured overload of Spa_Geocentric: Measured jd and delta_t, an
   --  optional Correlation (identity by default). Each field is the plain
   --  value with its standard deviation. A wrap of an angle by 360 degrees
   --  and the move of the equation of time by 1440 minutes are corners: a
   --  nominal point within two standard deviations of one gives the field
   --  with a near_limit note that names jd.
   package M is new Ricemath_Solar.Uncertain.Generic_Measured (Long_Float);
   subtype Measured is M.Measured;
   subtype Correlation is M.Correlation;

   type Measured_Geocentric (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Heliocentric_Longitude  : M.Output;
            Heliocentric_Latitude   : M.Output;
            Radius_Vector           : M.Output;
            Nutation_Longitude      : M.Output;
            Nutation_Obliquity      : M.Output;
            True_Obliquity          : M.Output;
            Apparent_Longitude      : M.Output;
            Apparent_Sidereal_Time  : M.Output;
            Right_Ascension         : M.Output;
            Declination             : M.Output;
            Equation_Of_Time        : M.Output;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Spa_Geocentric
     (Jd, Delta_T : Measured; R : Correlation := M.No_Correlation)
      return Measured_Geocentric;
end Ricemath_Solar.Spa_Geocentric;
