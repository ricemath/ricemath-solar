with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Solar.Spa_Geocentric;

package body Ricemath_Solar.Spa_Topocentric
  with SPARK_Mode => Off --  Float arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   package Math renames Ada.Numerics.Long_Elementary_Functions;
   Rad : constant Long_Float := 0.017453292519943295;
   Deg : constant Long_Float := 57.29577951308232;

   type Fields is array (Positive range <>) of Long_Float;

   function Atan2 (Y, X : Long_Float) return Long_Float
   is (if Y = 0.0 and then X = 0.0 then 0.0 else Math.Arctan (Y, X));
   --  Rust gives 0 for (0, 0); Ada raises an exception.

   function Spa_Topocentric
     (Sun : Geocentric; Where : Site) return Topocentric_Result
   is
      E : constant Error :=
        Check_Finite ("right_ascension", Sun.Right_Ascension)
        or Check_Range ("declination", Sun.Declination, -90.0, 90.0)
        or Positive_Value ("radius_vector", Sun.Radius_Vector)
        or Check_Finite ("apparent_sidereal_time", Sun.Apparent_Sidereal_Time)
        or Check_Range ("latitude", Where.Latitude, -90.0, 90.0)
        or Check_Range ("longitude", Where.Longitude, -180.0, 180.0)
        or Check_Range
             ("elevation", Where.Elevation, -6_500_000.0, Long_Float'Last)
        or Positive_Value ("pressure", Where.Pressure)
        or Check_Range ("pressure", Where.Pressure, 0.0, 5000.0)
        or Check_Range ("temperature", Where.Temperature, -273.0, 6000.0)
        or Check_Range
             ("atmospheric_refraction",
              Where.Atmospheric_Refraction,
              -5.0,
              5.0);
   begin
      if E.Kind /= No_Error then
         return (False, E);
      end if;
      declare
         use Spa_Geocentric;
         H0        : constant Long_Float :=
           Limit
             (Sun.Apparent_Sidereal_Time
              + Where.Longitude
              - Sun.Right_Ascension);
         Xi        : constant Long_Float :=
           (8.794 / (3600.0 * Sun.Radius_Vector)) * Rad;
         Phi       : constant Long_Float := Where.Latitude * Rad;
         U         : constant Long_Float :=
           Math.Arctan (0.996_647_19 * Math.Tan (Phi));
         He        : constant Long_Float := Where.Elevation / 6_378_140.0;
         X         : constant Long_Float := Math.Cos (U) + He * Math.Cos (Phi);
         Y         : constant Long_Float :=
           0.996_647_19 * Math.Sin (U) + He * Math.Sin (Phi);
         H         : constant Long_Float := H0 * Rad;
         D         : constant Long_Float := Sun.Declination * Rad;
         Sx        : constant Long_Float := X * Math.Sin (Xi);
         Den       : constant Long_Float := Math.Cos (D) - Sx * Math.Cos (H);
         Dalpha    : constant Long_Float := Atan2 (-Sx * Math.Sin (H), Den);
         Dt        : constant Long_Float :=
           Atan2 ((Math.Sin (D) - Y * Math.Sin (Xi)) * Math.Cos (Dalpha), Den);
         Da        : constant Long_Float := Dalpha * Deg;
         Ht0       : constant Long_Float := H0 - Da;
         Ht        : constant Long_Float := Ht0 * Rad;
         E0        : constant Long_Float :=
           Math.Arcsin
             (Math.Sin (Phi)
              * Math.Sin (Dt)
              + Math.Cos (Phi) * Math.Cos (Dt) * Math.Cos (Ht))
           * Deg;
         De        : constant Long_Float :=
           (if E0 < -(0.266_67 + Where.Atmospheric_Refraction)
            then 0.0
            else
              (Where.Pressure / 1010.0)
              * (283.0 / (273.0 + Where.Temperature))
              * (1.02 / (60.0 * Math.Tan ((E0 + 10.3 / (E0 + 5.11)) * Rad))));
         Elevation : constant Long_Float := E0 + De;
         Azimuth   : constant Long_Float :=
           Limit
             (Atan2
                (Math.Sin (Ht),
                 Math.Cos (Ht)
                 * Math.Sin (Phi)
                 - Math.Tan (Dt) * Math.Cos (Phi))
              * Deg
              + 180.0);
         R         : constant Topocentric :=
           (Hour_Angle            => Ht0,
            Right_Ascension       => Sun.Right_Ascension + Da,
            Declination           => Dt * Deg,
            Elevation_Uncorrected => E0,
            Elevation             => Elevation,
            Zenith                => 90.0 - Elevation,
            Azimuth               => Azimuth);
      begin
         for V of
           Fields'
             ([R.Hour_Angle,
               R.Right_Ascension,
               R.Declination,
               R.Elevation_Uncorrected,
               R.Elevation,
               R.Zenith,
               R.Azimuth])
         loop
            if not (V >= -Long_Float'Last and then V <= Long_Float'Last) then
               return
                 (False,
                  No_Value_Error
                    ("the result is not a finite value of the type"));
            end if;
         end loop;
         return (True, R);
      end;
   end Spa_Topocentric;
end Ricemath_Solar.Spa_Topocentric;
