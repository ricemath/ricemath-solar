with Ada.Numerics.Generic_Elementary_Functions;
<<<<<<< HEAD
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Solar.Libm;
=======
with Ricemath_Solar.Dual;
>>>>>>> origin/dev-001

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
<<<<<<< HEAD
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
=======
      package D is new Ricemath_Solar.Dual.Generic_Dual (Real);
      use M;
      use type D.Dual;

      No_Hi   : constant Real := Real'Last;
      No_Seam : constant Real := C (1.0E30);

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

      function Input_Error (S : Real_Array; R : Correlation) return Error
      is (Check_Std_Dev (S) or Check_Correlation (R, S'Length));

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

      --  The Clearness_Index dual: min(ghi/(extra*max(cos z,0.065)),1).
      function K_Dual (Ghi, Zenith, Extra : D.Dual) return D.Dual;
      function K_Dual (Ghi, Zenith, Extra : D.Dual) return D.Dual is
         Cz  : constant D.Dual := D.Cos (D.Rad (Zenith));
         Cm  : constant D.Dual :=
           (if Cz.V < C (0.065) then D.Const (C (0.065)) else Cz);
         Raw : constant D.Dual := Ghi / (Extra * Cm);
      begin
         return (if Raw.V > 1.0 then D.Const (1.0) else Raw);
      end K_Dual;

      function Clearness_Index
        (Ghi, Zenith, Dni_Extra : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         G  : constant D.Dual := D.Var (Ghi.Value, 1);
         Z  : constant D.Dual := D.Var (Zenith.Value, 2);
         X  : constant D.Dual := D.Var (Dni_Extra.Value, 3);
         Cz : constant D.Dual := D.Cos (D.Rad (Z));
         Cm : constant D.Dual :=
           (if Cz.V < C (0.065) then D.Const (C (0.065)) else Cz);
      begin
         return
           Finish
             (Clearness_Index (Ghi.Value, Zenith.Value, Dni_Extra.Value),
              K_Dual (G, Z, X),
              [Ghi.Value, Zenith.Value, Dni_Extra.Value],
              [Ghi.Std_Dev, Zenith.Std_Dev, Dni_Extra.Std_Dev],
              [0.0, 0.0, 0.0],
              [No_Hi, 180.0, No_Hi],
              "ghi,zenith,dni_extra",
              G / (X * Cm) - D.Const (1.0),
              1,
              "ghi",
              R);
      end Clearness_Index;

      --  The Erbs diffuse fraction dual and its corner (nearest knot).
      function Erbs_Dual (K : D.Dual) return D.Dual;
      function Erbs_Dual (K : D.Dual) return D.Dual is
         F : D.Dual := D.Const (0.0);
         type Coefficients is array (1 .. 5) of Long_Float;
      begin
         if K.V <= C (0.22) then
            return D.Const (1.0) - D.Scale (K, C (0.09));
         elsif K.V <= C (0.8) then
            for Coef of
              Coefficients'([12.336, -16.638, 4.388, -0.1604, 0.9511])
            loop
               F := F * K + D.Const (C (Coef));
            end loop;
            return F;
         end if;
         return D.Const (C (0.165));
      end Erbs_Dual;

      function Erbs_Corner (K : D.Dual) return D.Dual
      is (if K.V <= C (0.51)
          then K - D.Const (C (0.22))
          else K - D.Const (C (0.8)));

      function Boland_Dual (K, A, B : D.Dual) return D.Dual
      is (D.Const (1.0) / (D.Const (1.0) + D.Exp (A * (K - B))));

      function Orgill_Dual (K : D.Dual) return D.Dual
      is (if K.V < C (0.35)
          then D.Const (1.0) - D.Scale (K, C (0.249))
          elsif K.V <= C (0.75)
          then D.Const (C (1.557)) - D.Scale (K, C (1.84))
          else D.Const (C (0.177)));

      function Orgill_Corner (K : D.Dual) return D.Dual
      is (if K.V < C (0.55)
          then K - D.Const (C (0.35))
          else K - D.Const (C (0.75)));

      function Erbs_Diffuse_Fraction
        (Clearness_Index : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         K : constant D.Dual := D.Var (Clearness_Index.Value, 1);
      begin
         return
           Finish
             (Erbs_Diffuse_Fraction (Clearness_Index.Value),
              Erbs_Dual (K),
              [Clearness_Index.Value],
              [Clearness_Index.Std_Dev],
              [0.0],
              [1.0],
              "clearness_index",
              Erbs_Corner (K),
              1,
              "clearness_index",
              R);
      end Erbs_Diffuse_Fraction;

      function Boland_Diffuse_Fraction
        (Clearness_Index, A, B : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         K : constant D.Dual := D.Var (Clearness_Index.Value, 1);
      begin
         return
           Finish
             (Boland_Diffuse_Fraction
                (Clearness_Index.Value, A.Value, B.Value),
              Boland_Dual (K, D.Var (A.Value, 2), D.Var (B.Value, 3)),
              [Clearness_Index.Value, A.Value, B.Value],
              [Clearness_Index.Std_Dev, A.Std_Dev, B.Std_Dev],
              [0.0, -No_Hi, -No_Hi],
              [1.0, No_Hi, No_Hi],
              "clearness_index,a,b",
              D.Const (No_Seam),
              1,
              "clearness_index",
              R);
      end Boland_Diffuse_Fraction;

      function Orgill_Hollands_Diffuse_Fraction
        (Clearness_Index : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         K : constant D.Dual := D.Var (Clearness_Index.Value, 1);
      begin
         return
           Finish
             (Orgill_Hollands_Diffuse_Fraction (Clearness_Index.Value),
              Orgill_Dual (K),
              [Clearness_Index.Value],
              [Clearness_Index.Std_Dev],
              [0.0],
              [1.0],
              "clearness_index",
              Orgill_Corner (K),
              1,
              "clearness_index",
              R);
      end Orgill_Hollands_Diffuse_Fraction;

      --  The three outputs of a decomposition from the fraction dual F.
      function Parts
        (Plain  : Components_Result;
         F      : D.Dual;
         Ghi, Z : D.Dual;
         V, S   : Real_Array;
         Lo, Hi : Real_Array;
         Names  : String;
         Kdec   : D.Dual;
         R      : Correlation) return Measured_Components;

      function Parts
        (Plain  : Components_Result;
         F      : D.Dual;
         Ghi, Z : D.Dual;
         V, S   : Real_Array;
         Lo, Hi : Real_Array;
         Names  : String;
         Kdec   : D.Dual;
         R      : Correlation) return Measured_Components
      is
         E   : constant Error := Input_Error (S, R);
         One : constant D.Dual := D.Const (1.0);
         Dni : constant D.Dual :=
           (if Z.V < 87.0
            then Ghi * (One - F) / D.Cos (D.Rad (Z))
            else D.Const (0.0));
         Dhi : constant D.Dual := (if Z.V < 87.0 then Ghi * F else Ghi);
         Zd  : constant D.Dual := Z - D.Const (87.0);
         Cut : constant D.Dual :=
           (if abs Zd.V <= abs Kdec.V or else Kdec.V > 1.0E29
            then Zd
            else Kdec);
         Sin : constant Positive := (if Cut.V = Zd.V then 2 else 1);
         Snm : constant String := (if Cut.V = Zd.V then "zenith" else "ghi");
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         return
           (Ok  => True,
            Ghi =>
              Out_Of
                (Plain.Value.Ghi,
                 Ghi,
                 V,
                 S,
                 Lo,
                 Hi,
                 Names,
                 D.Const (No_Seam),
                 1,
                 "ghi",
                 R),
            Dni =>
              Out_Of
                (Plain.Value.Dni, Dni, V, S, Lo, Hi, Names, Cut, Sin, Snm, R),
            Dhi =>
              Out_Of
                (Plain.Value.Dhi, Dhi, V, S, Lo, Hi, Names, Cut, Sin, Snm, R));
      end Parts;

      function Erbs
        (Ghi, Zenith, Dni_Extra : Measured; R : Correlation := No_Correlation)
         return Measured_Components
      is
         G : constant D.Dual := D.Var (Ghi.Value, 1);
         Z : constant D.Dual := D.Var (Zenith.Value, 2);
         K : constant D.Dual := K_Dual (G, Z, D.Var (Dni_Extra.Value, 3));
      begin
         return
           Parts
             (Erbs (Ghi.Value, Zenith.Value, Dni_Extra.Value),
              Erbs_Dual (K),
              G,
              Z,
              [Ghi.Value, Zenith.Value, Dni_Extra.Value],
              [Ghi.Std_Dev, Zenith.Std_Dev, Dni_Extra.Std_Dev],
              [0.0, 0.0, 0.0],
              [No_Hi, 180.0, No_Hi],
              "ghi,zenith,dni_extra",
              D.Const (No_Seam),
              R);
      end Erbs;

      function Boland
        (Ghi, Zenith, Dni_Extra, A, B : Measured;
         R                            : Correlation := No_Correlation)
         return Measured_Components
      is
         G : constant D.Dual := D.Var (Ghi.Value, 1);
         Z : constant D.Dual := D.Var (Zenith.Value, 2);
         K : constant D.Dual := K_Dual (G, Z, D.Var (Dni_Extra.Value, 3));
      begin
         return
           Parts
             (Boland
                (Ghi.Value, Zenith.Value, Dni_Extra.Value, A.Value, B.Value),
              Boland_Dual (K, D.Var (A.Value, 4), D.Var (B.Value, 5)),
              G,
              Z,
              [Ghi.Value, Zenith.Value, Dni_Extra.Value, A.Value, B.Value],
              [Ghi.Std_Dev,
               Zenith.Std_Dev,
               Dni_Extra.Std_Dev,
               A.Std_Dev,
               B.Std_Dev],
              [0.0, 0.0, 0.0, -No_Hi, -No_Hi],
              [No_Hi, 180.0, No_Hi, No_Hi, No_Hi],
              "ghi,zenith,dni_extra,a,b",
              D.Const (No_Seam),
              R);
      end Boland;

      function Orgill_Hollands
        (Ghi, Zenith, Dni_Extra : Measured; R : Correlation := No_Correlation)
         return Measured_Components
      is
         G : constant D.Dual := D.Var (Ghi.Value, 1);
         Z : constant D.Dual := D.Var (Zenith.Value, 2);
         K : constant D.Dual := K_Dual (G, Z, D.Var (Dni_Extra.Value, 3));
      begin
         return
           Parts
             (Orgill_Hollands (Ghi.Value, Zenith.Value, Dni_Extra.Value),
              Orgill_Dual (K),
              G,
              Z,
              [Ghi.Value, Zenith.Value, Dni_Extra.Value],
              [Ghi.Std_Dev, Zenith.Std_Dev, Dni_Extra.Std_Dev],
              [0.0, 0.0, 0.0],
              [No_Hi, 180.0, No_Hi],
              "ghi,zenith,dni_extra",
              D.Const (No_Seam),
              R);
      end Orgill_Hollands;

      function Closure_Dni
        (Ghi, Dhi, Zenith : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         G : constant D.Dual := D.Var (Ghi.Value, 1);
         H : constant D.Dual := D.Var (Dhi.Value, 2);
         Z : constant D.Dual := D.Var (Zenith.Value, 3);
      begin
         return
           Finish
             (Closure_Dni (Ghi.Value, Dhi.Value, Zenith.Value),
              (G - H) / D.Cos (D.Rad (Z)),
              [Ghi.Value, Dhi.Value, Zenith.Value],
              [Ghi.Std_Dev, Dhi.Std_Dev, Zenith.Std_Dev],
              [0.0, 0.0, 0.0],
              [No_Hi, No_Hi, 180.0],
              "ghi,dhi,zenith",
              Z - D.Const (90.0),
              3,
              "zenith",
              R);
      end Closure_Dni;

      function Closure_Ghi
        (Dni, Dhi, Zenith : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         N  : constant D.Dual := D.Var (Dni.Value, 1);
         H  : constant D.Dual := D.Var (Dhi.Value, 2);
         Z  : constant D.Dual := D.Var (Zenith.Value, 3);
         Cz : constant D.Dual := D.Cos (D.Rad (Z));
      begin
         return
           Finish
             (Closure_Ghi (Dni.Value, Dhi.Value, Zenith.Value),
              (if Cz.V > 0.0 then H + N * Cz else H),
              [Dni.Value, Dhi.Value, Zenith.Value],
              [Dni.Std_Dev, Dhi.Std_Dev, Zenith.Std_Dev],
              [0.0, 0.0, 0.0],
              [No_Hi, No_Hi, 180.0],
              "dni,dhi,zenith",
              Z - D.Const (90.0),
              3,
              "zenith",
              R);
      end Closure_Ghi;

      function Closure_Dhi
        (Ghi, Dni, Zenith : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         G  : constant D.Dual := D.Var (Ghi.Value, 1);
         N  : constant D.Dual := D.Var (Dni.Value, 2);
         Z  : constant D.Dual := D.Var (Zenith.Value, 3);
         Cz : constant D.Dual := D.Cos (D.Rad (Z));
      begin
         return
           Finish
             (Closure_Dhi (Ghi.Value, Dni.Value, Zenith.Value),
              (if Cz.V > 0.0 then G - N * Cz else G),
              [Ghi.Value, Dni.Value, Zenith.Value],
              [Ghi.Std_Dev, Dni.Std_Dev, Zenith.Std_Dev],
              [0.0, 0.0, 0.0],
              [No_Hi, No_Hi, 180.0],
              "ghi,dni,zenith",
              Z - D.Const (90.0),
              3,
              "zenith",
              R);
      end Closure_Dhi;

      function Clearsky_Index
        (Ghi, Clearsky_Ghi, Max_Index : Measured;
         R                            : Correlation := No_Correlation)
         return Measured_Result
      is
         G   : constant D.Dual := D.Var (Ghi.Value, 1);
         Cs  : constant D.Dual := D.Var (Clearsky_Ghi.Value, 2);
         Mx  : constant D.Dual := D.Var (Max_Index.Value, 3);
         Raw : constant D.Dual :=
           (if Cs.V = 0.0 then D.Const (0.0) else G / Cs);
      begin
         return
           Finish
             (Clearsky_Index (Ghi.Value, Clearsky_Ghi.Value, Max_Index.Value),
              (if Cs.V = 0.0
               then D.Const (0.0)
               elsif Raw.V > Mx.V
               then Mx
               else Raw),
              [Ghi.Value, Clearsky_Ghi.Value, Max_Index.Value],
              [Ghi.Std_Dev, Clearsky_Ghi.Std_Dev, Max_Index.Std_Dev],
              [0.0, 0.0, 0.0],
              [No_Hi, No_Hi, No_Hi],
              "ghi,clearsky_ghi,max_index",
              (if Cs.V = 0.0 then D.Const (No_Seam) else Raw - Mx),
              1,
              "ghi",
              R);
      end Clearsky_Index;
>>>>>>> origin/dev-001
   end Generic_Models;
end Ricemath_Solar.Decomposition;
