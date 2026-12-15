with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Solar.Decomposition
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function C (V : Long_Float) return Real
      is (Real (V));
      Rad   : constant Real := C (0.017453292519943295);
      Clear : constant Error := (Kind => No_Error);
      function Finite (V : Real) return Boolean
      is (V >= -Real'Last and then V <= Real'Last);
      function Check (Name : String; V, Lo, Hi : Real) return Error
      is (if Finite (V) and then V >= Lo and then V <= Hi
          then Clear
          else Invalid (Name, "must be finite and in its stated interval"));
      function Check_Finite (Name : String; V : Real) return Error
      is (if Finite (V) then Clear else Invalid (Name, "must be finite"));
      function Positive_Value (Name : String; V : Real) return Error
      is (if Finite (V) and then V > 0.0
          then Clear
          else Invalid (Name, "must be finite and greater than 0"));
      function "or" (L, R : Error) return Error
      is (if L.Kind /= No_Error then L else R);
      function Value (V : Real) return Result
      is (if Finite (V)
          then (True, V)
          else
            (False,
             No_Value_Error ("the result is not a finite value of the type")));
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
   end Generic_Models;
end Ricemath_Solar.Decomposition;
