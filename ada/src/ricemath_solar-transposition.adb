with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Solar.Geometry;

package body Ricemath_Solar.Transposition
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   Pi64   : constant Long_Float := 3.141592653589793;
   No_Val : constant String := "the result is not a finite value of the type";
   package Wide is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package G is new Geometry.Generic_Models (Real);
      use Types;
      function C (V : Long_Float) return Real
      is (Real (V));
      Deg_Rad : constant Real := C (Pi64) / 180.0;
      function Radians (V : Real) return Real
      is (V * Deg_Rad);
      function Check (Name : String; V, Lo, Hi : Real) return Error
      renames Types.Check_Range;
      function Fail (E : Error) return Result
      is (False, E);
      function Pos (V : Real) return Real
      is (if V > 0.0 then V else 0.0);
      --  The Rust Float::max (v, other): other when v is NaN.
      function Cos_Aoi
        (Tilt, Az, Zen, Sun_Az : Real; Out_Err : out Error) return Real;
      function Cos_Aoi
        (Tilt, Az, Zen, Sun_Az : Real; Out_Err : out Error) return Real
      is
         R : constant G.Result :=
           G.Cos_Angle_Of_Incidence (Tilt, Az, Zen, Sun_Az);
      begin
         if R.Ok then
            Out_Err := Clear;
            return R.Value;
         end if;
         Out_Err := R.Failure;
         return 0.0;
      end Cos_Aoi;

      function Isotropic_Sky_Diffuse (Surface_Tilt, Dhi : Real) return Result
      is
         E : constant Error :=
           Check ("surface_tilt", Surface_Tilt, 0.0, 180.0)
           or Check ("dhi", Dhi, 0.0, Real'Last);
         S : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         S := Math.Cos (Radians (Surface_Tilt) / 2.0);
         return Value (Dhi * (S * S));
      end Isotropic_Sky_Diffuse;

      function Ground_Diffuse (Surface_Tilt, Ghi, Albedo : Real) return Result
      is
         E : constant Error :=
           Check ("surface_tilt", Surface_Tilt, 0.0, 180.0)
           or Check ("ghi", Ghi, 0.0, Real'Last)
           or Check ("albedo", Albedo, 0.0, 1.0);
         S : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         S := Math.Sin (Radians (Surface_Tilt) / 2.0);
         return Value (Ghi * Albedo * (S * S));
      end Ground_Diffuse;

      function Beam_Component
        (Surface_Tilt, Surface_Azimuth    : Real;
         Solar_Zenith, Solar_Azimuth, Dni : Real) return Result
      is
         E  : Error;
         Ca : constant Real :=
           Cos_Aoi
             (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, E);
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         E := Check ("dni", Dni, 0.0, Real'Last);
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         return Value (Dni * Pos (Ca));
      end Beam_Component;

      function Hay_Davies_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Dni, Dhi, Dni_Extra                                        : Real)
         return Result
      is
         E          : Error;
         Ca         : constant Real :=
           Cos_Aoi
             (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, E);
         Ai, Cz, Rb : Real;
         Cs         : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         E :=
           Check ("dni", Dni, 0.0, Real'Last)
           or Check ("dhi", Dhi, 0.0, Real'Last)
           or Positive_Value ("dni_extra", Dni_Extra);
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         Ai := Dni / Dni_Extra;
         Cz := Math.Cos (Radians (Solar_Zenith));
         if not (Cz > 0.01745) then
            Cz := 0.01745;
         end if;
         Rb := Pos (Ca) / Cz;
         Cs := Math.Cos (Radians (Surface_Tilt) / 2.0);
         return Value (Dhi * (Ai * Rb + (1.0 - Ai) * (Cs * Cs)));
      end Hay_Davies_Sky_Diffuse;

      function Reindl_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Dni, Ghi, Dhi, Dni_Extra                                   : Real)
         return Result
      is
         E             : Error;
         Ca            : constant Real :=
           Cos_Aoi
             (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, E);
         Ai, Cz, Rb, F : Real;
         S, Sky, Q     : Real;
         V             : Result;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         E :=
           Check ("dni", Dni, 0.0, Real'Last)
           or Check ("ghi", Ghi, 0.0, Real'Last)
           or Check ("dhi", Dhi, 0.0, Real'Last)
           or Positive_Value ("dni_extra", Dni_Extra);
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         V := Value (Dni / Dni_Extra);
         if not V.Ok then
            return V;
         end if;
         Ai := V.Value;
         Cz := Math.Cos (Radians (Solar_Zenith));
         Rb := Pos (Ca) / (if Cz > 0.01745 then Cz else 0.01745);
         if Ghi = 0.0 then
            F := 0.0;
         else
            Q := Dni * Cz / Ghi;
            if not (Q >= 0.0 and then Q <= Real'Last) then
               return
                 (False,
                  No_Value_Error
                    ("the result is not a finite value of the type"));
            end if;
            F := Math.Sqrt (Q);
         end if;
         S := Math.Sin (Radians (Surface_Tilt) / 2.0);
         Sky := Math.Cos (Radians (Surface_Tilt) / 2.0);
         Sky := 1.0 * (Sky * Sky);
         V :=
           Value
             (Dhi * (Ai * Rb + (1.0 - Ai) * Sky * (1.0 + F * (S * S * S))));
         if V.Ok then
            return (True, Pos (V.Value));
         end if;
         return V;
      end Reindl_Sky_Diffuse;

      function Klucher_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Ghi, Dhi                                                   : Real)
         return Result
      is
         E          : Error;
         Ca         : constant Real :=
           Cos_Aoi
             (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, E);
         Ratio, F   : Real;
         S, Sz, Sky : Real;
         V          : Result;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         E :=
           Check ("ghi", Ghi, 0.0, Real'Last)
           or Check ("dhi", Dhi, 0.0, Real'Last);
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         Ratio := (if Ghi = 0.0 then 1.0 else Dhi / Ghi);
         V := Value (1.0 - Ratio * Ratio);
         if not V.Ok then
            return V;
         end if;
         F := V.Value;
         S := Math.Sin (Radians (Surface_Tilt) / 2.0);
         Sz := Math.Sin (Radians (Solar_Zenith));
         Sky := Math.Cos (Radians (Surface_Tilt) / 2.0);
         Sky := 1.0 * (Sky * Sky);
         V :=
           Value
             (Dhi
              * Sky
              * (1.0 + F * (S * S * S))
              * (1.0 + F * (Ca * Ca) * (Sz * Sz * Sz)));
         if V.Ok then
            return (True, Pos (V.Value));
         end if;
         return V;
      end Klucher_Sky_Diffuse;

      function King_Sky_Diffuse
        (Surface_Tilt, Solar_Zenith, Ghi, Dhi : Real) return Result
      is
         use Long_Float_Types;
         T      : constant Long_Float := Long_Float (Surface_Tilt);
         Z      : constant Long_Float := Long_Float (Solar_Zenith);
         Gh     : constant Long_Float := Long_Float (Ghi);
         Dh     : constant Long_Float := Long_Float (Dhi);
         E      : constant Error :=
           Long_Float_Types."or"
             (Long_Float_Types."or"
                (Check_Range ("surface_tilt", T, 0.0, 180.0),
                 Check_Range ("solar_zenith", Z, 0.0, 180.0)),
              Long_Float_Types."or"
                (Check_Range ("ghi", Gh, 0.0, Long_Float'Last),
                 Check_Range ("dhi", Dh, 0.0, Long_Float'Last)));
         Wd     : constant Long_Float := Pi64 / 180.0;
         Cs, S  : Long_Float;
         Iso, Y : Long_Float;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         S := Wide.Sin ((T * Wd) / 2.0);
         Cs := Wide.Cos ((T * Wd) / 2.0);
         Iso := Dh * (Cs * Cs);
         if not Finite (Iso) then
            return (False, No_Value_Error (No_Val));
         end if;
         Y := Iso + Gh * (0.012 * Z - 0.04) * (S * S);
         if not Finite (Y) then
            return (False, No_Value_Error (No_Val));
         end if;
         if not (Y > 0.0) then
            Y := 0.0;
         end if;
         return Value (C (Y));
      end King_Sky_Diffuse;

      --  Lower bounds of the clearness bins 2 to 8, and the coefficient rows
      --  f11 f12 f13 f21 f22 f23 of bins 1 to 8.
      type Bounds_Array is array (1 .. 7) of Real;
      type Coef_Row is array (1 .. 6) of Real;
      type Coef_Table is array (1 .. 8) of Coef_Row;
      Perez_Bins : constant Bounds_Array :=
        [1.065, 1.230, 1.500, 1.950, 2.800, 4.500, 6.200];
      Perez_Coef : constant Coef_Table :=
        [[-0.008, 0.588, -0.062, -0.060, 0.072, -0.022],
         [0.130, 0.683, -0.151, -0.019, 0.066, -0.029],
         [0.330, 0.487, -0.221, 0.055, -0.064, -0.026],
         [0.568, 0.187, -0.295, 0.109, -0.152, -0.014],
         [0.873, -0.392, -0.362, 0.226, -0.462, 0.001],
         [1.132, -1.237, -0.412, 0.288, -0.823, 0.056],
         [1.060, -1.600, -0.359, 0.264, -1.127, 0.131],
         [0.678, -0.327, -0.250, 0.156, -1.377, 0.251]];

      function Perez_Components
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Dni, Dhi, Dni_Extra, Airmass_Absolute                      : Real)
         return Perez_Result
      is
         E             : Error;
         Ca            : constant Real :=
           Cos_Aoi
             (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth, E);
         Z, Kz3, Ec    : Real;
         D, F1, F2     : Real;
         A, B, T, Half : Real;
         Bin           : Positive := 1;
         V             : Result;
         Iso, Cir, Hor : Result;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         E :=
           Check ("dni", Dni, 0.0, Real'Last)
           or Check ("dhi", Dhi, 0.0, Real'Last)
           or Positive_Value ("dni_extra", Dni_Extra)
           or Check ("airmass_absolute", Airmass_Absolute, 0.0, Real'Last);
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         if Dhi = 0.0 then
            return (True, (others => 0.0));
         end if;
         Z := Radians (Solar_Zenith);
         Kz3 := 1.041 * (Z * Z * Z);
         V := Value (((Dhi + Dni) / Dhi + Kz3) / (1.0 + Kz3));
         if not V.Ok then
            return (False, V.Failure);
         end if;
         Ec := V.Value;
         for I in Perez_Bins'Range loop
            if Ec >= Perez_Bins (I) then
               Bin := Bin + 1;
            end if;
         end loop;
         V := Value (Dhi * Airmass_Absolute / Dni_Extra);
         if not V.Ok then
            return (False, V.Failure);
         end if;
         D := V.Value;
         F1 :=
           Pos
             (Perez_Coef (Bin) (1)
              + Perez_Coef (Bin) (2) * D
              + Z * Perez_Coef (Bin) (3));
         F2 :=
           Perez_Coef (Bin) (4)
           + Perez_Coef (Bin) (5) * D
           + Z * Perez_Coef (Bin) (6);
         A := Pos (Ca);
         B := Math.Cos (Z);
         Half := Math.Cos (Radians (85.0));
         if Half > B then
            B := Half;
         end if;
         T := Radians (Surface_Tilt);
         Half := Math.Cos (T / 2.0);
         Iso := Value (Dhi * (1.0 - F1) * (Half * Half));
         Cir := Value (Dhi * F1 * A / B);
         Hor := Value (Dhi * F2 * Math.Sin (T));
         if not Iso.Ok then
            return (False, Iso.Failure);
         elsif not Cir.Ok then
            return (False, Cir.Failure);
         elsif not Hor.Ok then
            return (False, Hor.Failure);
         end if;
         return (True, (Iso.Value, Cir.Value, Hor.Value));
      end Perez_Components;

      function Perez_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Real;
         Dni, Dhi, Dni_Extra, Airmass_Absolute                      : Real)
         return Result
      is
         P : constant Perez_Result :=
           Perez_Components
             (Surface_Tilt,
              Surface_Azimuth,
              Solar_Zenith,
              Solar_Azimuth,
              Dni,
              Dhi,
              Dni_Extra,
              Airmass_Absolute);
         V : Result;
      begin
         if not P.Ok then
            return Fail (P.Failure);
         end if;
         V :=
           Value (P.Value.Isotropic + P.Value.Circumsolar + P.Value.Horizon);
         if V.Ok then
            return (True, Pos (V.Value));
         end if;
         return V;
      end Perez_Sky_Diffuse;
   end Generic_Models;
end Ricemath_Solar.Transposition;
