with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Solar.Disc
  with SPARK_Mode => Off --  Models use IEEE arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check);
   pragma Suppress (Overflow_Check); --  Overflow is returned as No_Value.
   package body Generic_Models is
      package Math is new
        Ada.Numerics.Generic_Elementary_Functions (Long_Float);
      use Types;

      type Coefficients is array (Positive range <>) of Long_Float;

      --  Horner evaluation, highest power first.
      function Horner (C : Coefficients; X : Long_Float) return Long_Float;
      function Horner (C : Coefficients; X : Long_Float) return Long_Float is
         T : Long_Float := 0.0;
      begin
         for K of C loop
            T := T * X + K;
         end loop;
         return T;
      end Horner;

      --  Kn = max (Knc - dKn, 0) with the air mass capped at 12.
      function Kn_Fit (Kt, Airmass : Long_Float) return Long_Float;
      function Kn_Fit (Kt, Airmass : Long_Float) return Long_Float is
         Am       : constant Long_Float := Long_Float'Min (Airmass, 12.0);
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
         return Long_Float'Max (Knc - (A + B * Math.Exp (Cc * Am)), 0.0);
      end Kn_Fit;

      Rad : constant Long_Float := Ada.Numerics.Pi / 180.0;

      function Zenith_Check (Zenith : Real) return Error;
      function Zenith_Check (Zenith : Real) return Error is
         E : constant Error := Check_Range ("zenith", Zenith, 0.0, 90.0);
      begin
         if E.Kind = No_Error and then Zenith >= 90.0 then
            return Invalid ("zenith", "must be below 90 degrees");
         end if;
         return E;
      end Zenith_Check;

      function To_Real (V : Long_Float) return Result;
      function To_Real (V : Long_Float) return Result is
      begin
         if V > Long_Float (Real'Last)
           or else V < -Long_Float (Real'Last)
           or else not (V = V)
         then
            return
              (False,
               No_Value_Error
                 ("the result is not a finite value of the type"));
         end if;
         return Value (Real (V));
      end To_Real;

      function Airmass_Kasten1966 (Zenith : Real) return Result is
         E : constant Error := Zenith_Check (Zenith);
         Z : Long_Float;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         Z := Long_Float (Zenith);
         return
           To_Real
             (1.0
              / (Math.Cos (Z * Rad) + 0.15 * Math."**" (93.885 - Z, -1.253)));
      end Airmass_Kasten1966;

      function Disc_Kn (Kt, Airmass : Real) return Result is
         E : constant Error :=
           Check_Range ("kt", Kt, 0.0, 1.0)
           or Positive_Value ("airmass", Airmass);
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         return To_Real (Kn_Fit (Long_Float (Kt), Long_Float (Airmass)));
      end Disc_Kn;

      function Disc
        (Ghi, Zenith, I0_Normal, Airmass_Absolute : Real) return Result
      is
         E  : constant Error :=
           Check_Range ("ghi", Ghi, 0.0, Real'Last)
           or Zenith_Check (Zenith)
           or Positive_Value ("i0_normal", I0_Normal)
           or Positive_Value ("airmass_absolute", Airmass_Absolute);
         G  : Long_Float;
         I0 : Long_Float;
         Kt : Long_Float;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         G := Long_Float (Ghi);
         I0 := Long_Float (I0_Normal);
         if G = 0.0 then
            return Value (0.0);
         end if;
         Kt :=
           Long_Float'Min
             (G / (I0 * Math.Cos (Long_Float (Zenith) * Rad)), 1.0);
         return To_Real (I0 * Kn_Fit (Kt, Long_Float (Airmass_Absolute)));
      end Disc;
   end Generic_Models;
end Ricemath_Solar.Disc;
