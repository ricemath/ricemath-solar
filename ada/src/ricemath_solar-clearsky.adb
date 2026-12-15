with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Solar.Clearsky
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma
     Suppress (Validity_Check); --  Reject IEEE NaN and infinity as values.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package Wide is new
        Ada.Numerics.Generic_Elementary_Functions (Long_Float);
      function C (V : Long_Float) return Real
      is (Real (V));
      Rad   : constant Long_Float := 0.017453292519943295;
      Clear : constant Error := (Kind => No_Error);
      function Finite (V : Real) return Boolean
      is (V >= -Real'Last and then V <= Real'Last);
      function Check (Name : String; V, Lo, Hi : Real) return Error
      is (if Finite (V) and then V >= Lo and then V <= Hi
          then Clear
          else Invalid (Name, "must be finite and in its stated interval"));
      function Positive_Value (Name : String; V : Real) return Error
      is (if Finite (V) and then V > 0.0
          then Clear
          else Invalid (Name, "must be finite and greater than 0"));
      function "or" (L, R : Error) return Error
      is (if L.Kind /= No_Error then L else R);
      function Haurwitz_Ghi (Zenith : Real) return Result is
         E  : constant Error := Check ("zenith", Zenith, 0.0, 180.0);
         Cz : Long_Float;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         elsif Zenith >= 90.0 then
            return (True, 0.0);
         end if;
         Cz := Wide.Cos (Long_Float (Zenith) * Rad);
         return (True, C (1098.0 * Cz * Wide.Exp (-0.059 / Cz)));
      end Haurwitz_Ghi;
      function Ineichen_Perez
        (Zenith, Air_Mass, Linke_Turbidity, Altitude, Dni_Extra : Real)
         return Components_Result
      is
         E                                                            :
           constant Error :=
             Check ("zenith", Zenith, 0.0, 180.0)
             or Positive_Value ("air_mass", Air_Mass)
             or Check ("linke_turbidity", Linke_Turbidity, 1.0, Real'Last)
             or Check ("altitude", Altitude, -1000.0, 10000.0)
             or Positive_Value ("dni_extra", Dni_Extra);
         Cz, Fh1, Fh2, Cg1, Cg2, Tl1, Ghi, B, Dni1, Q, Dni2, Dni, Dhi : Real;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         elsif Zenith >= 90.0 then
            return (True, (0.0, 0.0, 0.0));
         end if;
         Cz := Math.Cos (Zenith * C (Rad));
         Fh1 := Math.Exp (-Altitude / 8000.0);
         Fh2 := Math.Exp (-Altitude / 1250.0);
         Cg1 := C (5.09E-5) * Altitude + C (0.868);
         Cg2 := C (3.92E-5) * Altitude + C (0.0387);
         Tl1 := Linke_Turbidity - 1.0;
         Ghi :=
           Cg1
           * Dni_Extra
           * Cz
           * Math.Exp (-(Cg2 * Air_Mass * (Fh1 + Fh2 * Tl1)));
         B := C (0.664) + C (0.163) / Fh1;
         Dni1 := B * Dni_Extra * Math.Exp (-(C (0.09) * Air_Mass * Tl1));
         Q :=
           (C (0.1) - C (0.2) * Math.Exp (-Linke_Turbidity))
           / (C (0.1) + C (0.882) / Fh1);
         Dni2 := Ghi * (1.0 - Q) / Cz;
         Dni := (if Dni2 <= Dni1 then Dni2 else Dni1);
         Dhi := (if Dni2 <= Dni1 then Ghi * Q else Ghi - Dni1 * Cz);
         if not Finite (Ghi) or not Finite (Dni) or not Finite (Dhi) then
            return
              (False,
               No_Value_Error
                 ("the result is not a finite value of the type"));
         end if;
         return (True, (Ghi, Dni, Dhi));
      end Ineichen_Perez;
   end Generic_Models;
end Ricemath_Solar.Clearsky;
