with Ada.Numerics.Generic_Elementary_Functions;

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
   end Generic_Models;
end Ricemath_Solar.Iam;
