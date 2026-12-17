--  Geocentric solar position by the solar position algorithm (periodic
--  terms of Ricemath_Solar.Spa_Terms). All values are Long_Float (Rust f64).
--  Angles are degrees, the radius vector is in AU, the equation of time is
--  in minutes, the Julian day is in days and delta T is in seconds.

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
end Ricemath_Solar.Spa_Geocentric;
