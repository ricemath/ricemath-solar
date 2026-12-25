with Ricemath_Solar.Spa_Topocentric;
with Ricemath_Solar.Uncertain;

--  Solar position at a site and simple position formulas. Angles are
--  degrees, hours are UT, longitude is east positive. Inputs are checked in
--  argument order. Invalid_Input names the input; No_Value is a nonfinite
--  output or a day without a sunrise.

package Ricemath_Solar.Position
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   use Long_Float_Types;

   type Sun_Times_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Sun_Times;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Transit, sunrise and sunset as UT day fractions, or an error.

   --  Topocentric position of the sun: Spa_Geocentric (jd, delta_t), then
   --  Spa_Topocentric for the site; every field must be finite.
   --  Units: jd days (UT), delta_t seconds, angles degrees.
   --  Errors: those of both steps, then No_Value for a nonfinite field.
   function Solar_Position
     (Jd, Delta_T : Long_Float; Where : Site)
      return Spa_Topocentric.Topocentric_Result;

   --  Measured overload of Solar_Position: Measured jd, delta_t and site, an
   --  optional Correlation over the eight inputs (jd, delta_t, latitude,
   --  longitude, elevation, pressure, temperature, refraction). The result
   --  chains the gradients of Spa_Geocentric and Spa_Topocentric; a corner
   --  of either step gives the field with a near_limit note.
   package Topo renames Ricemath_Solar.Spa_Topocentric;
   function Solar_Position
     (Jd, Delta_T : Topo.Measured;
      Where       : Topo.Measured_Site;
      R           : Topo.Correlation := Topo.M.No_Correlation)
      return Topo.Measured_Topocentric;

   type Measured_Sun_Times (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Transit : Topo.M.Output;
            Sunrise : Topo.M.Output;
            Sunset  : Topo.M.Output;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Measured overload of Sun_Rise_Transit_Set: Measured jd_0h_ut,
   --  delta_t and site, an optional Correlation over the eight inputs in
   --  the order of Solar_Position. A move of a time to the next or the
   --  previous day, and the polar day and night, are corners: a nominal
   --  point within two standard deviations of one gives the field with a
   --  near_limit note that names jd_0h_ut.
   function Sun_Rise_Transit_Set
     (Jd_0h_Ut, Delta_T : Topo.Measured;
      Where             : Topo.Measured_Site;
      R                 : Topo.Correlation := Topo.M.No_Correlation)
      return Measured_Sun_Times;

   --  One-step SPA method with a horizon of -0.8333 degrees:
   --  cos H0 = (sin h0 - sin phi sin d) / (cos phi cos d), then the
   --  corrections of Reda and Andreas for transit, sunrise and sunset.
   --  Units: jd_0h_ut days (midnight UT, ends in .5), delta_t seconds,
   --  results in days. Invalid_Input: "jd_0h_ut" outside
   --  [990557.5,3912880.5] or not ending in .5; the site checks of
   --  Spa_Topocentric. No_Value: |cos H0| >= 1 or a nonfinite result.
   function Sun_Rise_Transit_Set
     (Jd_0h_Ut, Delta_T : Long_Float; Where : Site) return Sun_Times_Result;

   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;

      type Pair is record
         Zenith  : Real := 0.0;
         Azimuth : Real := 0.0;
      end record;

      type Pair_Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Pair;

            when False =>
               Failure : Error;
         end case;
      end record;

      --  a = 15 (hours - 12) + longitude + eot / 4, then a - 360 floor
      --  ((a + 180) / 360): degrees in [-180,180). Errors: hours_ut in
      --  [0,24]; longitude in [-180,180]; equation_of_time in [-30,30].
      function Hour_Angle
        (Hours_Ut, Longitude, Equation_Of_Time : Real) return Result;

      --  cos z = sin p sin d + cos p cos d cos h, limited to [-1,1];
      --  azimuth = atan2 (sin h, cos h sin p - tan d cos p) + 180, in
      --  [0,360). Degrees. Errors: latitude in [-90,90]; declination in
      --  [-24,24]; hour_angle in [-180,180].
      function Analytic_Sun_Position
        (Latitude, Declination, Hour_Angle : Real) return Pair_Result;

      --  acos (-a / b), a = sin p sin d, b = cos p cos d; 180 when a >= b
      --  (polar day), 0 when -a >= b (polar night). Degrees.
      --  Errors: latitude in [-90,90]; declination in [-24,24].
      function Sunset_Hour_Angle (Latitude, Declination : Real) return Result;

      --  dni_extra 24 / pi (cos p cos d sin w + w sin p sin d), at least 0,
      --  w = sunset hour angle in radians. Wh/m2 per day.
      --  Errors: latitude, declination, dni_extra in [0,Real'Last];
      --  No_Value on overflow.
      function Daily_Extraterrestrial_Horizontal
        (Latitude, Declination, Dni_Extra : Real) return Result;
      --  Measured overloads: same names and argument order, Measured
      --  arguments and an optional Correlation (identity by default). The
      --  nominal value is the plain result. A branch, clamp or wrap is a
      --  corner: a nominal point within two standard deviations of it gives
      --  the result with a near_limit note.
      package M is new Ricemath_Solar.Uncertain.Generic_Measured (Real);
      subtype Measured is M.Measured;
      subtype Measured_Result is M.Result;
      subtype Correlation is M.Correlation;
      type Measured_Pair (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Zenith  : M.Output;
               Azimuth : M.Output;

            when False =>
               Failure : Error;
         end case;
      end record;
      function Hour_Angle
        (Hours_Ut, Longitude, Equation_Of_Time : Measured;
         R                                     : Correlation :=
           M.No_Correlation) return Measured_Result;
      function Analytic_Sun_Position
        (Latitude, Declination, Hour_Angle : Measured;
         R                                 : Correlation := M.No_Correlation)
         return Measured_Pair;
      function Sunset_Hour_Angle
        (Latitude, Declination : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Daily_Extraterrestrial_Horizontal
        (Latitude, Declination, Dni_Extra : Measured;
         R                                : Correlation := M.No_Correlation)
         return Measured_Result;
   end Generic_Models;
end Ricemath_Solar.Position;
