with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Solar.Dual;
with Ricemath_Solar.Spa_Geocentric;

package body Ricemath_Solar.Position
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   Pi64    : constant Long_Float := 3.141592653589793;
   No_Val  : constant String := "the result is not a finite value of the type";
   Deg_Rad : constant Long_Float := Pi64 / 180.0;
   Rad_Deg : constant Long_Float := 180.0 / Pi64;
   package Wide is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   function Signed_Angle (A : Long_Float) return Long_Float
   is (A - 360.0 * Long_Float'Floor ((A + 180.0) / 360.0));

   --  Quadratic interpolation of the SPA between three days.
   function Interpolate (Prev, Cur, Next, N : Long_Float) return Long_Float;
   function Interpolate (Prev, Cur, Next, N : Long_Float) return Long_Float is
      A : constant Long_Float := Signed_Angle (Cur - Prev);
      B : constant Long_Float := Signed_Angle (Next - Cur);
   begin
      return Cur + N * (A + B + N * (B - A)) / 2.0;
   end Interpolate;

   function Solar_Position
     (Jd, Delta_T : Long_Float; Where : Site)
      return Spa_Topocentric.Topocentric_Result
   is
      G : constant Spa_Geocentric.Geocentric_Result :=
        Spa_Geocentric.Spa_Geocentric (Jd, Delta_T);
   begin
      if not G.Ok then
         return (False, G.Failure);
      end if;
      declare
         T : constant Spa_Topocentric.Topocentric_Result :=
           Spa_Topocentric.Spa_Topocentric (G.Value, Where);
      begin
         if not T.Ok then
            return T;
         end if;
         if not (Finite (T.Value.Hour_Angle)
                 and then Finite (T.Value.Right_Ascension)
                 and then Finite (T.Value.Declination)
                 and then Finite (T.Value.Elevation_Uncorrected)
                 and then Finite (T.Value.Elevation)
                 and then Finite (T.Value.Zenith)
                 and then Finite (T.Value.Azimuth))
         then
            return (False, No_Value_Error (No_Val));
         end if;
         return T;
      end;
   end Solar_Position;

   function Solar_Position
     (Jd, Delta_T : Topo.Measured;
      Where       : Topo.Measured_Site;
      R           : Topo.Correlation := Topo.M.No_Correlation)
      return Topo.Measured_Topocentric
   is
      package Geo renames Ricemath_Solar.Spa_Geocentric;
      use type Topo.M.Note_Kind;
      use type Geo.M.Note_Kind;
      V     : constant Topo.M.Real_Array :=
        [Jd.Value,
         Delta_T.Value,
         Where.Latitude.Value,
         Where.Longitude.Value,
         Where.Elevation.Value,
         Where.Pressure.Value,
         Where.Temperature.Value,
         Where.Atmospheric_Refraction.Value];
      S     : constant Topo.M.Real_Array :=
        [Jd.Std_Dev,
         Delta_T.Std_Dev,
         Where.Latitude.Std_Dev,
         Where.Longitude.Std_Dev,
         Where.Elevation.Std_Dev,
         Where.Pressure.Std_Dev,
         Where.Temperature.Std_Dev,
         Where.Atmospheric_Refraction.Std_Dev];
      Lo    : constant Topo.M.Real_Array :=
        [990_557.5, -8000.0, -90.0, -180.0, -6_500_000.0, 0.0, -273.0, -5.0];
      Hi    : constant Topo.M.Real_Array :=
        [3_912_880.5,
         8000.0,
         90.0,
         180.0,
         Long_Float'Last,
         5000.0,
         6000.0,
         5.0];
      Names : constant String :=
        "jd,delta_t,latitude,longitude,elevation,pressure,temperature,"
        & "atmospheric_refraction";
      E     : constant Error :=
        Topo.M.Check_Std_Dev (S) or Topo.M.Check_Correlation (R, 8);
      G     : constant Geo.Measured_Geocentric :=
        Geo.Spa_Geocentric
          ((Jd.Value, Jd.Std_Dev), (Delta_T.Value, Delta_T.Std_Dev));
   begin
      if E.Kind /= No_Error then
         return (Ok => False, Failure => E);
      elsif not G.Ok then
         return (Ok => False, Failure => G.Failure);
      end if;
      declare
         use Topo.M;
         function Sd (O : Geo.M.Output) return Long_Float
         is (Geo.M.Std_Dev (O));
         function Mk (O : Geo.M.Output) return Topo.Measured
         is ((Geo.M.Value (O), Sd (O)));
         T       : constant Topo.Measured_Topocentric :=
           Topo.Spa_Topocentric
             (Mk (G.Right_Ascension),
              Mk (G.Declination),
              Mk (G.Radius_Vector),
              Mk (G.Apparent_Sidereal_Time),
              Where);
         Geo_Out : constant array (1 .. 4) of Geo.M.Output :=
           [G.Right_Ascension,
            G.Declination,
            G.Radius_Vector,
            G.Apparent_Sidereal_Time];
         Geo_Seam : Boolean := False;

         function Chain (O : Output) return Output;
         function Chain (O : Output) return Output is
            Gr : Real_Array (1 .. 8) := [others => 0.0];
            N  : constant Note := Note_Of (O);
            B  : Output;
         begin
            for J in 1 .. 2 loop
               for K in 1 .. 4 loop
                  Gr (J) :=
                    Gr (J) + Gradient (O, K) * Geo.M.Gradient (Geo_Out (K), J);
               end loop;
            end loop;
            for J in 3 .. 8 loop
               Gr (J) := Gradient (O, J + 2);
            end loop;
            B := Build (V, S, Lo, Hi, Gr, Names, Value (O), R);
            if N.Kind = Near_Limit or else Geo_Seam then
               B :=
                 Seam_Note
                   (B,
                    (if Geo_Seam and then N.Kind /= Near_Limit
                     then 1
                     else Positive'Max (N.Input, 1)),
                    (if Geo_Seam and then N.Kind /= Near_Limit
                     then "jd"
                     else Texts.To_String (N.Name)),
                    0.0,
                    1.0);
            end if;
            return B;
         end Chain;
      begin
         if not T.Ok then
            return (Ok => False, Failure => T.Failure);
         end if;
         for O of Geo_Out loop
            if Geo.M.Note_Of (O).Kind = Geo.M.Near_Limit then
               Geo_Seam := True;
            end if;
         end loop;
         return
           (Ok                    => True,
            Hour_Angle            => Chain (T.Hour_Angle),
            Right_Ascension       => Chain (T.Right_Ascension),
            Declination           => Chain (T.Declination),
            Elevation_Uncorrected => Chain (T.Elevation_Uncorrected),
            Elevation             => Chain (T.Elevation),
            Zenith                => Chain (T.Zenith),
            Azimuth               => Chain (T.Azimuth));
      end;
   end Solar_Position;

   function Sun_Rise_Transit_Set
     (Jd_0h_Ut, Delta_T : Long_Float; Where : Site) return Sun_Times_Result
   is
      Horizon : constant Long_Float := -0.8333;
      E       : constant Error :=
        Check_Range ("jd_0h_ut", Jd_0h_Ut, 990_557.5, 3_912_880.5);
   begin
      if E.Kind /= No_Error then
         return (False, E);
      elsif Jd_0h_Ut - Long_Float'Floor (Jd_0h_Ut) /= 0.5 then
         return
           (False,
            Invalid
              ("jd_0h_ut", "must be midnight UT (Julian day ending in .5)"));
      end if;
      declare
         Mid : constant Spa_Geocentric.Geocentric_Result :=
           Spa_Geocentric.Spa_Geocentric (Jd_0h_Ut, Delta_T);
      begin
         if not Mid.Ok then
            return (False, Mid.Failure);
         end if;
         declare
            Topo : constant Spa_Topocentric.Topocentric_Result :=
              Spa_Topocentric.Spa_Topocentric (Mid.Value, Where);
            Prev : constant Spa_Geocentric.Geocentric_Result :=
              Spa_Geocentric.Spa_Geocentric (Jd_0h_Ut - 1.0, 0.0);
            Cur  : constant Spa_Geocentric.Geocentric_Result :=
              Spa_Geocentric.Spa_Geocentric (Jd_0h_Ut, 0.0);
            Nxt  : constant Spa_Geocentric.Geocentric_Result :=
              Spa_Geocentric.Spa_Geocentric (Jd_0h_Ut + 1.0, 0.0);
         begin
            if not Topo.Ok then
               return (False, Topo.Failure);
            elsif not Prev.Ok then
               return (False, Prev.Failure);
            elsif not Cur.Ok then
               return (False, Cur.Failure);
            elsif not Nxt.Ok then
               return (False, Nxt.Failure);
            end if;
            declare
               P      : constant Geocentric := Prev.Value;
               C      : constant Geocentric := Cur.Value;
               X      : constant Geocentric := Nxt.Value;
               Phi    : constant Long_Float := Where.Latitude * Deg_Rad;
               Delta0 : constant Long_Float := C.Declination * Deg_Rad;
               Arg    : constant Long_Float :=
                 (Wide.Sin (Horizon * Deg_Rad)
                  - Wide.Sin (Phi) * Wide.Sin (Delta0))
                 / (Wide.Cos (Phi) * Wide.Cos (Delta0));
               Events : array (1 .. 3) of Long_Float;
               H0, M0 : Long_Float;
            begin
               if abs (Arg) >= 1.0 then
                  return
                    (False,
                     No_Value_Error
                       ("no sunrise and sunset crossing on this day"));
               elsif Arg /= Arg then
                  return (False, No_Value_Error (No_Val));
               end if;
               H0 := Wide.Arccos (Arg) * Rad_Deg;
               M0 :=
                 (C.Right_Ascension
                  - Where.Longitude
                  - Mid.Value.Apparent_Sidereal_Time)
                 / 360.0;
               Events (1) := M0;
               Events (2) := M0 - H0 / 360.0;
               Events (3) := M0 + H0 / 360.0;
               for I in Events'Range loop
                  Events (I) := Events (I) - Long_Float'Floor (Events (I));
               end loop;
               for I in Events'Range loop
                  declare
                     M     : Long_Float renames Events (I);
                     Nu    : constant Long_Float :=
                       Mid.Value.Apparent_Sidereal_Time + 360.985_647 * M;
                     N     : constant Long_Float := M + Delta_T / 86_400.0;
                     Alpha : constant Long_Float :=
                       Interpolate
                         (P.Right_Ascension,
                          C.Right_Ascension,
                          X.Right_Ascension,
                          N);
                     D     : constant Long_Float :=
                       Interpolate
                         (P.Declination, C.Declination, X.Declination, N)
                       * Deg_Rad;
                     H     : constant Long_Float :=
                       Signed_Angle (Nu + Where.Longitude - Alpha);
                     S     : Long_Float;
                  begin
                     if I = 1 then
                        M := M + (-H / 360.0);
                     else
                        S :=
                          Wide.Sin (Phi)
                          * Wide.Sin (D)
                          + Wide.Cos (Phi)
                            * Wide.Cos (D)
                            * Wide.Cos (H * Deg_Rad);
                        if not (abs S <= 1.0) then
                           return (False, No_Value_Error (No_Val));
                        end if;
                        M :=
                          M
                          + ((Wide.Arcsin (S) * Rad_Deg - Horizon)
                             / (360.0
                                * Wide.Cos (D)
                                * Wide.Cos (Phi)
                                * Wide.Sin (H * Deg_Rad)));
                     end if;
                  end;
               end loop;
               if not (Finite (Events (1))
                       and then Finite (Events (2))
                       and then Finite (Events (3)))
               then
                  return (False, No_Value_Error (No_Val));
               end if;
               return (True, (Events (1), Events (2), Events (3)));
            end;
         end;
      end;
   end Sun_Rise_Transit_Set;

   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use Types;
      function C (V : Long_Float) return Real
      is (Real (V));
      Pi_R    : constant Real := C (Pi64);
      Deg_Rad : constant Real := Pi_R / 180.0;
      Rad_Deg : constant Real := 180.0 / Pi_R;
      function Radians (V : Real) return Real
      is (V * Deg_Rad);
      function Degrees (V : Real) return Real
      is (V * Rad_Deg);
      function "or" (Left, Right : Error) return Error
      is (if Left.Kind /= No_Error then Left else Right);
      function Check (Name : String; V, Lo, Hi : Real) return Error
      renames Types.Check_Range;
      function Clamp (V, Lo, Hi : Real) return Real
      is (if V > Hi then Hi elsif V < Lo then Lo else V);
      function Atan2 (Y, X : Real) return Real;
      function Atan2 (Y, X : Real) return Real is
         --  Rust atan2 accepts (0, 0); the Ada Arctan raises on it.
      begin
         if Y = 0.0 and then X = 0.0 then
            return
              (if Real'Copy_Sign (1.0, X) > 0.0
               then Y
               else Real'Copy_Sign (Pi_R, Y));
         end if;
         return Math.Arctan (Y, X);
      end Atan2;

      function Hour_Angle
        (Hours_Ut, Longitude, Equation_Of_Time : Real) return Result
      is
         E : constant Error :=
           Check ("hours_ut", Hours_Ut, 0.0, 24.0)
           or Check ("longitude", Longitude, -180.0, 180.0)
           or Check ("equation_of_time", Equation_Of_Time, -30.0, 30.0);
         A : Real;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         A := 15.0 * (Hours_Ut - 12.0) + Longitude + Equation_Of_Time / 4.0;
         return (True, A - 360.0 * Real'Floor ((A + 180.0) / 360.0));
      end Hour_Angle;

      function Analytic_Sun_Position
        (Latitude, Declination, Hour_Angle : Real) return Pair_Result
      is
         E                         : constant Error :=
           Check ("latitude", Latitude, -90.0, 90.0)
           or Check ("declination", Declination, -24.0, 24.0)
           or Check ("hour_angle", Hour_Angle, -180.0, 180.0);
         P, D, H, Cosine, South, A : Real;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         P := Radians (Latitude);
         D := Radians (Declination);
         H := Radians (Hour_Angle);
         Cosine :=
           Math.Sin (P)
           * Math.Sin (D)
           + Math.Cos (P) * Math.Cos (D) * Math.Cos (H);
         South := Math.Cos (H) * Math.Sin (P) - Math.Tan (D) * Math.Cos (P);
         A := Degrees (Atan2 (Math.Sin (H), South)) + 180.0;
         return
           (True,
            (Zenith  => Degrees (Math.Arccos (Clamp (Cosine, -1.0, 1.0))),
             Azimuth => A - 360.0 * Real'Floor (A / 360.0)));
      end Analytic_Sun_Position;

      function Sunset_Hour_Angle (Latitude, Declination : Real) return Result
      is
         E    : constant Error :=
           Check ("latitude", Latitude, -90.0, 90.0)
           or Check ("declination", Declination, -24.0, 24.0);
         P, D : Real;
         A, B : Real;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         P := Radians (Latitude);
         D := Radians (Declination);
         A := Math.Sin (P) * Math.Sin (D);
         B := Math.Cos (P) * Math.Cos (D);
         if A >= B then
            return (True, 180.0);
         elsif -A >= B then
            return (True, 0.0);
         end if;
         return (True, Degrees (Math.Arccos (Clamp (-A / B, -1.0, 1.0))));
      end Sunset_Hour_Angle;

      function Daily_Extraterrestrial_Horizontal
        (Latitude, Declination, Dni_Extra : Real) return Result
      is
         E                 : constant Error :=
           Check ("latitude", Latitude, -90.0, 90.0)
           or Check ("declination", Declination, -24.0, 24.0)
           or Check ("dni_extra", Dni_Extra, 0.0, Real'Last);
         P, D, W, Integral : Real;
         Ws                : Result;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         P := Radians (Latitude);
         D := Radians (Declination);
         Ws := Sunset_Hour_Angle (Latitude, Declination);
         W := Radians (Ws.Value);
         Integral :=
           Math.Cos (P)
           * Math.Cos (D)
           * Math.Sin (W)
           + W * Math.Sin (P) * Math.Sin (D);
         if not (Integral > 0.0) then
            Integral := 0.0;
         end if;
         return Value (Dni_Extra * (24.0 / Pi_R * Integral));
      end Daily_Extraterrestrial_Horizontal;
      package D is new Ricemath_Solar.Dual.Generic_Dual (Real);
      use M;
      use type D.Dual;

      No_Hi : constant Real := Real'Last;

      function Input_Error (S : Real_Array; R : Correlation) return Error
      is (Check_Std_Dev (S) or Check_Correlation (R, S'Length));

      function Out_Of
        (Nominal : Real;
         Out_D   : D.Dual;
         V, S    : Real_Array;
         Lo, Hi  : Real_Array;
         Names   : String;
         Dec     : D.Dual;
         Seam_In : Positive;
         Seam_Nm : String;
         R       : Correlation) return Output;
      --  The output of one value: gradient from Out_D, seam note from Dec.

      function Out_Of
        (Nominal : Real;
         Out_D   : D.Dual;
         V, S    : Real_Array;
         Lo, Hi  : Real_Array;
         Names   : String;
         Dec     : D.Dual;
         Seam_In : Positive;
         Seam_Nm : String;
         R       : Correlation) return Output
      is
         Gr : constant D.Grad := D.Gradient (Out_D, V'Length);
         Dr : constant D.Grad := D.Gradient (Dec, V'Length);
         G  : constant Real_Array (1 .. V'Length) :=
           Real_Array (Gr (1 .. V'Length));
         Dg : constant Real_Array (1 .. V'Length) :=
           Real_Array (Dr (1 .. V'Length));
         O  : constant Output := Build (V, S, Lo, Hi, G, Names, Nominal, R);
         Dv : constant Output := Build (V, S, Lo, Hi, Dg, Names, Dec.V, R);
      begin
         return Seam_Note (O, Seam_In, Seam_Nm, Dec.V, Std_Dev (Dv));
      end Out_Of;

      function Finish
        (Plain   : Result;
         Out_D   : D.Dual;
         V, S    : Real_Array;
         Lo, Hi  : Real_Array;
         Names   : String;
         Dec     : D.Dual;
         Seam_In : Positive;
         Seam_Nm : String;
         R       : Correlation) return Measured_Result;

      function Finish
        (Plain   : Result;
         Out_D   : D.Dual;
         V, S    : Real_Array;
         Lo, Hi  : Real_Array;
         Names   : String;
         Dec     : D.Dual;
         Seam_In : Positive;
         Seam_Nm : String;
         R       : Correlation) return Measured_Result
      is
         E : constant Error := Input_Error (S, R);
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         return
           (Ok        => True,
            Out_Value =>
              Out_Of
                (Plain.Value,
                 Out_D,
                 V,
                 S,
                 Lo,
                 Hi,
                 Names,
                 Dec,
                 Seam_In,
                 Seam_Nm,
                 R));
      end Finish;

      function Hour_Angle
        (Hours_Ut, Longitude, Equation_Of_Time : Measured;
         R                                     : Correlation := No_Correlation)
         return Measured_Result
      is
         A  : constant D.Dual :=
           D.Scale (D.Var (Hours_Ut.Value, 1) - D.Const (12.0), 15.0)
           + D.Var (Longitude.Value, 2)
           + D.Scale (D.Var (Equation_Of_Time.Value, 3), 0.25);
         K  : constant Real := Real'Floor ((A.V + 180.0) / 360.0);
         Od : constant D.Dual := A - D.Const (360.0 * K);
      begin
         return
           Finish
             (Hour_Angle
                (Hours_Ut.Value, Longitude.Value, Equation_Of_Time.Value),
              Od,
              [Hours_Ut.Value, Longitude.Value, Equation_Of_Time.Value],
              [Hours_Ut.Std_Dev, Longitude.Std_Dev, Equation_Of_Time.Std_Dev],
              [0.0, -180.0, -30.0],
              [24.0, 180.0, 30.0],
              "hours_ut,longitude,equation_of_time",
              (if Od.V >= 0.0
               then Od - D.Const (180.0)
               else Od + D.Const (180.0)),
              1,
              "hours_ut",
              R);
      end Hour_Angle;

      function Analytic_Sun_Position
        (Latitude, Declination, Hour_Angle : Measured;
         R                                 : Correlation := No_Correlation)
         return Measured_Pair
      is
         E     : constant Error :=
           Check_Std_Dev
             ([Latitude.Std_Dev, Declination.Std_Dev, Hour_Angle.Std_Dev])
           or Check_Correlation (R, 3);
         Pl    : constant Pair_Result :=
           Analytic_Sun_Position
             (Latitude.Value, Declination.Value, Hour_Angle.Value);
         P     : constant D.Dual := D.Rad (D.Var (Latitude.Value, 1));
         Dc    : constant D.Dual := D.Rad (D.Var (Declination.Value, 2));
         H     : constant D.Dual := D.Rad (D.Var (Hour_Angle.Value, 3));
         Raw   : constant D.Dual :=
           D.Sin (P) * D.Sin (Dc) + D.Cos (P) * D.Cos (Dc) * D.Cos (H);
         Cl    : constant D.Dual :=
           (if Raw.V > 1.0
            then D.Const (1.0)
            elsif Raw.V < -1.0
            then D.Const (-1.0)
            else Raw);
         South : constant D.Dual :=
           D.Cos (H) * D.Sin (P) - D.Tan (Dc) * D.Cos (P);
         Az    : constant D.Dual :=
           D.Deg (D.Atan2 (D.Sin (H), South)) + D.Const (180.0);
         Wrap  : constant Real := Real'Floor (Az.V / 360.0);
         Azw   : constant D.Dual := Az - D.Const (360.0 * Wrap);
         V     : constant Real_Array :=
           [Latitude.Value, Declination.Value, Hour_Angle.Value];
         S     : constant Real_Array :=
           [Latitude.Std_Dev, Declination.Std_Dev, Hour_Angle.Std_Dev];
         Lo    : constant Real_Array := [-90.0, -24.0, -180.0];
         Hi    : constant Real_Array := [90.0, 24.0, 180.0];
         Names : constant String := "latitude,declination,hour_angle";
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Pl.Ok then
            return (Ok => False, Failure => Pl.Failure);
         end if;
         return
           (Ok      => True,
            Zenith  =>
              Out_Of
                (Pl.Value.Zenith,
                 D.Deg (D.Arccos (Cl)),
                 V,
                 S,
                 Lo,
                 Hi,
                 Names,
                 (if Raw.V >= 0.0
                  then Raw - D.Const (1.0)
                  else -Raw - D.Const (1.0)),
                 1,
                 "latitude",
                 R),
            Azimuth =>
              Out_Of
                (Pl.Value.Azimuth,
                 Azw,
                 V,
                 S,
                 Lo,
                 Hi,
                 Names,
                 (if Azw.V < 180.0 then Azw else Azw - D.Const (360.0)),
                 3,
                 "hour_angle",
                 R));
      end Analytic_Sun_Position;

      function Sunset_Hour_Angle
        (Latitude, Declination : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         P     : constant D.Dual := D.Rad (D.Var (Latitude.Value, 1));
         Dc    : constant D.Dual := D.Rad (D.Var (Declination.Value, 2));
         A     : constant D.Dual := D.Sin (P) * D.Sin (Dc);
         B     : constant D.Dual := D.Cos (P) * D.Cos (Dc);
         Day   : constant D.Dual := B - A;
         Night : constant D.Dual := B + A;
         W     : constant D.Dual :=
           (if A.V >= B.V
            then D.Const (180.0)
            elsif -A.V >= B.V
            then D.Const (0.0)
            else D.Deg (D.Arccos (-A / B)));
      begin
         --  Polar day and polar night start where Day or Night is 0: the
         --  nearer one is the deciding quantity.
         return
           Finish
             (Sunset_Hour_Angle (Latitude.Value, Declination.Value),
              W,
              [Latitude.Value, Declination.Value],
              [Latitude.Std_Dev, Declination.Std_Dev],
              [-90.0, -24.0],
              [90.0, 24.0],
              "latitude,declination",
              (if abs Day.V <= abs Night.V then Day else Night),
              2,
              "declination",
              R);
      end Sunset_Hour_Angle;

      function Daily_Extraterrestrial_Horizontal
        (Latitude, Declination, Dni_Extra : Measured;
         R                                : Correlation := No_Correlation)
         return Measured_Result
      is
         P  : constant D.Dual := D.Rad (D.Var (Latitude.Value, 1));
         Dc : constant D.Dual := D.Rad (D.Var (Declination.Value, 2));
         A  : constant D.Dual := D.Sin (P) * D.Sin (Dc);
         B  : constant D.Dual := D.Cos (P) * D.Cos (Dc);
         W  : constant D.Dual :=
           (if A.V >= B.V
            then D.Const (Pi_R)
            elsif -A.V >= B.V
            then D.Const (0.0)
            else D.Arccos (-A / B));
         I0 : constant D.Dual := B * D.Sin (W) + W * A;
         Ig : constant D.Dual := (if I0.V > 0.0 then I0 else D.Const (0.0));
      begin
         return
           Finish
             (Daily_Extraterrestrial_Horizontal
                (Latitude.Value, Declination.Value, Dni_Extra.Value),
              D.Var (Dni_Extra.Value, 3) * D.Scale (Ig, 24.0 / Pi_R),
              [Latitude.Value, Declination.Value, Dni_Extra.Value],
              [Latitude.Std_Dev, Declination.Std_Dev, Dni_Extra.Std_Dev],
              [-90.0, -24.0, 0.0],
              [90.0, 24.0, No_Hi],
              "latitude,declination,dni_extra",
              (if A.V >= 0.0 then A - B else -A - B),
              1,
              "latitude",
              R);
      end Daily_Extraterrestrial_Horizontal;
   end Generic_Models;
end Ricemath_Solar.Position;
