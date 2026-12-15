with Ada.Numerics.Generic_Elementary_Functions;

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
      Pi64     : constant Long_Float := 3.141592653589793;
      Pi_R     : constant Real := C (Pi64);
      Deg_Rad  : constant Real := Pi_R / 180.0;
      Rad_Deg  : constant Real := 180.0 / Pi_R;
      No_Val   : constant String :=
        "the result is not a finite value of the type";
      function Radians (V : Real) return Real
      is (V * Deg_Rad);
      function Degrees (V : Real) return Real
      is (V * Rad_Deg);
      function Check
        (Name : String; V, Lo, Hi : Real) return Error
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
         E : constant Error :=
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
         V := Math.Cos (B) * Math.Cos (Z) + Math.Sin (B) * Math.Sin (Z) * Math.Cos (D);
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
           Value
             (C (1.0 / (Wide.Cos (Z * (Pi64 / 180.0)) + 0.50572 * Tail)));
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
