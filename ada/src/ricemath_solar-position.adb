with Ada.Numerics.Generic_Elementary_Functions;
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
   end Generic_Models;
end Ricemath_Solar.Position;
