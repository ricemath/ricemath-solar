with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Solar.Dual;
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

      --  The one-based clearness bin: one plus the bounds at or below Ex.
      function Bin_Index (Ex : Real) return Positive;
      function Bin_Index (Ex : Real) return Positive is
         N : Positive := 1;
      begin
         for Bound of Perez_Bins loop
            if Ex >= Bound then
               N := N + 1;
            end if;
         end loop;
         return N;
      end Bin_Index;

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

      function Cos_Aoi_D (Tilt, Az, Zen, Sun_Az : D.Dual) return D.Dual;
      function Cos_Aoi_D (Tilt, Az, Zen, Sun_Az : D.Dual) return D.Dual is
         B   : constant D.Dual := D.Rad (Tilt);
         Z   : constant D.Dual := D.Rad (Zen);
         Raw : constant D.Dual :=
           D.Cos (B)
           * D.Cos (Z)
           + D.Sin (B) * D.Sin (Z) * D.Cos (D.Rad (Sun_Az - Az));
      begin
         return
           (if Raw.V > 1.0
            then D.Const (1.0)
            elsif Raw.V < -1.0
            then D.Const (-1.0)
            else Raw);
      end Cos_Aoi_D;

      function Ground_Diffuse
        (Surface_Tilt, Ghi, Albedo : Measured;
         R                         : Correlation := No_Correlation)
         return Measured_Result
      is
         S : constant D.Dual :=
           D.Sin (D.Scale (D.Rad (D.Var (Surface_Tilt.Value, 1)), 0.5));
      begin
         return
           Finish
             (Ground_Diffuse (Surface_Tilt.Value, Ghi.Value, Albedo.Value),
              D.Var (Ghi.Value, 2) * D.Var (Albedo.Value, 3) * (S * S),
              [Surface_Tilt.Value, Ghi.Value, Albedo.Value],
              [Surface_Tilt.Std_Dev, Ghi.Std_Dev, Albedo.Std_Dev],
              [0.0, 0.0, 0.0],
              [180.0, No_Hi, 1.0],
              "surface_tilt,ghi,albedo",
              D.Const (No_Seam),
              1,
              "surface_tilt",
              R);
      end Ground_Diffuse;

      function Isotropic_Sky_Diffuse
        (Surface_Tilt, Dhi : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         S : constant D.Dual :=
           D.Cos (D.Scale (D.Rad (D.Var (Surface_Tilt.Value, 1)), 0.5));
      begin
         return
           Finish
             (Isotropic_Sky_Diffuse (Surface_Tilt.Value, Dhi.Value),
              D.Var (Dhi.Value, 2) * (S * S),
              [Surface_Tilt.Value, Dhi.Value],
              [Surface_Tilt.Std_Dev, Dhi.Std_Dev],
              [0.0, 0.0],
              [180.0, No_Hi],
              "surface_tilt,dhi",
              D.Const (No_Seam),
              1,
              "surface_tilt",
              R);
      end Isotropic_Sky_Diffuse;

      function King_Sky_Diffuse
        (Surface_Tilt, Solar_Zenith, Ghi, Dhi : Measured;
         R                                    : Correlation := No_Correlation)
         return Measured_Result
      is
         Hs  : constant D.Dual :=
           D.Scale (D.Rad (D.Var (Surface_Tilt.Value, 1)), 0.5);
         Sn  : constant D.Dual := D.Sin (Hs);
         Cs  : constant D.Dual := D.Cos (Hs);
         Raw : constant D.Dual :=
           D.Var (Dhi.Value, 4)
           * Cs
           * Cs
           + D.Var (Ghi.Value, 3)
             * (D.Scale (D.Var (Solar_Zenith.Value, 2), C (0.012))
                - D.Const (C (0.04)))
             * Sn
             * Sn;
      begin
         return
           Finish
             (King_Sky_Diffuse
                (Surface_Tilt.Value, Solar_Zenith.Value, Ghi.Value, Dhi.Value),
              (if Raw.V > 0.0 then Raw else D.Const (0.0)),
              [Surface_Tilt.Value, Solar_Zenith.Value, Ghi.Value, Dhi.Value],
              [Surface_Tilt.Std_Dev,
               Solar_Zenith.Std_Dev,
               Ghi.Std_Dev,
               Dhi.Std_Dev],
              [0.0, 0.0, 0.0, 0.0],
              [180.0, 180.0, No_Hi, No_Hi],
              "surface_tilt,solar_zenith,ghi,dhi",
              Raw,
              4,
              "dhi",
              R);
      end King_Sky_Diffuse;

      function Klucher_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Ghi, Dhi                                                   : Measured;
         R                                                          :
           Correlation := No_Correlation) return Measured_Result
      is
         Tlt   : constant D.Dual := D.Var (Surface_Tilt.Value, 1);
         Zen   : constant D.Dual := D.Var (Solar_Zenith.Value, 3);
         Ca    : constant D.Dual :=
           Cos_Aoi_D
             (Tlt,
              D.Var (Surface_Azimuth.Value, 2),
              Zen,
              D.Var (Solar_Azimuth.Value, 4));
         Gh    : constant D.Dual := D.Var (Ghi.Value, 5);
         Dh    : constant D.Dual := D.Var (Dhi.Value, 6);
         Ratio : constant D.Dual :=
           (if Gh.V = 0.0 then D.Const (1.0) else Dh / Gh);
         F     : constant D.Dual := D.Const (1.0) - Ratio * Ratio;
         Hs    : constant D.Dual := D.Scale (D.Rad (Tlt), 0.5);
         Sn    : constant D.Dual := D.Sin (Hs);
         Cs    : constant D.Dual := D.Cos (Hs);
         Sz    : constant D.Dual := D.Sin (D.Rad (Zen));
         Raw   : constant D.Dual :=
           Dh
           * Cs
           * Cs
           * (D.Const (1.0) + F * Sn * Sn * Sn)
           * (D.Const (1.0) + F * Ca * Ca * Sz * Sz * Sz);
      begin
         return
           Finish
             (Klucher_Sky_Diffuse
                (Surface_Tilt.Value,
                 Surface_Azimuth.Value,
                 Solar_Zenith.Value,
                 Solar_Azimuth.Value,
                 Ghi.Value,
                 Dhi.Value),
              (if Raw.V > 0.0 then Raw else D.Const (0.0)),
              [Surface_Tilt.Value,
               Surface_Azimuth.Value,
               Solar_Zenith.Value,
               Solar_Azimuth.Value,
               Ghi.Value,
               Dhi.Value],
              [Surface_Tilt.Std_Dev,
               Surface_Azimuth.Std_Dev,
               Solar_Zenith.Std_Dev,
               Solar_Azimuth.Std_Dev,
               Ghi.Std_Dev,
               Dhi.Std_Dev],
              [0.0, -360.0, 0.0, -360.0, 0.0, 0.0],
              [180.0, 360.0, 180.0, 360.0, No_Hi, No_Hi],
              "surface_tilt,surface_azimuth,solar_zenith,solar_azimuth,ghi,"
              & "dhi",
              Raw,
              6,
              "dhi",
              R);
      end Klucher_Sky_Diffuse;

      function Perez_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Dni, Dhi, Dni_Extra, Airmass_Absolute                      : Measured;
         R                                                          :
           Correlation := No_Correlation) return Measured_Result
      is
         Tlt  : constant D.Dual := D.Var (Surface_Tilt.Value, 1);
         Zr   : constant D.Dual := D.Rad (D.Var (Solar_Zenith.Value, 3));
         Ca   : constant D.Dual :=
           Cos_Aoi_D
             (Tlt,
              D.Var (Surface_Azimuth.Value, 2),
              D.Var (Solar_Zenith.Value, 3),
              D.Var (Solar_Azimuth.Value, 4));
         A    : constant D.Dual := (if Ca.V > 0.0 then Ca else D.Const (0.0));
         Dn   : constant D.Dual := D.Var (Dni.Value, 5);
         Dh   : constant D.Dual := D.Var (Dhi.Value, 6);
         Kz3  : constant D.Dual := D.Scale (Zr * Zr * Zr, 1.041);
         Ex   : constant D.Dual :=
           (if Dhi.Value > 0.0
            then ((Dh + Dn) / Dh + Kz3) / (D.Const (1.0) + Kz3)
            else D.Const (1.0));
         Bin  : constant Positive := Bin_Index (Ex.V);
         K    : constant Coef_Row := Perez_Coef (Bin);
         Dd   : constant D.Dual :=
           Dh * D.Var (Airmass_Absolute.Value, 8) / D.Var (Dni_Extra.Value, 7);
         F1r  : constant D.Dual :=
           D.Const (K (1)) + D.Scale (Dd, K (2)) + D.Scale (Zr, K (3));
         F1   : constant D.Dual :=
           (if F1r.V >= 0.0 then F1r else D.Const (0.0));
         F2   : constant D.Dual :=
           D.Const (K (4)) + D.Scale (Dd, K (5)) + D.Scale (Zr, K (6));
         Fl85 : constant Real := Math.Cos (Radians (85.0));
         Cz   : constant D.Dual := D.Cos (Zr);
         B    : constant D.Dual :=
           (if Cz.V >= Fl85 then Cz else D.Const (Fl85));
         Hs   : constant D.Dual := D.Scale (D.Rad (Tlt), 0.5);
         Hc   : constant D.Dual := D.Cos (Hs);
         Raw  : constant D.Dual :=
           Dh
           * ((D.Const (1.0) - F1)
              * Hc
              * Hc
              + F1 * A / B
              + F2 * D.Sin (D.Rad (Tlt)));
      begin
         return
           Finish
             (Perez_Sky_Diffuse
                (Surface_Tilt.Value,
                 Surface_Azimuth.Value,
                 Solar_Zenith.Value,
                 Solar_Azimuth.Value,
                 Dni.Value,
                 Dhi.Value,
                 Dni_Extra.Value,
                 Airmass_Absolute.Value),
              (if Raw.V > 0.0 then Raw else D.Const (0.0)),
              [Surface_Tilt.Value,
               Surface_Azimuth.Value,
               Solar_Zenith.Value,
               Solar_Azimuth.Value,
               Dni.Value,
               Dhi.Value,
               Dni_Extra.Value,
               Airmass_Absolute.Value],
              [Surface_Tilt.Std_Dev,
               Surface_Azimuth.Std_Dev,
               Solar_Zenith.Std_Dev,
               Solar_Azimuth.Std_Dev,
               Dni.Std_Dev,
               Dhi.Std_Dev,
               Dni_Extra.Std_Dev,
               Airmass_Absolute.Std_Dev],
              [0.0, -360.0, 0.0, -360.0, 0.0, 0.0, 0.0, 0.0],
              [180.0, 360.0, 180.0, 360.0, No_Hi, No_Hi, No_Hi, No_Hi],
              "surface_tilt,surface_azimuth,solar_zenith,solar_azimuth,dni,"
              & "dhi,dni_extra,airmass_absolute",
              Raw,
              6,
              "dhi",
              R);
      end Perez_Sky_Diffuse;

      function Perez_Components
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Dni, Dhi, Dni_Extra, Airmass_Absolute                      : Measured;
         R                                                          :
           Correlation := No_Correlation) return Perez_Measured_Result
      is
         Plain : constant Perez_Result :=
           Perez_Components
             (Surface_Tilt.Value,
              Surface_Azimuth.Value,
              Solar_Zenith.Value,
              Solar_Azimuth.Value,
              Dni.Value,
              Dhi.Value,
              Dni_Extra.Value,
              Airmass_Absolute.Value);
         S     : constant Real_Array :=
           [Surface_Tilt.Std_Dev,
            Surface_Azimuth.Std_Dev,
            Solar_Zenith.Std_Dev,
            Solar_Azimuth.Std_Dev,
            Dni.Std_Dev,
            Dhi.Std_Dev,
            Dni_Extra.Std_Dev,
            Airmass_Absolute.Std_Dev];
         E     : constant Error := Input_Error (S, R);
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Tlt  : constant D.Dual := D.Var (Surface_Tilt.Value, 1);
            Zr   : constant D.Dual := D.Rad (D.Var (Solar_Zenith.Value, 3));
            Ca   : constant D.Dual :=
              Cos_Aoi_D
                (Tlt,
                 D.Var (Surface_Azimuth.Value, 2),
                 D.Var (Solar_Zenith.Value, 3),
                 D.Var (Solar_Azimuth.Value, 4));
            A    : constant D.Dual :=
              (if Ca.V > 0.0 then Ca else D.Const (0.0));
            Dn   : constant D.Dual := D.Var (Dni.Value, 5);
            Dh   : constant D.Dual := D.Var (Dhi.Value, 6);
            Kz3  : constant D.Dual := D.Scale (Zr * Zr * Zr, 1.041);
            Ex   : constant D.Dual :=
              (if Dhi.Value > 0.0
               then ((Dh + Dn) / Dh + Kz3) / (D.Const (1.0) + Kz3)
               else D.Const (1.0));
            K    : constant Coef_Row := Perez_Coef (Bin_Index (Ex.V));
            Dd   : constant D.Dual :=
              Dh
              * D.Var (Airmass_Absolute.Value, 8)
              / D.Var (Dni_Extra.Value, 7);
            F1r  : constant D.Dual :=
              D.Const (K (1)) + D.Scale (Dd, K (2)) + D.Scale (Zr, K (3));
            F1   : constant D.Dual :=
              (if F1r.V >= 0.0 then F1r else D.Const (0.0));
            F2   : constant D.Dual :=
              D.Const (K (4)) + D.Scale (Dd, K (5)) + D.Scale (Zr, K (6));
            Fl85 : constant Real := Math.Cos (Radians (85.0));
            Cz   : constant D.Dual := D.Cos (Zr);
            B    : constant D.Dual :=
              (if Cz.V >= Fl85 then Cz else D.Const (Fl85));
            Hs   : constant D.Dual := D.Scale (D.Rad (Tlt), 0.5);
            Hc   : constant D.Dual := D.Cos (Hs);
            Lo   : constant Real_Array :=
              [0.0, -360.0, 0.0, -360.0, 0.0, 0.0, 0.0, 0.0];
            Hi   : constant Real_Array :=
              [180.0, 360.0, 180.0, 360.0, No_Hi, No_Hi, No_Hi, No_Hi];
            Nm   : constant String :=
              "surface_tilt,surface_azimuth,solar_zenith,solar_azimuth,dni,"
              & "dhi,dni_extra,airmass_absolute";
            V    : constant Real_Array :=
              [Surface_Tilt.Value,
               Surface_Azimuth.Value,
               Solar_Zenith.Value,
               Solar_Azimuth.Value,
               Dni.Value,
               Dhi.Value,
               Dni_Extra.Value,
               Airmass_Absolute.Value];
         begin
            return
              (Ok    => True,
               Value =>
                 (Isotropic   =>
                    Out_Of
                      (Plain.Value.Isotropic,
                       Dh * (D.Const (1.0) - F1) * Hc * Hc,
                       V,
                       S,
                       Lo,
                       Hi,
                       Nm,
                       Dh,
                       6,
                       "dhi",
                       R),
                  Circumsolar =>
                    Out_Of
                      (Plain.Value.Circumsolar,
                       Dh * F1 * A / B,
                       V,
                       S,
                       Lo,
                       Hi,
                       Nm,
                       Dh,
                       6,
                       "dhi",
                       R),
                  Horizon     =>
                    Out_Of
                      (Plain.Value.Horizon,
                       Dh * F2 * D.Sin (D.Rad (Tlt)),
                       V,
                       S,
                       Lo,
                       Hi,
                       Nm,
                       Dh,
                       6,
                       "dhi",
                       R)));
         end;
      end Perez_Components;

      function Beam_Component
        (Surface_Tilt, Surface_Azimuth    : Measured;
         Solar_Zenith, Solar_Azimuth, Dni : Measured;
         R                                : Correlation := No_Correlation)
         return Measured_Result
      is
         Ca : constant D.Dual :=
           Cos_Aoi_D
             (D.Var (Surface_Tilt.Value, 1),
              D.Var (Surface_Azimuth.Value, 2),
              D.Var (Solar_Zenith.Value, 3),
              D.Var (Solar_Azimuth.Value, 4));
         Nd : constant D.Dual := D.Var (Dni.Value, 5);
      begin
         return
           Finish
             (Beam_Component
                (Surface_Tilt.Value,
                 Surface_Azimuth.Value,
                 Solar_Zenith.Value,
                 Solar_Azimuth.Value,
                 Dni.Value),
              (if Ca.V > 0.0 then Nd * Ca else D.Const (0.0) * Nd),
              [Surface_Tilt.Value,
               Surface_Azimuth.Value,
               Solar_Zenith.Value,
               Solar_Azimuth.Value,
               Dni.Value],
              [Surface_Tilt.Std_Dev,
               Surface_Azimuth.Std_Dev,
               Solar_Zenith.Std_Dev,
               Solar_Azimuth.Std_Dev,
               Dni.Std_Dev],
              [0.0, -360.0, 0.0, -360.0, 0.0],
              [180.0, 360.0, 180.0, 360.0, No_Hi],
              "surface_tilt,surface_azimuth,solar_zenith,solar_azimuth,dni",
              Ca,
              3,
              "solar_zenith",
              R);
      end Beam_Component;

      function Hay_Davies_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Dni, Dhi, Dni_Extra                                        : Measured;
         R                                                          :
           Correlation := No_Correlation) return Measured_Result
      is
         Zen : constant D.Dual := D.Var (Solar_Zenith.Value, 3);
         Ca  : constant D.Dual :=
           Cos_Aoi_D
             (D.Var (Surface_Tilt.Value, 1),
              D.Var (Surface_Azimuth.Value, 2),
              Zen,
              D.Var (Solar_Azimuth.Value, 4));
         Ai  : constant D.Dual :=
           D.Var (Dni.Value, 5) / D.Var (Dni_Extra.Value, 7);
         Cz0 : constant D.Dual := D.Cos (D.Rad (Zen));
         Cz  : constant D.Dual :=
           (if Cz0.V > C (0.01745) then Cz0 else D.Const (C (0.01745)));
         Pa  : constant D.Dual := (if Ca.V > 0.0 then Ca else D.Const (0.0));
         Rb  : constant D.Dual := Pa / Cz;
         Cs  : constant D.Dual :=
           D.Cos (D.Scale (D.Rad (D.Var (Surface_Tilt.Value, 1)), 0.5));
      begin
         return
           Finish
             (Hay_Davies_Sky_Diffuse
                (Surface_Tilt.Value,
                 Surface_Azimuth.Value,
                 Solar_Zenith.Value,
                 Solar_Azimuth.Value,
                 Dni.Value,
                 Dhi.Value,
                 Dni_Extra.Value),
              D.Var (Dhi.Value, 6)
              * (Ai * Rb + (D.Const (1.0) - Ai) * (Cs * Cs)),
              [Surface_Tilt.Value,
               Surface_Azimuth.Value,
               Solar_Zenith.Value,
               Solar_Azimuth.Value,
               Dni.Value,
               Dhi.Value,
               Dni_Extra.Value],
              [Surface_Tilt.Std_Dev,
               Surface_Azimuth.Std_Dev,
               Solar_Zenith.Std_Dev,
               Solar_Azimuth.Std_Dev,
               Dni.Std_Dev,
               Dhi.Std_Dev,
               Dni_Extra.Std_Dev],
              [0.0, -360.0, 0.0, -360.0, 0.0, 0.0, 0.0],
              [180.0, 360.0, 180.0, 360.0, No_Hi, No_Hi, No_Hi],
              "surface_tilt,surface_azimuth,solar_zenith,solar_azimuth,dni,"
              & "dhi,dni_extra",
              Ca,
              3,
              "solar_zenith",
              R);
      end Hay_Davies_Sky_Diffuse;

      function Reindl_Sky_Diffuse
        (Surface_Tilt, Surface_Azimuth, Solar_Zenith, Solar_Azimuth : Measured;
         Dni, Ghi, Dhi, Dni_Extra                                   : Measured;
         R                                                          :
           Correlation := No_Correlation) return Measured_Result
      is
         Zen : constant D.Dual := D.Var (Solar_Zenith.Value, 3);
         Tlt : constant D.Dual := D.Var (Surface_Tilt.Value, 1);
         Ca  : constant D.Dual :=
           Cos_Aoi_D
             (Tlt,
              D.Var (Surface_Azimuth.Value, 2),
              Zen,
              D.Var (Solar_Azimuth.Value, 4));
         Dn  : constant D.Dual := D.Var (Dni.Value, 5);
         Gh  : constant D.Dual := D.Var (Ghi.Value, 6);
         Ai  : constant D.Dual := Dn / D.Var (Dni_Extra.Value, 8);
         Cz0 : constant D.Dual := D.Cos (D.Rad (Zen));
         Cz  : constant D.Dual :=
           (if Cz0.V > C (0.01745) then Cz0 else D.Const (C (0.01745)));
         Pa  : constant D.Dual := (if Ca.V > 0.0 then Ca else D.Const (0.0));
         Rb  : constant D.Dual := Pa / Cz;
         F   : constant D.Dual :=
           (if Gh.V > 0.0 then D.Sqrt (Dn * Cz0 / Gh) else D.Const (0.0));
         Hs  : constant D.Dual := D.Scale (D.Rad (Tlt), 0.5);
         Sn  : constant D.Dual := D.Sin (Hs);
         Cs  : constant D.Dual := D.Cos (Hs);
         Raw : constant D.Dual :=
           D.Var (Dhi.Value, 7)
           * (Ai
              * Rb
              + (D.Const (1.0) - Ai)
                * (Cs * Cs)
                * (D.Const (1.0) + F * Sn * Sn * Sn));
      begin
         return
           Finish
             (Reindl_Sky_Diffuse
                (Surface_Tilt.Value,
                 Surface_Azimuth.Value,
                 Solar_Zenith.Value,
                 Solar_Azimuth.Value,
                 Dni.Value,
                 Ghi.Value,
                 Dhi.Value,
                 Dni_Extra.Value),
              (if Raw.V > 0.0 then Raw else D.Const (0.0)),
              [Surface_Tilt.Value,
               Surface_Azimuth.Value,
               Solar_Zenith.Value,
               Solar_Azimuth.Value,
               Dni.Value,
               Ghi.Value,
               Dhi.Value,
               Dni_Extra.Value],
              [Surface_Tilt.Std_Dev,
               Surface_Azimuth.Std_Dev,
               Solar_Zenith.Std_Dev,
               Solar_Azimuth.Std_Dev,
               Dni.Std_Dev,
               Ghi.Std_Dev,
               Dhi.Std_Dev,
               Dni_Extra.Std_Dev],
              [0.0, -360.0, 0.0, -360.0, 0.0, 0.0, 0.0, 0.0],
              [180.0, 360.0, 180.0, 360.0, No_Hi, No_Hi, No_Hi, No_Hi],
              "surface_tilt,surface_azimuth,solar_zenith,solar_azimuth,dni,"
              & "ghi,dhi,dni_extra",
              Ca,
              3,
              "solar_zenith",
              R);
      end Reindl_Sky_Diffuse;
   end Generic_Models;
end Ricemath_Solar.Transposition;
