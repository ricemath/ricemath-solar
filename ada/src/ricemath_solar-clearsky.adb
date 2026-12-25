with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Solar.Dual;

package body Ricemath_Solar.Clearsky
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package Wide is new
        Ada.Numerics.Generic_Elementary_Functions (Long_Float);
      function C (V : Long_Float) return Real
      is (Real (V));
      Rad : constant Long_Float := 0.017453292519943295;
      use Types;
      function Check (Name : String; V, Lo, Hi : Real) return Error
      renames Types.Check_Range;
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
      package D is new Ricemath_Solar.Dual.Generic_Dual (Real);
      use M;
      use type D.Dual;

      No_Hi : constant Real := Real'Last;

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

      function Haurwitz_Ghi
        (Zenith : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         Z  : constant D.Dual := D.Var (Zenith.Value, 1);
         Cz : constant D.Dual := D.Cos (D.Rad (Z));
      begin
         return
           Finish
             (Haurwitz_Ghi (Zenith.Value),
              (if Zenith.Value >= 90.0
               then D.Const (0.0)
               else
                 D.Scale (Cz * D.Exp (-(D.Const (C (0.059)) / Cz)), 1098.0)),
              [Zenith.Value],
              [Zenith.Std_Dev],
              [0.0],
              [180.0],
              "zenith",
              Z - D.Const (90.0),
              1,
              "zenith",
              R);
      end Haurwitz_Ghi;

      function Ineichen_Perez
        (Zenith, Air_Mass, Linke_Turbidity, Altitude, Dni_Extra : Measured;
         R                                                      :
           Correlation := No_Correlation) return Measured_Components
      is
         E   : constant Error :=
           Check_Std_Dev
             ([Zenith.Std_Dev,
               Air_Mass.Std_Dev,
               Linke_Turbidity.Std_Dev,
               Altitude.Std_Dev,
               Dni_Extra.Std_Dev])
           or Check_Correlation (R, 5);
         Pl  : constant Components_Result :=
           Ineichen_Perez
             (Zenith.Value,
              Air_Mass.Value,
              Linke_Turbidity.Value,
              Altitude.Value,
              Dni_Extra.Value);
         Z   : constant D.Dual := D.Var (Zenith.Value, 1);
         Am  : constant D.Dual := D.Var (Air_Mass.Value, 2);
         Tl  : constant D.Dual := D.Var (Linke_Turbidity.Value, 3);
         Alt : constant D.Dual := D.Var (Altitude.Value, 4);
         Ex  : constant D.Dual := D.Var (Dni_Extra.Value, 5);
         One : constant D.Dual := D.Const (1.0);
         Cz  : constant D.Dual := D.Cos (D.Rad (Z));
         Fh1 : constant D.Dual := D.Exp (-D.Scale (Alt, 1.0 / 8000.0));
         Fh2 : constant D.Dual := D.Exp (-D.Scale (Alt, 1.0 / 1250.0));
         Cg1 : constant D.Dual :=
           D.Scale (Alt, C (5.09E-5)) + D.Const (C (0.868));
         Cg2 : constant D.Dual :=
           D.Scale (Alt, C (3.92E-5)) + D.Const (C (0.0387));
         Tl1 : constant D.Dual := Tl - One;
         Ghi : constant D.Dual :=
           Cg1 * Ex * Cz * D.Exp (-(Cg2 * Am * (Fh1 + Fh2 * Tl1)));
         B   : constant D.Dual :=
           D.Const (C (0.664)) + D.Const (C (0.163)) / Fh1;
         Dn1 : constant D.Dual :=
           B * Ex * D.Exp (-D.Scale (Am * Tl1, C (0.09)));
         Q   : constant D.Dual :=
           (D.Const (C (0.1)) - D.Scale (D.Exp (-Tl), C (0.2)))
           / (D.Const (C (0.1)) + D.Const (C (0.882)) / Fh1);
         Dn2 : constant D.Dual := Ghi * (One - Q) / Cz;
         Low : constant Boolean := Dn2.V <= Dn1.V;
         Dni : constant D.Dual := (if Low then Dn2 else Dn1);
         Dhi : constant D.Dual := (if Low then Ghi * Q else Ghi - Dn1 * Cz);
         Day : constant Boolean := Zenith.Value < 90.0;
         Zd  : constant D.Dual := Z - D.Const (90.0);
         Bd  : constant D.Dual := Dn2 - Dn1;
         Cut : constant D.Dual := (if abs Zd.V <= abs Bd.V then Zd else Bd);
         Sin : constant Positive := (if abs Zd.V <= abs Bd.V then 1 else 2);
         Snm : constant String :=
           (if abs Zd.V <= abs Bd.V then "zenith" else "air_mass");
         Zro : constant D.Dual := D.Const (0.0);
         V   : constant Real_Array :=
           [Zenith.Value,
            Air_Mass.Value,
            Linke_Turbidity.Value,
            Altitude.Value,
            Dni_Extra.Value];
         S   : constant Real_Array :=
           [Zenith.Std_Dev,
            Air_Mass.Std_Dev,
            Linke_Turbidity.Std_Dev,
            Altitude.Std_Dev,
            Dni_Extra.Std_Dev];
         Lo  : constant Real_Array := [0.0, 0.0, 1.0, -1000.0, 0.0];
         Hi  : constant Real_Array := [180.0, No_Hi, No_Hi, 10000.0, No_Hi];
         Nm  : constant String :=
           "zenith,air_mass,linke_turbidity,altitude,dni_extra";
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Pl.Ok then
            return (Ok => False, Failure => Pl.Failure);
         end if;
         return
           (Ok  => True,
            Ghi =>
              Out_Of
                (Pl.Value.Ghi,
                 (if Day then Ghi else Zro),
                 V,
                 S,
                 Lo,
                 Hi,
                 Nm,
                 Zd,
                 1,
                 "zenith",
                 R),
            Dni =>
              Out_Of
                (Pl.Value.Dni,
                 (if Day then Dni else Zro),
                 V,
                 S,
                 Lo,
                 Hi,
                 Nm,
                 Cut,
                 Sin,
                 Snm,
                 R),
            Dhi =>
              Out_Of
                (Pl.Value.Dhi,
                 (if Day then Dhi else Zro),
                 V,
                 S,
                 Lo,
                 Hi,
                 Nm,
                 Cut,
                 Sin,
                 Snm,
                 R));
      end Ineichen_Perez;
   end Generic_Models;
end Ricemath_Solar.Clearsky;
