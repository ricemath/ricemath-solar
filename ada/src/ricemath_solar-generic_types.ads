--  The shared structs of src/types.rs and src/position.rs, and the result
--  type. Instances: Float_Types and Long_Float_Types.
generic
   type Real is digits <>;
package Ricemath_Solar.Generic_Types
  with SPARK_Mode => Off  --  Float arithmetic of the later rows.
is

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real := 0.0;
         when False =>
            Failure : Error;
      end case;
   end record;
   --  A value or an error.

   type Site is record
      Latitude               : Long_Float := 0.0;
      Longitude              : Long_Float := 0.0;
      Elevation              : Long_Float := 0.0;
      Pressure               : Long_Float := 0.0;
      Temperature            : Long_Float := 0.0;
      Atmospheric_Refraction : Long_Float := 0.0;
   end record;
   --  The solar position types hold Long_Float values only (Rust f64).

   type Geocentric is record
      Heliocentric_Longitude : Long_Float := 0.0;
      Heliocentric_Latitude  : Long_Float := 0.0;
      Radius_Vector          : Long_Float := 0.0;
      Nutation_Longitude     : Long_Float := 0.0;
      Nutation_Obliquity     : Long_Float := 0.0;
      True_Obliquity         : Long_Float := 0.0;
      Apparent_Longitude     : Long_Float := 0.0;
      Apparent_Sidereal_Time : Long_Float := 0.0;
      Right_Ascension        : Long_Float := 0.0;
      Declination            : Long_Float := 0.0;
      Equation_Of_Time       : Long_Float := 0.0;
   end record;

   type Topocentric is record
      Hour_Angle            : Long_Float := 0.0;
      Right_Ascension       : Long_Float := 0.0;
      Declination           : Long_Float := 0.0;
      Elevation_Uncorrected : Long_Float := 0.0;
      Elevation             : Long_Float := 0.0;
      Zenith                : Long_Float := 0.0;
      Azimuth               : Long_Float := 0.0;
   end record;

   type Sun_Times is record
      Transit : Long_Float := 0.0;
      Sunrise : Long_Float := 0.0;
      Sunset  : Long_Float := 0.0;
   end record;

   type Components is record
      Ghi : Real := 0.0;
      Dni : Real := 0.0;
      Dhi : Real := 0.0;
   end record;

end Ricemath_Solar.Generic_Types;
