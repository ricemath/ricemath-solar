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

      function Next_Seam
        (O       : Output;
         V, S    : Real_Array;
         Lo, Hi  : Real_Array;
         Names   : String;
         Dec     : D.Dual;
         Seam_In : Positive;
         Seam_Nm : String;
         R       : Correlation) return Output;
      --  A further seam on an output that may already have a note.

      function Next_Seam
        (O       : Output;
         V, S    : Real_Array;
         Lo, Hi  : Real_Array;
         Names   : String;
         Dec     : D.Dual;
         Seam_In : Positive;
         Seam_Nm : String;
         R       : Correlation) return Output
      is
         Dr : constant D.Grad := D.Gradient (Dec, V'Length);
         Dg : constant Real_Array (1 .. V'Length) :=
           Real_Array (Dr (1 .. V'Length));
         Dv : constant Output := Build (V, S, Lo, Hi, Dg, Names, Dec.V, R);
      begin
         return Seam_Note (O, Seam_In, Seam_Nm, Dec.V, Std_Dev (Dv));
      end Next_Seam;

      function Ideal_Parts
        (Zenith, Azimuth, Tilt, Axis_Azimuth : D.Dual) return D.Dual;
      --  The angle in degrees; Across and Normal are rebuilt by callers.

      function Ideal_Parts
        (Zenith, Azimuth, Tilt, Axis_Azimuth : D.Dual) return D.Dual
      is
         Z      : constant D.Dual := D.Rad (Zenith);
         Dd     : constant D.Dual := D.Rad (Azimuth - Axis_Azimuth);
         B      : constant D.Dual := D.Rad (Tilt);
         Across : constant D.Dual := D.Sin (Z) * D.Sin (Dd);
         Normal : constant D.Dual :=
           D.Cos (B) * D.Cos (Z) - D.Sin (B) * D.Sin (Z) * D.Cos (Dd);
      begin
         return D.Deg (D.Atan2 (Across, Normal));
      end Ideal_Parts;

      function Ideal_Cut
        (Zenith, Azimuth, Tilt, Axis_Azimuth : D.Dual) return D.Dual;
      --  The deciding quantity of the wrap at +-180 degrees: sin z sin d
      --  where the normal is negative, else no seam.

      function Ideal_Cut
        (Zenith, Azimuth, Tilt, Axis_Azimuth : D.Dual) return D.Dual
      is
         Z      : constant D.Dual := D.Rad (Zenith);
         Dd     : constant D.Dual := D.Rad (Azimuth - Axis_Azimuth);
         B      : constant D.Dual := D.Rad (Tilt);
         Across : constant D.Dual := D.Sin (Z) * D.Sin (Dd);
         Normal : constant D.Dual :=
           D.Cos (B) * D.Cos (Z) - D.Sin (B) * D.Sin (Z) * D.Cos (Dd);
      begin
         return (if Normal.V >= 0.0 then D.Const (No_Seam) else Across);
      end Ideal_Cut;

      function Tracker_Ideal_Rotation
        (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Measured;
         R                                                    : Correlation :=
           No_Correlation) return Measured_Result
      is
         Zd : constant D.Dual := D.Var (Solar_Zenith.Value, 1);
         Ad : constant D.Dual := D.Var (Solar_Azimuth.Value, 2);
         Td : constant D.Dual := D.Var (Axis_Tilt.Value, 3);
         Xd : constant D.Dual := D.Var (Axis_Azimuth.Value, 4);
      begin
         return
           Finish
             (Tracker_Ideal_Rotation
                (Solar_Zenith.Value,
                 Solar_Azimuth.Value,
                 Axis_Tilt.Value,
                 Axis_Azimuth.Value),
              Ideal_Parts (Zd, Ad, Td, Xd),
              [Solar_Zenith.Value,
               Solar_Azimuth.Value,
               Axis_Tilt.Value,
               Axis_Azimuth.Value],
              [Solar_Zenith.Std_Dev,
               Solar_Azimuth.Std_Dev,
               Axis_Tilt.Std_Dev,
               Axis_Azimuth.Std_Dev],
              [0.0, -360.0, 0.0, -360.0],
              [180.0, 360.0, 90.0, 360.0],
              "solar_zenith,solar_azimuth,axis_tilt,axis_azimuth",
              Ideal_Cut (Zd, Ad, Td, Xd),
              2,
              "solar_azimuth",
              R);
      end Tracker_Ideal_Rotation;

      function Tracker_Rotation
        (Solar_Zenith, Solar_Azimuth, Axis_Tilt, Axis_Azimuth : Measured;
         Max_Angle, Gcr                                       : Measured;
         Backtrack                                            : Boolean;
         R                                                    : Correlation :=
           No_Correlation) return Measured_Result
      is
         Zd    : constant D.Dual := D.Var (Solar_Zenith.Value, 1);
         Ad    : constant D.Dual := D.Var (Solar_Azimuth.Value, 2);
         Td    : constant D.Dual := D.Var (Axis_Tilt.Value, 3);
         Xd    : constant D.Dual := D.Var (Axis_Azimuth.Value, 4);
         Md    : constant D.Dual := D.Var (Max_Angle.Value, 5);
         Gd    : constant D.Dual := D.Var (Gcr.Value, 6);
         Ang   : constant D.Dual := Ideal_Parts (Zd, Ad, Td, Xd);
         Cs    : constant D.Dual := D.Cos (D.Rad (Ang));
         Ratio : constant D.Dual := (if Cs.V < 0.0 then -Cs else Cs) / Gd;
         Back  : constant Boolean := Backtrack and then Ratio.V < 1.0;
         Theta : constant D.Dual :=
           (if not Back
            then Ang
            elsif Ang.V < 0.0
            then Ang + D.Deg (D.Arccos (Ratio))
            else Ang - D.Deg (D.Arccos (Ratio)));
         Out_D : constant D.Dual :=
           (if Theta.V > Md.V
            then Md
            elsif Theta.V < -Md.V
            then -Md
            else Theta);
         V     : constant Real_Array :=
           [Solar_Zenith.Value,
            Solar_Azimuth.Value,
            Axis_Tilt.Value,
            Axis_Azimuth.Value,
            Max_Angle.Value,
            Gcr.Value];
         S     : constant Real_Array :=
           [Solar_Zenith.Std_Dev,
            Solar_Azimuth.Std_Dev,
            Axis_Tilt.Std_Dev,
            Axis_Azimuth.Std_Dev,
            Max_Angle.Std_Dev,
            Gcr.Std_Dev];
         Lo    : constant Real_Array := [0.0, -360.0, 0.0, -360.0, 0.0, 0.0];
         Hi    : constant Real_Array := [90.0, 360.0, 90.0, 360.0, 90.0, 1.0];
         Names : constant String :=
           "solar_zenith,solar_azimuth,axis_tilt,axis_azimuth,max_angle,gcr";
         Plain : constant Result :=
           Tracker_Rotation
             (Solar_Zenith.Value,
              Solar_Azimuth.Value,
              Axis_Tilt.Value,
              Axis_Azimuth.Value,
              Max_Angle.Value,
              Gcr.Value,
              Backtrack);
         E     : constant Error := Input_Error (S, R);
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         --  Seams in order: the wrap, the start of backtracking, the two
         --  clamps. The first one in reach gives the note.
         declare
            O1 : constant Output :=
              Out_Of
                (Plain.Value,
                 Out_D,
                 V,
                 S,
                 Lo,
                 Hi,
                 Names,
                 Ideal_Cut (Zd, Ad, Td, Xd),
                 2,
                 "solar_azimuth",
                 R);
            O2 : constant Output :=
              Next_Seam
                (O1,
                 V,
                 S,
                 Lo,
                 Hi,
                 Names,
                 (if Backtrack
                  then Ratio - D.Const (1.0)
                  else D.Const (No_Seam)),
                 1,
                 "solar_zenith",
                 R);
            O3 : constant Output :=
              Next_Seam
                (O2, V, S, Lo, Hi, Names, Md - Theta, 5, "max_angle", R);
            O4 : constant Output :=
              Next_Seam
                (O3, V, S, Lo, Hi, Names, Theta + Md, 5, "max_angle", R);
         begin
            return (Ok => True, Out_Value => O4);
         end;
      end Tracker_Rotation;

      function Tracker_Surface
        (Rotation, Axis_Tilt, Axis_Azimuth : Measured;
         R                                 : Correlation := No_Correlation)
         return Measured_Surface
      is
         Rd    : constant D.Dual := D.Var (Rotation.Value, 1);
         Bd    : constant D.Dual := D.Var (Axis_Tilt.Value, 2);
         Gd    : constant D.Dual := D.Var (Axis_Azimuth.Value, 3);
         Sb    : constant D.Dual := D.Sin (D.Rad (Bd));
         Cb    : constant D.Dual := D.Cos (D.Rad (Bd));
         Sg    : constant D.Dual := D.Sin (D.Rad (Gd));
         Cg    : constant D.Dual := D.Cos (D.Rad (Gd));
         St    : constant D.Dual := D.Sin (D.Rad (Rd));
         Ct    : constant D.Dual := D.Cos (D.Rad (Rd));
         East  : constant D.Dual := Cg * St - Sb * Sg * Ct;
         North : constant D.Dual := -(Sb * Cg * Ct) - Sg * St;
         Up    : constant D.Dual := Cb * Ct;
         Tilt  : constant D.Dual :=
           D.Deg (D.Atan2 (D.Sqrt (East * East + North * North), Up));
         Raw   : constant D.Dual := D.Deg (D.Atan2 (East, North));
         Az    : constant D.Dual :=
           (if Raw.V < 0.0 then Raw + D.Const (360.0) else Raw);
         V     : constant Real_Array :=
           [Rotation.Value, Axis_Tilt.Value, Axis_Azimuth.Value];
         S     : constant Real_Array :=
           [Rotation.Std_Dev, Axis_Tilt.Std_Dev, Axis_Azimuth.Std_Dev];
         Lo    : constant Real_Array := [-180.0, 0.0, -360.0];
         Hi    : constant Real_Array := [180.0, 90.0, 360.0];
         Names : constant String := "rotation,axis_tilt,axis_azimuth";
         Plain : constant Surface_Result :=
           Tracker_Surface
             (Rotation.Value, Axis_Tilt.Value, Axis_Azimuth.Value);
         E     : constant Error := Input_Error (S, R);
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         return
           (Ok      => True,
            Tilt    =>
              Out_Of
                (Plain.Value.Tilt,
                 Tilt,
                 V,
                 S,
                 Lo,
                 Hi,
                 Names,
                 D.Const (No_Seam),
                 1,
                 "rotation",
                 R),
            Azimuth =>
              Out_Of
                (Plain.Value.Azimuth,
                 Az,
                 V,
                 S,
                 Lo,
                 Hi,
                 Names,
                 Raw,
                 1,
                 "rotation",
                 R));
      end Tracker_Surface;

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

      function Relative_Air_Mass
        (Zenith : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         Z     : constant D.Dual := D.Var (Zenith.Value, 1);
         Tail  : constant D.Dual :=
           D.Pow_C (D.Const (C (96.07995)) - Z, C (-1.6364));
         Out_D : constant D.Dual :=
           D.Pow_C (D.Cos (D.Rad (Z)) + D.Scale (Tail, C (0.50572)), -1.0);
      begin
         return
           Finish
             (Relative_Air_Mass (Zenith.Value),
              Out_D,
              [Zenith.Value],
              [Zenith.Std_Dev],
              [0.0],
              [90.0],
              "zenith",
              D.Const (No_Seam),
              1,
              "zenith",
              R);
      end Relative_Air_Mass;

      function Profile_Angle
        (Solar_Zenith, Solar_Azimuth, Surface_Azimuth : Measured;
         R                                            : Correlation :=
           No_Correlation) return Measured_Result
      is
         Z      : constant D.Dual := D.Rad (D.Var (Solar_Zenith.Value, 1));
         Across : constant D.Dual :=
           D.Sin (Z)
           * D.Cos
               (D.Rad
                  (D.Var (Solar_Azimuth.Value, 2)
                   - D.Var (Surface_Azimuth.Value, 3)));
      begin
         return
           Finish
             (Profile_Angle
                (Solar_Zenith.Value,
                 Solar_Azimuth.Value,
                 Surface_Azimuth.Value),
              D.Deg (D.Atan2 (D.Cos (Z), Across)),
              [Solar_Zenith.Value, Solar_Azimuth.Value, Surface_Azimuth.Value],
              [Solar_Zenith.Std_Dev,
               Solar_Azimuth.Std_Dev,
               Surface_Azimuth.Std_Dev],
              [0.0, -360.0, -360.0],
              [90.0, 360.0, 360.0],
              "solar_zenith,solar_azimuth,surface_azimuth",
              D.Const (No_Seam),
              1,
              "solar_zenith",
              R);
      end Profile_Angle;

      function Masking_Angle
        (Surface_Tilt, Gcr, Slant_Height : Measured;
         R                               : Correlation := No_Correlation)
         return Measured_Result
      is
         B    : constant D.Dual := D.Rad (D.Var (Surface_Tilt.Value, 1));
         Span : constant D.Dual :=
           D.Var (Gcr.Value, 2)
           * (D.Const (1.0) - D.Var (Slant_Height.Value, 3));
      begin
         return
           Finish
             (Masking_Angle
                (Surface_Tilt.Value, Gcr.Value, Slant_Height.Value),
              D.Deg
                (D.Atan2 (Span * D.Sin (B), D.Const (1.0) - Span * D.Cos (B))),
              [Surface_Tilt.Value, Gcr.Value, Slant_Height.Value],
              [Surface_Tilt.Std_Dev, Gcr.Std_Dev, Slant_Height.Std_Dev],
              [0.0, 0.0, 0.0],
              [90.0, 1.0, 1.0],
              "surface_tilt,gcr,slant_height",
              D.Const (No_Seam),
              1,
              "surface_tilt",
              R);
      end Masking_Angle;

      function Masked_Sky_View_Factor
        (Surface_Tilt, Masking_Angle : Measured;
         R                           : Correlation := No_Correlation)
         return Measured_Result
      is
         C : constant D.Dual :=
           D.Cos
             (D.Scale
                (D.Rad
                   (D.Var (Surface_Tilt.Value, 1)
                    + D.Var (Masking_Angle.Value, 2)),
                 0.5));
      begin
         return
           Finish
             (Masked_Sky_View_Factor (Surface_Tilt.Value, Masking_Angle.Value),
              C * C,
              [Surface_Tilt.Value, Masking_Angle.Value],
              [Surface_Tilt.Std_Dev, Masking_Angle.Std_Dev],
              [0.0, 0.0],
              [90.0, 90.0],
              "surface_tilt,masking_angle",
              D.Const (No_Seam),
              1,
              "surface_tilt",
              R);
      end Masked_Sky_View_Factor;

      function Row_Shaded_Fraction
        (Profile_Angle, Surface_Tilt, Gcr : Measured;
         R                                : Correlation := No_Correlation)
         return Measured_Result
      is
         P     : constant D.Dual := D.Var (Profile_Angle.Value, 1);
         Sum   : constant D.Dual := P + D.Var (Surface_Tilt.Value, 2);
         V     : constant D.Dual :=
           D.Const (1.0)
           - D.Sin (D.Rad (P)) / (D.Var (Gcr.Value, 3) * D.Sin (D.Rad (Sum)));
         Out_D : constant D.Dual :=
           (if V.V < 0.0
            then D.Const (0.0)
            elsif V.V > 1.0
            then D.Const (1.0)
            else V);
      begin
         return
           Finish
             (Row_Shaded_Fraction
                (Profile_Angle.Value, Surface_Tilt.Value, Gcr.Value),
              Out_D,
              [Profile_Angle.Value, Surface_Tilt.Value, Gcr.Value],
              [Profile_Angle.Std_Dev, Surface_Tilt.Std_Dev, Gcr.Std_Dev],
              [0.0, 0.0, 0.0],
              [180.0, 90.0, 1.0],
              "profile_angle,surface_tilt,gcr",
              (if V.V < 0.0 or else V.V > 1.0
               then D.Const (No_Seam)
               else D.Const (1.0) - V),
              1,
              "profile_angle",
              R);
      end Row_Shaded_Fraction;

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
