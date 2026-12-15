--  Topocentric solar position by the solar position algorithm. All values
--  are Long_Float (Rust f64). Angles are degrees, elevation is metres,
--  pressure is millibar and temperature is degrees Celsius.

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
end Ricemath_Solar.Spa_Topocentric;
