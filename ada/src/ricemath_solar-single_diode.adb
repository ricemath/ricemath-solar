with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Solar.Single_Diode
  with SPARK_Mode => Off --  Models use IEEE arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check);
   pragma Suppress (Overflow_Check); --  Overflow is returned as No_Value.
   package body Generic_Models is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use Types;

      S_Ref     : constant Real := 1000.0;
      T_Ref     : constant Real := 25.0;
      Kelvin    : constant Real := Real (Long_Float'(273.15));
      K_Ev      : constant Real :=
        Real (Long_Float'(1.380_649E-23 / 1.602_176_634E-19));
      Max_Steps : constant := 500;

      function Two return Real
      is (2.0);
      --  Not static, so that the infinity below is made at run time.
      function Infinity return Real
      is (Real'Last * Two);

      function Is_Nan (X : Real) return Boolean
      is (not (X = X));

      function Expm1 (X : Real) return Real;
      function Expm1 (X : Real) return Real is
         U : constant Real := Math.Exp (X);
      begin
         if U = 1.0 then
            return X;
         elsif U - 1.0 = -1.0 then
            return -1.0;
         elsif U > Real'Last then
            return U;
         end if;
         return (U - 1.0) * X / Math.Log (U);
      end Expm1;

      function Ln1p (X : Real) return Real;
      function Ln1p (X : Real) return Real is
         U : constant Real := 1.0 + X;
      begin
         if U = 1.0 then
            return X;
         end if;
         return Math.Log (U) * X / (U - 1.0);
      end Ln1p;

      function Shunt (Name : String; Rsh : Real) return Error
      is (if Rsh > 0.0
          then Clear
          else Invalid (Name, "must be greater than 0 (infinite is allowed)"));

      function Circuit_Check (Il, I0, A, Rs, Rsh : Real) return Error
      is (Check_Range ("il", Il, 0.0, Real'Last)
          or Positive_Value ("i0", I0)
          or Positive_Value ("a", A)
          or Check_Range ("rs", Rs, 0.0, Real'Last)
          or Shunt ("rsh", Rsh));

      type Circuit is record
         Il, I0, A, Rs, Inv_Rsh : Real;
      end record;

      function Make (Il, I0, A, Rs, Rsh : Real) return Circuit
      is (Il, I0, A, Rs, 1.0 / Rsh);

      function Cur (C : Circuit; W : Real) return Real
      is (C.Il - C.I0 * Expm1 (W / C.A) - W * C.Inv_Rsh);

      function D_Cur (C : Circuit; W : Real) return Real
      is (-(C.I0 / C.A) * Math.Exp (W / C.A) - C.Inv_Rsh);

      function Volt (C : Circuit; W : Real) return Real
      is (W - Cur (C, W) * C.Rs);

      function D_Volt (C : Circuit; W : Real) return Real
      is (1.0 - D_Cur (C, W) * C.Rs);

      function D2_Cur (C : Circuit; W : Real) return Real
      is (-(C.I0 / (C.A * C.A)) * Math.Exp (W / C.A));

      type Pair is record
         F, Df : Real;
      end record;

      generic
         with function Fn (W : Real) return Pair;
      function Solve (Lo_In, Hi_In : Real) return Real;

      function Solve (Lo_In, Hi_In : Real) return Real is
         Lo                       : Real := Lo_In;
         Hi                       : Real := Hi_In;
         W                        : Real := Hi_In;
         Width_Before             : Real := Hi_In - Lo_In;
         Width, Mid, Newton, Next : Real;
         P                        : Pair;
         Ok                       : Boolean;
      begin
         if Is_Nan (Hi) or else Hi <= Lo then
            return Lo;
         end if;
         for Step in 0 .. Max_Steps - 1 loop
            P := Fn (W);
            if P.F = 0.0 then
               return W;
            end if;
            if P.F > 0.0 or else Is_Nan (P.F) then
               Hi := W;
            else
               Lo := W;
            end if;
            Width := Hi - Lo;
            Mid := Lo + Width * 0.5;
            if Mid <= Lo or else Mid >= Hi then
               return Mid;
            end if;
            Newton := W - P.F / P.Df;
            Ok :=
              Finite (Newton)
              and then Newton > Lo
              and then Newton < Hi
              and then not (Step mod 2 = 1
                            and then Width > Width_Before * 0.5);
            if Step mod 2 = 1 then
               Width_Before := Width;
            end if;
            Next := (if Ok then Newton else Mid);
            if Ok and then abs (Next - W) <= Real'Epsilon * 2.0 * abs Next then
               return Next;
            end if;
            W := Next;
         end loop;
         return W;
      end Solve;

      function W_Oc (C : Circuit) return Real;
      function W_Oc (C : Circuit) return Real is
         function F (W : Real) return Pair
         is ((-Cur (C, W), -D_Cur (C, W)));
         function S is new Solve (F);
      begin
         return S (0.0, C.A * Ln1p (C.Il / C.I0));
      end W_Oc;

      function W_Sc (C : Circuit) return Real;
      function W_Sc (C : Circuit) return Real is
         function F (W : Real) return Pair
         is ((Volt (C, W), D_Volt (C, W)));
         function S is new Solve (F);
      begin
         return S (0.0, C.Il * C.Rs);
      end W_Sc;

      function No_Finite return Error
      is (No_Value_Error ("the result is not a finite value of the type"));

      function Fail (E : Error) return Result
      is (False, E);

      function Desoto_Parameters
        (S,
         T_Cell,
         Alpha_Sc,
         A_Ref,
         Il_Ref,
         I0_Ref,
         Rsh_Ref,
         Rs,
         Eg_Ref,
         Deg_Dt : Real) return Desoto_Result
      is
         E                                         : constant Error :=
           Check_Range ("s", S, 0.0, Real'Last)
           or Check_Range ("t_cell", T_Cell, -Kelvin + 1.0E-6, Real'Last)
           or Check_Finite ("alpha_sc", Alpha_Sc)
           or Positive_Value ("a_ref", A_Ref)
           or Check_Range ("il_ref", Il_Ref, 0.0, Real'Last)
           or Positive_Value ("i0_ref", I0_Ref)
           or Shunt ("rsh_ref", Rsh_Ref)
           or Check_Range ("rs", Rs, 0.0, Real'Last)
           or Positive_Value ("eg_ref", Eg_Ref)
           or Check_Finite ("deg_dt", Deg_Dt);
         Dt, T_K, T_Ref_K, Il, Eg, Ratio, Expo, I0 : Real;
         Out_Value                                 : Desoto_Values;
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         Dt := T_Cell - T_Ref;
         T_K := T_Cell + Kelvin;
         T_Ref_K := T_Ref + Kelvin;
         Il := S / S_Ref * (Il_Ref + Alpha_Sc * Dt);
         if Il < 0.0 then
            return (False, No_Value_Error ("the photocurrent is below 0"));
         end if;
         Eg := Eg_Ref * (1.0 + Deg_Dt * Dt);
         Ratio := T_K / T_Ref_K;
         Expo := (Eg_Ref / T_Ref_K - Eg / T_K) / K_Ev;
         I0 := I0_Ref * Ratio * Ratio * Ratio * Math.Exp (Expo);
         Out_Value.Rs := Rs;
         Out_Value.Rsh := (if S = 0.0 then Infinity else Rsh_Ref * S_Ref / S);
         Out_Value.A := A_Ref * Ratio;
         if not (Finite (Il)
                 and then Finite (I0)
                 and then Finite (Out_Value.A))
         then
            return (False, No_Finite);
         end if;
         Out_Value.Il := Il;
         Out_Value.I0 := I0;
         return (True, Out_Value);
      end Desoto_Parameters;

      function Current_At_Voltage (V, Il, I0, A, Rs, Rsh : Real) return Result
      is
         E : constant Error :=
           Check_Range ("v", V, 0.0, Real'Last)
           or Circuit_Check (Il, I0, A, Rs, Rsh);
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         declare
            C : constant Circuit := Make (Il, I0, A, Rs, Rsh);
            function F (W : Real) return Pair
            is ((Volt (C, W) - V, D_Volt (C, W)));
            function S is new Solve (F);
         begin
            return Value (Cur (C, S (0.0, V + Il * Rs)));
         end;
      end Current_At_Voltage;

      function Voltage_At_Current (I, Il, I0, A, Rs, Rsh : Real) return Result
      is
         E : constant Error :=
           Circuit_Check (Il, I0, A, Rs, Rsh) or Check_Range ("i", I, 0.0, Il);
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         declare
            C   : constant Circuit := Make (Il, I0, A, Rs, Rsh);
            Gap : constant Real := Il - I;
            function F (W : Real) return Pair
            is ((C.I0 * Expm1 (W / C.A) + W * C.Inv_Rsh - Gap, -D_Cur (C, W)));
            function S is new Solve (F);
         begin
            return Value (S (0.0, W_Oc (C)) - I * Rs);
         end;
      end Voltage_At_Current;

      function Open_Circuit_Voltage (Il, I0, A, Rs, Rsh : Real) return Result
      is
         E : constant Error := Circuit_Check (Il, I0, A, Rs, Rsh);
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         return Value (W_Oc (Make (Il, I0, A, Rs, Rsh)));
      end Open_Circuit_Voltage;

      function Short_Circuit_Current (Il, I0, A, Rs, Rsh : Real) return Result
      is
         E : constant Error := Circuit_Check (Il, I0, A, Rs, Rsh);
      begin
         if E.Kind /= No_Error then
            return Fail (E);
         end if;
         declare
            C : constant Circuit := Make (Il, I0, A, Rs, Rsh);
         begin
            return Value (Cur (C, W_Sc (C)));
         end;
      end Short_Circuit_Current;

      function Max_Power_Point
        (Il, I0, A, Rs, Rsh : Real) return Max_Power_Result
      is
         E : constant Error := Circuit_Check (Il, I0, A, Rs, Rsh);
      begin
         if E.Kind /= No_Error then
            return (False, E);
         end if;
         declare
            C       : constant Circuit := Make (Il, I0, A, Rs, Rsh);
            W_Short : constant Real := W_Sc (C);
            W_Open  : constant Real := W_Oc (C);
            function F (W : Real) return Pair;
            function F (W : Real) return Pair is
               I   : constant Real := Cur (C, W);
               Di  : constant Real := D_Cur (C, W);
               V   : constant Real := Volt (C, W);
               Dv  : constant Real := D_Volt (C, W);
               D2i : constant Real := D2_Cur (C, W);
            begin
               return
                 (-(Di * V + I * Dv),
                  -(D2i * V + 2.0 * Di * Dv - I * D2i * C.Rs));
            end F;
            function S is new Solve (F);
            W_Mp    : constant Real := S (W_Short, W_Open);
            R       : Max_Power_Values;
            Denom   : Real;
         begin
            R.I_Mp := Cur (C, W_Mp);
            R.V_Mp := Volt (C, W_Mp);
            R.I_Sc := Cur (C, W_Short);
            R.V_Oc := Volt (C, W_Open);
            R.P_Mp := R.I_Mp * R.V_Mp;
            Denom := R.I_Sc * R.V_Oc;
            R.Fill_Factor := (if Denom > 0.0 then R.P_Mp / Denom else 0.0);
            if not (Finite (R.V_Mp)
                    and then Finite (R.I_Mp)
                    and then Finite (R.P_Mp)
                    and then Finite (R.I_Sc)
                    and then Finite (R.V_Oc)
                    and then Finite (R.Fill_Factor))
            then
               return (False, No_Finite);
            end if;
            return (True, R);
         end;
      end Max_Power_Point;
   end Generic_Models;
end Ricemath_Solar.Single_Diode;
