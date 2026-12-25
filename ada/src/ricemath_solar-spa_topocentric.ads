--  Topocentric solar position by the solar position algorithm. All values
--  are Long_Float (Rust f64). Angles are degrees, elevation is metres,
--  pressure is millibar and temperature is degrees Celsius.

with Ricemath_Solar.Uncertain;

package Ricemath_Solar.Spa_Topocentric
  with SPARK_Mode => Off --  Float arithmetic and error strings.
is
   use Long_Float_Types;

   type Topocentric_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Topocentric;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  A position or an error.

   function Spa_Topocentric
     (Sun : Geocentric; Where : Site) return Topocentric_Result;
   --  Parallax and refraction correction of a geocentric position for the
   --  site: hour angle, right ascension, declination, elevation without
   --  and with refraction, zenith (90 - elevation) and azimuth (from
   --  north, in [0,360)). Invalid_Input, in this order: "right_ascension"
   --  nonfinite; "declination" outside [-90,90]; "radius_vector" <= 0;
   --  "apparent_sidereal_time" nonfinite; "latitude" outside [-90,90];
   --  "longitude" outside [-180,180]; "elevation" below -6500000;
   --  "pressure" outside (0,5000]; "temperature" outside [-273,6000];
   --  "atmospheric_refraction" outside [-5,5]. No_Value: a nonfinite field.

   --  Measured overload of Spa_Topocentric: Measured geocentric inputs and
   --  site, an optional Correlation over the ten inputs in the order right
   --  ascension, declination, radius vector, apparent sidereal time,
   --  latitude, longitude, elevation, pressure, temperature, refraction.
   --  The wrap of the hour angle, the switch of the refraction and the wrap
   --  of the azimuth are corners: a nominal point within two standard
   --  deviations of one gives the field with a near_limit note.
   package M is new Ricemath_Solar.Uncertain.Generic_Measured (Long_Float);
   subtype Measured is M.Measured;
   subtype Correlation is M.Correlation;

   type Measured_Site is record
      Latitude               : Measured;
      Longitude              : Measured;
      Elevation              : Measured;
      Pressure               : Measured;
      Temperature            : Measured;
      Atmospheric_Refraction : Measured;
   end record;

   type Measured_Topocentric (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Hour_Angle            : M.Output;
            Right_Ascension       : M.Output;
            Declination           : M.Output;
            Elevation_Uncorrected : M.Output;
            Elevation             : M.Output;
            Zenith                : M.Output;
            Azimuth               : M.Output;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Spa_Topocentric
     (Right_Ascension, Declination, Radius_Vector, Apparent_Sidereal_Time :
        Measured;
      Where                                                               :
        Measured_Site;
      R                                                                   :
        Correlation := M.No_Correlation) return Measured_Topocentric;
end Ricemath_Solar.Spa_Topocentric;
