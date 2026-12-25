with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Solar.Libm;

package body Ricemath_Solar.Decomposition
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function C (V : Long_Float) return Real
      is (Real (V));
      Rad : constant Real := C (0.017453292519943295);
      use Types;
      function Check (Name : String; V, Lo, Hi : Real) return Error
      renames Types.Check_Range;
      function Clearness_Index (Ghi, Zenith, Dni_Extra : Real) return Result is
         E  : constant Error :=
           Check ("ghi", Ghi, 0.0, Real'Last)
           or Check ("zenith", Zenith, 0.0, 180.0)
           or Positive_Value ("dni_extra", Dni_Extra);
         Cz : Real;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         Cz := Real'Max (Math.Cos (Zenith * Rad), C (0.065));
         return Value (Real'Min (Ghi / (Dni_Extra * Cz), 1.0));
      end Clearness_Index;
      function Erbs_Diffuse_Fraction (Clearness_Index : Real) return Result is
         K : constant Real := Clearness_Index;
         E : constant Error := Check ("clearness_index", K, 0.0, 1.0);
         F : Real := 0.0;
         type Coefficients is array (1 .. 5) of Long_Float;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         elsif K <= C (0.22) then
            return Value (1.0 - C (0.09) * K);
         elsif K <= C (0.8) then
            for Coef of
              Coefficients'([12.336, -16.638, 4.388, -0.1604, 0.9511])
            loop
               F := F * K + C (Coef);
            end loop;
            return Value (F);
         end if;
         return Value (C (0.165));
      end Erbs_Diffuse_Fraction;
      function Components
        (Ghi, Zenith : Real; F : Result) return Components_Result;
      function Components
        (Ghi, Zenith : Real; F : Result) return Components_Result
      is
         Dni : Real := 0.0;
         Dhi : Real := Ghi;
      begin
         if not F.Ok then
            return (False, F.Failure);
         end if;
         if Zenith < 87.0 then
            Dni := Ghi * (1.0 - F.Value) / Math.Cos (Zenith * Rad);
            Dhi := Ghi * F.Value;
         end if;
         if not Finite (Dni) or not Finite (Dhi) then
            return (False, Value (Dni + Dhi).Failure);
         end if;
         return (True, (Ghi, Dni, Dhi));
      end Components;
      function Boland_Diffuse_Fraction
        (Clearness_Index, A, B : Real) return Result
      is
         E : constant Error :=
           Check ("clearness_index", Clearness_Index, 0.0, 1.0)
           or Check_Finite ("a", A)
           or Check_Finite ("b", B);
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         return Value (1.0 / (1.0 + Math.Exp (A * (Clearness_Index - B))));
      end Boland_Diffuse_Fraction;
      function Orgill_Hollands_Diffuse_Fraction
        (Clearness_Index : Real) return Result
      is
         K : constant Real := Clearness_Index;
         E : constant Error := Check ("clearness_index", K, 0.0, 1.0);
      begin
         if E.Kind /= No_Error then
            return (False, E);
         elsif K < C (0.35) then
            return Value (1.0 - C (0.249) * K);
         elsif K <= C (0.75) then
            return Value (C (1.557) - C (1.84) * K);
         end if;
         return Value (C (0.177));
      end Orgill_Hollands_Diffuse_Fraction;
      type Fraction_Model is (Erbs_Model, Boland_Model, Orgill_Model);
      function Decompose
        (Ghi, Zenith, Extra : Real;
         Model              : Fraction_Model;
         A                  : Real := 0.0;
         B                  : Real := 0.0) return Components_Result;
      function Decompose
        (Ghi, Zenith, Extra : Real;
         Model              : Fraction_Model;
         A                  : Real := 0.0;
         B                  : Real := 0.0) return Components_Result
      is
         K : constant Result := Clearness_Index (Ghi, Zenith, Extra);
      begin
         if not K.Ok then
            return (False, K.Failure);
         end if;
         return
           Components
             (Ghi,
              Zenith,
              (case Model is
                 when Erbs_Model   => Erbs_Diffuse_Fraction (K.Value),
                 when Boland_Model => Boland_Diffuse_Fraction (K.Value, A, B),
                 when Orgill_Model =>
                   Orgill_Hollands_Diffuse_Fraction (K.Value)));
      end Decompose;
      function Erbs (Ghi, Zenith, Dni_Extra : Real) return Components_Result
      is (Decompose (Ghi, Zenith, Dni_Extra, Erbs_Model));
      function Boland
        (Ghi, Zenith, Dni_Extra, A, B : Real) return Components_Result
      is (Decompose (Ghi, Zenith, Dni_Extra, Boland_Model, A, B));
      function Orgill_Hollands
        (Ghi, Zenith, Dni_Extra : Real) return Components_Result
      is (Decompose (Ghi, Zenith, Dni_Extra, Orgill_Model));
      function Closure_Dni (Ghi, Dhi, Zenith : Real) return Result is
         E : constant Error :=
           Check ("ghi", Ghi, 0.0, Real'Last)
           or Check ("dhi", Dhi, 0.0, Ghi)
           or Check ("zenith", Zenith, 0.0, 180.0);
      begin
         if E.Kind /= No_Error then
            return (False, E);
         elsif Zenith >= 90.0 then
            return
              (False,
               No_Value_Error
                 ("DNI closure requires zenith below 90 degrees"));
         end if;
         return Value ((Ghi - Dhi) / Math.Cos (Zenith * Rad));
      end Closure_Dni;
      function Closure_Ghi (Dni, Dhi, Zenith : Real) return Result is
         E : constant Error :=
           Check ("dni", Dni, 0.0, Real'Last)
           or Check ("dhi", Dhi, 0.0, Real'Last)
           or Check ("zenith", Zenith, 0.0, 180.0);
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         return Value (Dhi + Dni * Real'Max (Math.Cos (Zenith * Rad), 0.0));
      end Closure_Ghi;
      function Closure_Dhi (Ghi, Dni, Zenith : Real) return Result is
         E   : constant Error :=
           Check ("ghi", Ghi, 0.0, Real'Last)
           or Check ("dni", Dni, 0.0, Real'Last)
           or Check ("zenith", Zenith, 0.0, 180.0);
         Dhi : Real;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         Dhi := Ghi - Dni * Real'Max (Math.Cos (Zenith * Rad), 0.0);
         if Dhi < 0.0 then
            return
              (False,
               No_Value_Error ("closure gives negative diffuse irradiance"));
         end if;
         return Value (Dhi);
      end Closure_Dhi;
      function Clearsky_Index
        (Ghi, Clearsky_Ghi, Max_Index : Real) return Result
      is
         E : constant Error :=
           Check ("ghi", Ghi, 0.0, Real'Last)
           or Check ("clearsky_ghi", Clearsky_Ghi, 0.0, Real'Last)
           or Positive_Value ("max_index", Max_Index);
      begin
         if E.Kind /= No_Error then
            return (False, E);
         elsif Clearsky_Ghi = 0.0 then
            return Value (0.0);
         end if;
         return Value (Real'Min (Ghi / Clearsky_Ghi, Max_Index));
      end Clearsky_Index;
      --  DISC (Maxwell 1987, SERI/TR-215-3087, eqs (3-3), (3-8) to (3-17)):
      --  computed in Long_Float, rounded once to Real. Knc starts with 0.866.
      type Poly is array (Positive range <>) of Long_Float;
      function Horner (Coef : Poly; X : Long_Float) return Long_Float;
      function Horner (Coef : Poly; X : Long_Float) return Long_Float is
         T : Long_Float := 0.0;
      begin
         for K of Coef loop
            T := T * X + K;
         end loop;
         return T;
      end Horner;
      function Kn_Value (Kt, Air : Long_Float) return Long_Float;
      function Kn_Value (Kt, Air : Long_Float) return Long_Float is
         Am       : constant Long_Float := Long_Float'Min (Air, 12.0);
         Knc      : constant Long_Float :=
           Horner ([0.000014, -0.000653, 0.0121, -0.122, 0.866], Am);
         A, B, Cc : Long_Float;
      begin
         if Kt <= 0.60 then
            A := Horner ([-2.222, 2.286, -1.56, 0.512], Kt);
            B := Horner ([0.962, 0.370], Kt);
            Cc := Horner ([-2.048, 0.932, -0.280], Kt);
         else
            A := Horner ([11.56, -27.49, 21.77, -5.743], Kt);
            B := Horner ([31.90, 66.05, -118.5, 41.40], Kt);
            Cc := Horner ([73.81, -222.0, 184.2, -47.01], Kt);
         end if;
         return Long_Float'Max (Knc - (A + B * Libm.Exp (Cc * Am)), 0.0);
      end Kn_Value;
      function Disc_Zenith (Zenith : Real) return Error;
      function Disc_Zenith (Zenith : Real) return Error is
         E : constant Error := Check ("zenith", Zenith, 0.0, 90.0);
      begin
         if E.Kind = No_Error and then Zenith >= 90.0 then
            return Invalid ("zenith", "must be below 90 degrees");
         end if;
         return E;
      end Disc_Zenith;
      function Airmass_Kasten1966 (Zenith : Real) return Result is
         E : constant Error := Disc_Zenith (Zenith);
         Z : Long_Float;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         Z := Long_Float (Zenith);
         return
           Value
             (Real
                (1.0
                 / (Ada.Numerics.Long_Elementary_Functions.Cos
                      (Z * 0.017453292519943295)
                    + 0.15
                      * Ada.Numerics.Long_Elementary_Functions."**"
                          (93.885 - Z, -1.253))));
      end Airmass_Kasten1966;
      function Disc_Kn (Kt, Airmass : Real) return Result is
         E : constant Error :=
           Check ("kt", Kt, 0.0, 1.0) or Positive_Value ("airmass", Airmass);
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         return
           Value (Real (Kn_Value (Long_Float (Kt), Long_Float (Airmass))));
      end Disc_Kn;
      function Disc
        (Ghi, Zenith, I0_Normal, Airmass_Absolute : Real) return Result
      is
         E  : constant Error :=
           Check ("ghi", Ghi, 0.0, Real'Last)
           or Disc_Zenith (Zenith)
           or Positive_Value ("i0_normal", I0_Normal)
           or Positive_Value ("airmass_absolute", Airmass_Absolute);
         G  : constant Long_Float := Long_Float (Ghi);
         I0 : constant Long_Float := Long_Float (I0_Normal);
         Kt : Long_Float;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         elsif G = 0.0 then
            return Value (0.0);
         end if;
         Kt :=
           Long_Float'Min
             (G
              / (I0
                 * Ada.Numerics.Long_Elementary_Functions.Cos
                     (Long_Float (Zenith) * 0.017453292519943295)),
              1.0);
         return
           Value (Real (I0 * Kn_Value (Kt, Long_Float (Airmass_Absolute))));
      end Disc;
   end Generic_Models;
end Ricemath_Solar.Decomposition;
