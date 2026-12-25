with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Solar.Dual;

package body Ricemath_Solar.Geometry
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package Wide is new
        Ada.Numerics.Generic_Elementary_Functions (Long_Float);
      use Types;
      function C (V : Long_Float) return Real
      is (Real (V));
      Pi64    : constant Long_Float := 3.141592653589793;
      Pi_R    : constant Real := C (Pi64);
      Deg_Rad : constant Real := Pi_R / 180.0;
      Rad_Deg : constant Real := 180.0 / Pi_R;
      No_Val  : constant String :=
        "the result is not a finite value of the type";
      function Radians (V : Real) return Real
      is (V * Deg_Rad);
      function Degrees (V : Real) return Real
      is (V * Rad_Deg);
      function Check (Name : String; V, Lo, Hi : Real) return Error
      renames Types.Check_Range;
      function Half_Open (Name : String; V, Lo, Hi : Real) return Error
      is (if Finite (V) and then V >= Lo and then V < Hi
          then Clear
          else
            Invalid
              (Name, "must be finite and in its stated half-open interval"));
      function Fail (E : Error) return Result
      is (False, E);
      function No_Val_Error (Reason : String) return Result
      is (False, No_Value_Error (Reason));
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
      function Clamp (V, Lo, Hi : Real) return Real
      is (if V > Hi then Hi elsif V < Lo then Lo else V);
      function Cos_Angle_Of_Incidence
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real)
         return Result
      is
         E          : constant Error :=
           Check ("surface_tilt", Surface_Tilt, 0.0, 180.0)
           or Check ("surface_azimuth", Surface_Azimuth, -360.0, 360.0)
           or Check ("solar_zenith", Solar_Zenith, 0.0, 180.0)
           or Check ("solar_azimuth", Solar_Azimuth, -360.0, 360.0);
         B, Z, D, V : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         B := Radians (Surface_Tilt);
         Z := Radians (Solar_Zenith);
         D := Radians (Solar_Azimuth - Surface_Azimuth);
         V :=
           Math.Cos (B)
           * Math.Cos (Z)
           + Math.Sin (B) * Math.Sin (Z) * Math.Cos (D);
         return (True, Clamp (V, -1.0, 1.0));
      end Cos_Angle_Of_Incidence;
      function Relative_Air_Mass (Zenith : Real) return Result is
         E    : constant Error := Check ("zenith", Zenith, 0.0, 180.0);
         Z    : constant Long_Float := Long_Float (Zenith);
         Tail : Long_Float;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Zenith > 90.0 then
            return No_Val_Error ("the zenith angle is above 90 degrees");
         end if;
         --  The published coefficients are evaluated in Long_Float.
         Tail := Wide."**" (96.07995 - Z, -1.6364);
         return
           Value (C (1.0 / (Wide.Cos (Z * (Pi64 / 180.0)) + 0.50572 * Tail)));
      end Relative_Air_Mass;
      function Absolute_Air_Mass
        (Relative_Air_Mass, Pressure : Real) return Result
      is
         E : constant Error :=
           Positive_Value ("relative_air_mass", Relative_Air_Mass)
           or Positive_Value ("pressure", Pressure);
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         return Value (Relative_Air_Mass * (Pressure / C (101_325.0)));
      end Absolute_Air_Mass;
      function Extraterrestrial_Irradiance
        (Day_Of_Year, Solar_Constant : Real) return Result
      is
         D        : constant Long_Float := Long_Float (Day_Of_Year);
         S        : constant Long_Float := Long_Float (Solar_Constant);
         E        : constant Error :=
           (if Long_Float_Types.Finite (D) and then D >= 1.0 and then D < 367.0
            then Clear
            else
              Invalid
                ("day_of_year",
                 "must be finite and in its stated half-open interval"))
           or Long_Float_Types.Positive_Value ("solar_constant", S);
         G, G2, F : Long_Float;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         G := (D - 1.0) * (2.0 * Pi64 / 365.0);
         G2 := 2.0 * G;
         F :=
           1.00011
           + 0.034221 * Wide.Cos (G)
           + 0.00128 * Wide.Sin (G)
           + 0.000719 * Wide.Cos (G2)
           + 0.000077 * Wide.Sin (G2);
         if not Long_Float_Types.Finite (S * F) then
            return No_Val_Error (No_Val);
         end if;
         return Value (C (S * F));
      end Extraterrestrial_Irradiance;
      function Frame_Error
        (Zenith, Azimuth, Tilt, Axis_Azimuth : Real) return Error
      is (Check ("solar_zenith", Zenith, 0.0, 180.0)
          or Check ("solar_azimuth", Azimuth, -360.0, 360.0)
          or Half_Open ("axis_tilt", Tilt, 0.0, 90.0)
          or Check ("axis_azimuth", Axis_Azimuth, -360.0, 360.0));
      function Ideal_Angle
        (Zenith, Azimuth, Tilt, Axis_Azimuth : Real) return Real;
      function Ideal_Angle
        (Zenith, Azimuth, Tilt, Axis_Azimuth : Real) return Real
      is
         Z      : constant Real := Radians (Zenith);
         D      : constant Real := Radians (Azimuth - Axis_Azimuth);
         B      : constant Real := Radians (Tilt);
         Across : constant Real := Math.Sin (Z) * Math.Sin (D);
         Normal : constant Real :=
           Math.Cos (B)
           * Math.Cos (Z)
           - Math.Sin (B) * Math.Sin (Z) * Math.Cos (D);
      begin
         return Degrees (Atan2 (Across, Normal));
      end Ideal_Angle;
      function Tracker_Ideal_Rotation
        (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Real)
         return Result
      is
         E : constant Error :=
           Frame_Error (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth);
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         return
           Value
             (Ideal_Angle
                (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth));
      end Tracker_Ideal_Rotation;
      function Tracker_Rotation
        (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Real;
         Max_Angle, Gcr                                       : Real;
         Backtrack                                            : Boolean)
         return Result
      is
         E                  : constant Error :=
           Frame_Error (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth)
           or Positive_Value ("max_angle", Max_Angle)
           or Check ("max_angle", Max_Angle, 0.0, 90.0)
           or Positive_Value ("gcr", Gcr)
           or Check ("gcr", Gcr, 0.0, 1.0);
         Theta, Ratio, Turn : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Solar_Zenith >= 90.0 then
            return
              No_Val_Error ("the solar zenith angle is 90 degrees or more");
         end if;
         Theta :=
           Ideal_Angle (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth);
         Ratio := abs Math.Cos (Radians (Theta)) / Gcr;
         if Backtrack and then Ratio < 1.0 then
            Turn := Degrees (Math.Arccos (Ratio));
            Theta := (if Theta < 0.0 then Theta + Turn else Theta - Turn);
         end if;
         return Value (Clamp (Theta, -Max_Angle, Max_Angle));
      end Tracker_Rotation;
      function Tracker_Surface
        (Rotation, Axis_Tilt, Axis_Azimuth : Real) return Surface_Result
      is
         E                                       : constant Error :=
           Check ("rotation", Rotation, -180.0, 180.0)
           or Half_Open ("axis_tilt", Axis_Tilt, 0.0, 90.0)
           or Check ("axis_azimuth", Axis_Azimuth, -360.0, 360.0);
         Sb, Cb, Sg, Cg, St, Ct, East, North, Up : Real;
         Tilt, Azimuth                           : Real;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         Sb := Math.Sin (Radians (Axis_Tilt));
         Cb := Math.Cos (Radians (Axis_Tilt));
         Sg := Math.Sin (Radians (Axis_Azimuth));
         Cg := Math.Cos (Radians (Axis_Azimuth));
         St := Math.Sin (Radians (Rotation));
         Ct := Math.Cos (Radians (Rotation));
         East := Cg * St - Sb * Sg * Ct;
         North := -(Sb * Cg * Ct) - Sg * St;
         Up := Cb * Ct;
         Tilt := Degrees (Atan2 (Math.Sqrt (East * East + North * North), Up));
         Azimuth := Degrees (Atan2 (East, North));
         if Azimuth < 0.0 then
            Azimuth := Azimuth + 360.0;
         end if;
         --  A tiny negative angle plus 360 rounds to 360: keep [0, 360).
         if Azimuth >= 360.0 then
            Azimuth := 0.0;
         end if;
         if not Finite (Tilt) or else not Finite (Azimuth) then
            return (False, No_Value_Error (No_Val));
         end if;
         return (True, (Tilt, Azimuth));
      end Tracker_Surface;
      function Profile_Angle
        (Solar_Zenith, Solar_Azimuth, Surface_Azimuth : Real) return Result
      is
         E      : constant Error :=
           Check ("solar_zenith", Solar_Zenith, 0.0, 180.0)
           or Check ("solar_azimuth", Solar_Azimuth, -360.0, 360.0)
           or Check ("surface_azimuth", Surface_Azimuth, -360.0, 360.0);
         Z      : Real;
         Across : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Solar_Zenith > 90.0 then
            return No_Val_Error ("the sun is below the horizon");
         end if;
         Z := Radians (Solar_Zenith);
         Across :=
           Math.Sin (Z) * Math.Cos (Radians (Solar_Azimuth - Surface_Azimuth));
         return
           Value
             (Degrees
                (Atan2
                   ((if Math.Cos (Z) > 0.0 then Math.Cos (Z) else 0.0),
                    Across)));
      end Profile_Angle;
      function Masking_Angle
        (Surface_Tilt, Gcr, Slant_Height : Real) return Result
      is
         E    : constant Error :=
           Check ("surface_tilt", Surface_Tilt, 0.0, 90.0)
           or Positive_Value ("gcr", Gcr)
           or Check ("gcr", Gcr, 0.0, 1.0)
           or Check ("slant_height", Slant_Height, 0.0, 1.0);
         B    : Real;
         Span : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         B := Radians (Surface_Tilt);
         Span := Gcr * (1.0 - Slant_Height);
         return
           Value
             (Degrees
                (Atan2 (Span * Math.Sin (B), 1.0 - Span * Math.Cos (B))));
      end Masking_Angle;
      function Row_Shaded_Fraction
        (Profile_Angle, Surface_Tilt, Gcr : Real) return Result
      is
         E   : constant Error :=
           Check ("profile_angle", Profile_Angle, 0.0, 180.0)
           or Check ("surface_tilt", Surface_Tilt, 0.0, 90.0)
           or Positive_Value ("gcr", Gcr)
           or Check ("gcr", Gcr, 0.0, 1.0);
         Sum : constant Real := Profile_Angle + Surface_Tilt;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Sum >= 180.0 or else Sum = 0.0 then
            return
              No_Val_Error
                ("the sun is behind or parallel to the module plane");
         end if;
         return
           (True,
            Clamp
              (1.0
               - Math.Sin (Radians (Profile_Angle))
                 / (Gcr * Math.Sin (Radians (Sum))),
               0.0,
               1.0));
      end Row_Shaded_Fraction;
      function Masked_Sky_View_Factor
        (Surface_Tilt, Masking_Angle : Real) return Result
      is
         E  : constant Error :=
           Check ("surface_tilt", Surface_Tilt, 0.0, 90.0)
           or Check ("masking_angle", Masking_Angle, 0.0, 90.0);
         Cs : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         Cs := Math.Cos (Radians (Surface_Tilt + Masking_Angle) * 0.5);
         return (True, Cs * Cs);
      end Masked_Sky_View_Factor;
      package D is new Ricemath_Solar.Dual.Generic_Dual (Real);
      use M;
      use type D.Dual;

      No_Hi   : constant Real := Real'Last;
      No_Seam : constant Real := Real (1.0E30);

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

      function Cos_Angle_Of_Incidence
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         R                                                          :
           Correlation := No_Correlation) return Measured_Result
      is
         B     : constant D.Dual := D.Rad (D.Var (Surface_Tilt.Value, 1));
         Z     : constant D.Dual := D.Rad (D.Var (Solar_Zenith.Value, 3));
         Dd    : constant D.Dual :=
           D.Rad
             (D.Var (Solar_Azimuth.Value, 4)
              - D.Var (Surface_Azimuth.Value, 2));
         Raw   : constant D.Dual :=
           D.Cos (B) * D.Cos (Z) + D.Sin (B) * D.Sin (Z) * D.Cos (Dd);
         Out_D : constant D.Dual :=
           (if Raw.V > 1.0
            then D.Const (1.0)
            elsif Raw.V < -1.0
            then D.Const (-1.0)
            else Raw);
      begin
         return
           Finish
             (Cos_Angle_Of_Incidence
                (Surface_Tilt.Value,
                 Surface_Azimuth.Value,
                 Solar_Zenith.Value,
                 Solar_Azimuth.Value),
              Out_D,
              [Surface_Tilt.Value,
               Surface_Azimuth.Value,
               Solar_Zenith.Value,
               Solar_Azimuth.Value],
              [Surface_Tilt.Std_Dev,
               Surface_Azimuth.Std_Dev,
               Solar_Zenith.Std_Dev,
               Solar_Azimuth.Std_Dev],
              [0.0, -360.0, 0.0, -360.0],
              [180.0, 360.0, 180.0, 360.0],
              "surface_tilt,surface_azimuth,solar_zenith,solar_azimuth",
              (if Raw.V >= 0.0
               then Raw - D.Const (1.0)
               else -Raw - D.Const (1.0)),
              1,
              "surface_tilt",
              R);
      end Cos_Angle_Of_Incidence;

      function Absolute_Air_Mass
        (Relative_Air_Mass, Pressure : Measured;
         R                           : Correlation := No_Correlation)
         return Measured_Result
      is
         Out_D : constant D.Dual :=
           D.Var (Relative_Air_Mass.Value, 1)
           * (D.Var (Pressure.Value, 2) / D.Const (C (101_325.0)));
      begin
         return
           Finish
             (Absolute_Air_Mass (Relative_Air_Mass.Value, Pressure.Value),
              Out_D,
              [Relative_Air_Mass.Value, Pressure.Value],
              [Relative_Air_Mass.Std_Dev, Pressure.Std_Dev],
              [0.0, 0.0],
              [No_Hi, No_Hi],
              "relative_air_mass,pressure",
              D.Const (No_Seam),
              1,
              "relative_air_mass",
              R);
      end Absolute_Air_Mass;

      function Extraterrestrial_Irradiance
        (Day_Of_Year, Solar_Constant : Measured;
         R                           : Correlation := No_Correlation)
         return Measured_Result
      is
         Day : constant D.Dual := D.Var (Day_Of_Year.Value, 1);
         Sc  : constant D.Dual := D.Var (Solar_Constant.Value, 2);
         G   : constant D.Dual :=
           D.Scale (Day - D.Const (1.0), C (2.0 * Pi64 / 365.0));
         G2  : constant D.Dual := D.Scale (G, 2.0);
         F   : constant D.Dual :=
           D.Const (C (1.00011))
           + D.Scale (D.Cos (G), C (0.034221))
           + D.Scale (D.Sin (G), C (0.00128))
           + D.Scale (D.Cos (G2), C (0.000719))
           + D.Scale (D.Sin (G2), C (0.000077));
      begin
         return
           Finish
             (Extraterrestrial_Irradiance
                (Day_Of_Year.Value, Solar_Constant.Value),
              Sc * F,
              [Day_Of_Year.Value, Solar_Constant.Value],
              [Day_Of_Year.Std_Dev, Solar_Constant.Std_Dev],
              [1.0, 0.0],
              [367.0, No_Hi],
              "day_of_year,solar_constant",
              D.Const (No_Seam),
              1,
              "day_of_year",
              R);
      end Extraterrestrial_Irradiance;
   end Generic_Models;
end Ricemath_Solar.Geometry;
