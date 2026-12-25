with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Solar.Dual;

package body Ricemath_Solar.Iam
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.
   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use Types;
      Rad : constant Real := Real (0.017_453_292_519_943_295);

      function Check (Name : String; V, Lo, Hi : Real) return Error
      renames Types.Check_Range;

      function Fail (E : Error) return Result
      is (False, E);

      function Expm1 (X : Real) return Real;
      --  exp(x)-1 without loss near 0 (Kahan's form).
      function Expm1 (X : Real) return Real is
         U : constant Real := Math.Exp (X);
      begin
         if U = 1.0 then
            return X;
         elsif U - 1.0 = -1.0 then
            return -1.0;
         end if;
         return (U - 1.0) * X / Math.Log (U);
      end Expm1;

      function Ashrae_Iam (Aoi, B0 : Real) return Result is
         E    : constant Error :=
           Check ("aoi", Aoi, 0.0, 180.0) or Check ("b0", B0, 0.0, Real'Last);
         T, S : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Aoi >= 90.0 then
            return Value (0.0);
         end if;
         T := Aoi * Rad;
         S := Math.Sin (T / 2.0);
         return
           Value (Real'Max (1.0 - B0 * (2.0 * (S * S)) / Math.Cos (T), 0.0));
      end Ashrae_Iam;

      function Martin_Ruiz_Iam (Aoi, A_R : Real) return Result is
         E : constant Error :=
           Check ("aoi", Aoi, 0.0, 180.0) or Positive_Value ("a_r", A_R);
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Aoi >= 90.0 then
            return Value (0.0);
         end if;
         return
           Value
             (Expm1 (-(Math.Cos (Aoi * Rad) / A_R)) / Expm1 (-(1.0 / A_R)));
      end Martin_Ruiz_Iam;

      function Physical_Iam
        (Aoi, N, Extinction, Thickness : Real) return Result
      is
         E                                             : constant Error :=
           Check ("aoi", Aoi, 0.0, 180.0)
           or Check ("n", N, 1.0, Real'Last)
           or Check ("extinction", Extinction, 0.0, Real'Last)
           or Check ("thickness", Thickness, 0.0, Real'Last);
         T, Tr, Sm, Sp, Tm, Tp, Rs, Rp, Sh, Absorb, N1 : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Aoi >= 90.0 then
            return Value (0.0);
         elsif Aoi = 0.0 then
            return Value (1.0);
         end if;
         T := Aoi * Rad;
         Tr := Math.Arcsin (Math.Sin (T) / N);
         Sm := Math.Sin (Tr - T);
         Sp := Math.Sin (Tr + T);
         Tm := Math.Tan (Tr - T);
         Tp := Math.Tan (Tr + T);
         Rs := (Sm * Sm) / (Sp * Sp);
         Rp := (Tm * Tm) / (Tp * Tp);
         Sh := Math.Sin (Tr / 2.0);
         Absorb :=
           Math.Exp
             (-(Extinction * Thickness) * (2.0 * (Sh * Sh)) / Math.Cos (Tr));
         N1 := N + 1.0;
         return
           Value (Absorb * (1.0 - (Rs + Rp) / 2.0) * ((N1 * N1) / (4.0 * N)));
      end Physical_Iam;

      function Schlick_Iam (Aoi : Real) return Result is
         E        : constant Error := Check ("aoi", Aoi, 0.0, 180.0);
         S, R, R2 : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Aoi >= 90.0 then
            return Value (0.0);
         end if;
         S := Math.Sin ((Aoi * Rad) / 2.0);
         R := 2.0 * (S * S);
         R2 := R * R;
         return Value (1.0 - R2 * R2 * R);
      end Schlick_Iam;

      function Sapm_Iam (Aoi : Real; B : Coefficients) return Result is
         E : Error := Check ("aoi", Aoi, 0.0, 180.0);
         V : Real := B (6);
      begin
         for C of B loop
            E := E or Check_Finite ("b", C);
         end loop;
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Aoi >= 90.0 then
            return Value (0.0);
         end if;
         for I in reverse 1 .. 5 loop
            V := V * Aoi + B (I);
         end loop;
         return Value (Real'Max (V, 0.0));
      end Sapm_Iam;

      function Table_Iam (Aoi : Real; Angles, Values : Reals) return Result is
         N  : constant Natural := Angles'Length;
         A0 : constant Integer := Angles'First - 1;
         V0 : constant Integer := Values'First - 1;
         E  : Error := Check ("aoi", Aoi, 0.0, 180.0);
         T  : Real;
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         elsif N < 2 then
            return Fail (Invalid ("angles", "needs at least 2 knots"));
         elsif Values'Length /= N then
            return
              Fail (Invalid ("values", "must have the same length as angles"));
         end if;
         for A of Angles loop
            E := E or Check ("angles", A, 0.0, 90.0);
         end loop;
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         for I in 2 .. N loop
            if Angles (A0 + I) <= Angles (A0 + I - 1) then
               return Fail (Invalid ("angles", "must be strictly rising"));
            end if;
         end loop;
         for V of Values loop
            E := E or Check ("values", V, 0.0, Real'Last);
         end loop;
         if E.Kind /= No_Error then
            return Fail (E);
         elsif Aoi <= Angles (A0 + 1) then
            return Value (Values (V0 + 1));
         elsif Aoi >= Angles (A0 + N) then
            return Value (Values (V0 + N));
         end if;
         for I in 2 .. N loop
            if Aoi < Angles (A0 + I) then
               T :=
                 (Aoi - Angles (A0 + I - 1))
                 / (Angles (A0 + I) - Angles (A0 + I - 1));
               return
                 Value
                   (Values (V0 + I - 1)
                    + (Values (V0 + I) - Values (V0 + I - 1)) * T);
            end if;
         end loop;
         return Value (Values (V0 + N));
      end Table_Iam;
      package D is new Ricemath_Solar.Dual.Generic_Dual (Real);
      use M;
      use type D.Dual;

      function Finish
        (Plain  : Result;
         Out_D  : D.Dual;
         V, S   : Real_Array;
         Lo, Hi : Real_Array;
         Names  : String;
         Dec    : D.Dual;
         R      : Correlation) return Measured_Result;

      function Finish
        (Plain  : Result;
         Out_D  : D.Dual;
         V, S   : Real_Array;
         Lo, Hi : Real_Array;
         Names  : String;
         Dec    : D.Dual;
         R      : Correlation) return Measured_Result
      is
         E : constant Error :=
           Check_Std_Dev (S) or Check_Correlation (R, V'Length);
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Gr : constant D.Grad := D.Gradient (Out_D, V'Length);
            Dr : constant D.Grad := D.Gradient (Dec, V'Length);
            G  : constant Real_Array (1 .. V'Length) :=
              Real_Array (Gr (1 .. V'Length));
            Dg : constant Real_Array (1 .. V'Length) :=
              Real_Array (Dr (1 .. V'Length));
            O  : constant Output :=
              Build (V, S, Lo, Hi, G, Names, Plain.Value, R);
            Dv : constant Output := Build (V, S, Lo, Hi, Dg, Names, Dec.V, R);
         begin
            return
              (Ok        => True,
               Out_Value => Seam_Note (O, 1, "aoi", Dec.V, Std_Dev (Dv)));
         end;
      end Finish;

      No_Hi : constant Real := Real'Last;

      function Ashrae_Iam
        (Aoi, B0 : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         A    : constant D.Dual := D.Var (Aoi.Value, 1);
         T    : constant D.Dual := D.Rad (A);
         Raw  : constant D.Dual :=
           D.Const (1.0) - D.Var (B0.Value, 2) * D.Half_Sin_Sq (T) / D.Cos (T);
         Live : constant Boolean := Aoi.Value < 90.0 and then Raw.V >= 0.0;
      begin
         return
           Finish
             (Ashrae_Iam (Aoi.Value, B0.Value),
              (if Live then Raw else D.Const (0.0)),
              [Aoi.Value, B0.Value],
              [Aoi.Std_Dev, B0.Std_Dev],
              [0.0, 0.0],
              [180.0, No_Hi],
              "aoi,b0",
              A - D.Const (90.0),
              R);
      end Ashrae_Iam;

      function Martin_Ruiz_Iam
        (Aoi, A_R : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         A   : constant D.Dual := D.Var (Aoi.Value, 1);
         Ar  : constant D.Dual := D.Var (A_R.Value, 2);
         One : constant D.Dual := D.Const (1.0);
         X   : constant D.Dual := -(D.Cos (D.Rad (A)) / Ar);
         Y   : constant D.Dual := -(One / Ar);
         Raw : constant D.Dual := (D.Exp (X) - One) / (D.Exp (Y) - One);
      begin
         return
           Finish
             (Martin_Ruiz_Iam (Aoi.Value, A_R.Value),
              (if Aoi.Value < 90.0 then Raw else D.Const (0.0)),
              [Aoi.Value, A_R.Value],
              [Aoi.Std_Dev, A_R.Std_Dev],
              [0.0, 0.0],
              [180.0, No_Hi],
              "aoi,a_r",
              A - D.Const (90.0),
              R);
      end Martin_Ruiz_Iam;

      function Physical_Iam
        (Aoi, N, Extinction, Thickness : Measured;
         R                             : Correlation := No_Correlation)
         return Measured_Result
      is
         A     : constant D.Dual := D.Var (Aoi.Value, 1);
         Nd    : constant D.Dual := D.Var (N.Value, 2);
         One   : constant D.Dual := D.Const (1.0);
         T     : constant D.Dual := D.Rad (A);
         Out_D : D.Dual := D.Const (0.0);
      begin
         if Aoi.Value = 0.0 then
            Out_D := One;
         elsif Aoi.Value > 0.0 and then Aoi.Value < 90.0 then
            declare
               Tr : constant D.Dual := D.Arcsin (D.Sin (T) / Nd);
               Sm : constant D.Dual := D.Sin (Tr - T);
               Sp : constant D.Dual := D.Sin (Tr + T);
               Tm : constant D.Dual := D.Tan (Tr - T);
               Tp : constant D.Dual := D.Tan (Tr + T);
               Rs : constant D.Dual := (Sm * Sm) / (Sp * Sp);
               Rp : constant D.Dual := (Tm * Tm) / (Tp * Tp);
               Ab : constant D.Dual :=
                 D.Exp
                   (-(D.Var (Extinction.Value, 3) * D.Var (Thickness.Value, 4))
                    * D.Half_Sin_Sq (Tr)
                    / D.Cos (Tr));
               N1 : constant D.Dual := Nd + One;
            begin
               Out_D :=
                 Ab
                 * (One - D.Scale (Rs + Rp, 0.5))
                 * ((N1 * N1) / D.Scale (Nd, 4.0));
            end;
         end if;
         return
           Finish
             (Physical_Iam
                (Aoi.Value, N.Value, Extinction.Value, Thickness.Value),
              Out_D,
              [Aoi.Value, N.Value, Extinction.Value, Thickness.Value],
              [Aoi.Std_Dev, N.Std_Dev, Extinction.Std_Dev, Thickness.Std_Dev],
              [0.0, 1.0, 0.0, 0.0],
              [180.0, No_Hi, No_Hi, No_Hi],
              "aoi,n,extinction,thickness",
              A - D.Const (90.0),
              R);
      end Physical_Iam;

      function Schlick_Iam
        (Aoi : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         A   : constant D.Dual := D.Var (Aoi.Value, 1);
         H   : constant D.Dual := D.Half_Sin_Sq (D.Rad (A));
         H2  : constant D.Dual := H * H;
         Raw : constant D.Dual := D.Const (1.0) - H2 * H2 * H;
      begin
         return
           Finish
             (Schlick_Iam (Aoi.Value),
              (if Aoi.Value < 90.0 then Raw else D.Const (0.0)),
              [Aoi.Value],
              [Aoi.Std_Dev],
              [0.0],
              [180.0],
              "aoi",
              A - D.Const (90.0),
              R);
      end Schlick_Iam;
   end Generic_Models;
end Ricemath_Solar.Iam;
