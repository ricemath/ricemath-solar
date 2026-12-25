with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Solar.Dual;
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
   package D is new Ricemath_Solar.Dual.Generic_Dual (Long_Float);
   use type D.Dual;
   use M;

   procedure Wrap (X : D.Dual; R, Dec : out D.Dual);
   --  R is X in [0,360); Dec is the signed distance to the nearest wrap.
   procedure Wrap (X : D.Dual; R, Dec : out D.Dual) is
      Kn    : constant Long_Float := Long_Float'Floor (X.V / 360.0 + 0.5);
      Dd    : constant D.Dual := X - D.Const (360.0 * Kn);
      Turns : constant Long_Float := (if Dd.V >= 0.0 then Kn else Kn - 1.0);
   begin
      R := X - D.Const (360.0 * Turns);
      Dec := Dd;
   end Wrap;

   function Spa_Topocentric
     (Right_Ascension, Declination, Radius_Vector, Apparent_Sidereal_Time :
        Measured;
      Where                                                               :
        Measured_Site;
      R                                                                   :
        Correlation := M.No_Correlation) return Measured_Topocentric
   is
      Sun    : constant Geocentric :=
        (Right_Ascension        => Right_Ascension.Value,
         Declination            => Declination.Value,
         Radius_Vector          => Radius_Vector.Value,
         Apparent_Sidereal_Time => Apparent_Sidereal_Time.Value,
         others                 => 0.0);
      Place  : constant Site :=
        (Latitude               => Where.Latitude.Value,
         Longitude              => Where.Longitude.Value,
         Elevation              => Where.Elevation.Value,
         Pressure               => Where.Pressure.Value,
         Temperature            => Where.Temperature.Value,
         Atmospheric_Refraction => Where.Atmospheric_Refraction.Value);
      E      : constant Error :=
        Check_Std_Dev
          ([Right_Ascension.Std_Dev,
            Declination.Std_Dev,
            Radius_Vector.Std_Dev,
            Apparent_Sidereal_Time.Std_Dev,
            Where.Latitude.Std_Dev,
            Where.Longitude.Std_Dev,
            Where.Elevation.Std_Dev,
            Where.Pressure.Std_Dev,
            Where.Temperature.Std_Dev,
            Where.Atmospheric_Refraction.Std_Dev])
        or Check_Correlation (R, 10);
      Pl     : constant Topocentric_Result := Spa_Topocentric (Sun, Place);
      V      : constant Real_Array :=
        [Right_Ascension.Value,
         Declination.Value,
         Radius_Vector.Value,
         Apparent_Sidereal_Time.Value,
         Where.Latitude.Value,
         Where.Longitude.Value,
         Where.Elevation.Value,
         Where.Pressure.Value,
         Where.Temperature.Value,
         Where.Atmospheric_Refraction.Value];
      S      : constant Real_Array :=
        [Right_Ascension.Std_Dev,
         Declination.Std_Dev,
         Radius_Vector.Std_Dev,
         Apparent_Sidereal_Time.Std_Dev,
         Where.Latitude.Std_Dev,
         Where.Longitude.Std_Dev,
         Where.Elevation.Std_Dev,
         Where.Pressure.Std_Dev,
         Where.Temperature.Std_Dev,
         Where.Atmospheric_Refraction.Std_Dev];
      Lo     : constant Real_Array :=
        [-Long_Float'Last,
         -90.0,
         0.0,
         -Long_Float'Last,
         -90.0,
         -180.0,
         -6_500_000.0,
         0.0,
         -273.0,
         -5.0];
      Hi     : constant Real_Array :=
        [Long_Float'Last,
         90.0,
         Long_Float'Last,
         Long_Float'Last,
         90.0,
         180.0,
         Long_Float'Last,
         5000.0,
         6000.0,
         5.0];
      Names  : constant String :=
        "right_ascension,declination,radius_vector,apparent_sidereal_time,"
        & "latitude,longitude,elevation,pressure,temperature,"
        & "atmospheric_refraction";
      function C (X : Long_Float) return D.Dual renames D.Const;
      function Var (I : Positive) return D.Dual
      is (D.Var (V (I), I));
      Alpha  : constant D.Dual := Var (1);
      Decl   : constant D.Dual := Var (2);
      Radius : constant D.Dual := Var (3);
      Nu     : constant D.Dual := Var (4);
      Lat    : constant D.Dual := Var (5);
      Lon    : constant D.Dual := Var (6);
      Elev   : constant D.Dual := Var (7);
      Pres   : constant D.Dual := Var (8);
      Temp   : constant D.Dual := Var (9);
      Refr   : constant D.Dual := Var (10);
      Ha, D7 : D.Dual;
      Az, D9 : D.Dual;
   begin
      if E.Kind /= No_Error then
         return (Ok => False, Failure => E);
      elsif not Pl.Ok then
         return (Ok => False, Failure => Pl.Failure);
      end if;
      Wrap (Nu + Lon - Alpha, Ha, D7);
      declare
         Xi        : constant D.Dual :=
           D.Rad (C (8.794) / (C (3600.0) * Radius));
         Phi       : constant D.Dual := D.Rad (Lat);
         U         : constant D.Dual :=
           D.Atan2 (D.Scale (D.Tan (Phi), 0.996_647_19), C (1.0));
         He        : constant D.Dual := D.Scale (Elev, 1.0 / 6_378_140.0);
         X         : constant D.Dual := D.Cos (U) + He * D.Cos (Phi);
         Y         : constant D.Dual :=
           D.Scale (D.Sin (U), 0.996_647_19) + He * D.Sin (Phi);
         H         : constant D.Dual := D.Rad (Ha);
         Dd        : constant D.Dual := D.Rad (Decl);
         Sx        : constant D.Dual := X * D.Sin (Xi);
         Den       : constant D.Dual := D.Cos (Dd) - Sx * D.Cos (H);
         Dalpha    : constant D.Dual := D.Atan2 (-Sx * D.Sin (H), Den);
         Dt        : constant D.Dual :=
           D.Atan2 ((D.Sin (Dd) - Y * D.Sin (Xi)) * D.Cos (Dalpha), Den);
         Da        : constant D.Dual := D.Deg (Dalpha);
         Topo      : constant D.Dual := Ha - Da;
         Ht        : constant D.Dual := D.Rad (Topo);
         E0        : constant D.Dual :=
           D.Deg
             (D.Arcsin
                (D.Sin (Phi)
                 * D.Sin (Dt)
                 + D.Cos (Phi) * D.Cos (Dt) * D.Cos (Ht)));
         D8        : constant D.Dual := E0 + C (0.266_67) + Refr;
         De        : constant D.Dual :=
           (if D8.V < 0.0
            then C (0.0)
            else
              D.Scale (Pres, 1.0 / 1010.0)
              * (C (283.0) / (C (273.0) + Temp))
              * (C (1.02)
                 / (C (60.0)
                    * D.Tan (D.Rad (E0 + C (10.3) / (E0 + C (5.11)))))));
         Elevation : constant D.Dual := E0 + De;
         Dq        : D.Dual;
         function Nearer (A, B : D.Dual) return D.Dual
         is (if abs A.V <= abs B.V then A else B);
         function Out_Of (Nominal : Long_Float; O : D.Dual) return Output;
         function Out_Of (Nominal : Long_Float; O : D.Dual) return Output is
            Gr : constant D.Grad := D.Gradient (O, 10);
            Gd : constant D.Grad := D.Gradient (Dq, 10);
            Ob : constant Output :=
              Build
                (V,
                 S,
                 Lo,
                 Hi,
                 [Gr (1),
                  Gr (2),
                  Gr (3),
                  Gr (4),
                  Gr (5),
                  Gr (6),
                  Gr (7),
                  Gr (8),
                  Gr (9),
                  Gr (10)],
                 Names,
                 Nominal,
                 R);
            Dv : constant Output :=
              Build
                (V,
                 S,
                 Lo,
                 Hi,
                 [Gd (1),
                  Gd (2),
                  Gd (3),
                  Gd (4),
                  Gd (5),
                  Gd (6),
                  Gd (7),
                  Gd (8),
                  Gd (9),
                  Gd (10)],
                 Names,
                 Dq.V,
                 R);
         begin
            return Seam_Note (Ob, 1, "hour_angle", Dq.V, Std_Dev (Dv));
         end Out_Of;
      begin
         Wrap
           (D.Deg
              (D.Atan2
                 (D.Sin (Ht),
                  D.Cos (Ht) * D.Sin (Phi) - D.Tan (Dt) * D.Cos (Phi)))
            + C (180.0),
            Az,
            D9);
         Dq := Nearer (Nearer (D7, D8), D9);
         return
           (Ok                    => True,
            Hour_Angle            => Out_Of (Pl.Value.Hour_Angle, Topo),
            Right_Ascension       =>
              Out_Of (Pl.Value.Right_Ascension, Alpha + Da),
            Declination           => Out_Of (Pl.Value.Declination, D.Deg (Dt)),
            Elevation_Uncorrected =>
              Out_Of (Pl.Value.Elevation_Uncorrected, E0),
            Elevation             => Out_Of (Pl.Value.Elevation, Elevation),
            Zenith                =>
              Out_Of (Pl.Value.Zenith, C (90.0) - Elevation),
            Azimuth               => Out_Of (Pl.Value.Azimuth, Az));
      end;
   end Spa_Topocentric;
end Ricemath_Solar.Spa_Topocentric;
