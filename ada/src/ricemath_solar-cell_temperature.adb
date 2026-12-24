with Ricemath_Solar.Libm;

package body Ricemath_Solar.Cell_Temperature
  with SPARK_Mode => Off --  Models use IEEE arithmetic and error strings.
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Range_Check);
   package body Generic_Models is
      C20        : constant Real := Real (Long_Float'(20.0));
      C800       : constant Real := Real (Long_Float'(800.0));
      C1000      : constant Real := Real (Long_Float'(1000.0));
      Min_Normal : constant Real := Real'Scaling (1.0, Real'Machine_Emin - 1);
      use Types;
      function Efficiency (V : Real) return Error
      is (if Finite (V) and then V >= 0.0 and then V < 1.0
          then Clear
          else
            Invalid
              ("module_efficiency",
               "must be finite and in its stated half-open interval"));
      function Inputs (Poa, Air : Real; Wind : Real := 0.0) return Error
      is ((Check_Range ("poa_global", Poa, 0.0, Real'Last)
           or Check_Finite ("temp_air", Air)
           or Check_Range ("wind_speed", Wind, 0.0, Real'Last)));
      function Sandia
        (Poa, Air, Wind, A, B, Delta_T : Real; Cell : Boolean) return Result
      is (declare
            E      : constant Error :=
              Inputs (Poa, Air, Wind)
              or Check_Finite ("a", A)
              or Check_Finite ("b", B)
              or (if Cell then Check_Finite ("delta_t", Delta_T) else Clear);
            Module : constant Result :=
              (if E.Kind /= No_Error
               then (Ok => False, Failure => E)
               else
                 Value
                   (Poa * Real (Libm.Exp (Long_Float (A + B * Wind))) + Air));
          begin
            (if not Module.Ok or else not Cell
             then Module
             else Value (Module.Value + Poa / C1000 * Delta_T)));
      function Sandia_Module_Temperature
        (Poa, Air, Wind, A, B : Real) return Result
      is (Sandia (Poa, Air, Wind, A, B, 0.0, False));
      function Sandia_Cell_Temperature
        (Poa, Air, Wind, A, B, Delta_T : Real) return Result
      is (Sandia (Poa, Air, Wind, A, B, Delta_T, True));
      function Faiman_Temperature (Poa, Air, Wind, U0, U1 : Real) return Result
      is (declare
            E : constant Error :=
              (Inputs (Poa, Air, Wind)
               or Positive_Value ("u0", U0)
               or Check_Range ("u1", U1, 0.0, Real'Last));
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else Value (Air + Poa / (U0 + U1 * Wind))));
      function Pvsyst_Temperature
        (Poa, Air, Wind, U_C, U_V, Eff, Alpha : Real) return Result
      is (declare
            E : constant Error :=
              (Inputs (Poa, Air, Wind)
               or Positive_Value ("u_c", U_C)
               or Check_Range ("u_v", U_V, 0.0, Real'Last)
               or Efficiency (Eff)
               or Check_Range ("alpha_absorption", Alpha, 0.0, 1.0));
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else
               Value (Air + Poa * Alpha * (1.0 - Eff) / (U_C + U_V * Wind))));
      function Ross_Temperature (Poa, Air, Noct : Real) return Result
      is (declare
            E : constant Error :=
              (Inputs (Poa, Air) or Positive_Value ("noct", Noct - C20));
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else Value (Air + (Noct - C20) / C800 * Poa)));
      function Noct_Simple_Temperature
        (Poa, Air, Noct, Eff, Tau : Real) return Result
      is (declare
            E : constant Error :=
              (Inputs (Poa, Air)
               or Positive_Value ("noct", Noct - C20)
               or Efficiency (Eff)
               or Positive_Value ("transmittance_absorptance", Tau)
               or Check_Range
                    ("transmittance_absorptance", Tau, Min_Normal, 1.0));
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else
               Value (Air + Poa / C800 * (Noct - C20) * (1.0 - Eff / Tau))));
      function Generic_Linear_Temperature
        (Poa, Air, Wind, U0, U1, Eff, Absorp : Real) return Result
      is (declare
            E : constant Error :=
              (Inputs (Poa, Air, Wind)
               or Positive_Value ("u_const", U0)
               or Check_Range ("du_wind", U1, 0.0, Real'Last)
               or Efficiency (Eff)
               or Positive_Value ("absorptance", Absorp)
               or Check_Range ("absorptance", Absorp, Min_Normal, 1.0));
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else Value (Air + Poa * (Absorp - Eff) / (U0 + U1 * Wind))));
      use M;
      No_Lo      : constant Real := Real'First;
      No_Hi      : constant Real := Real'Last;
      Pos_Lo     : constant Real := Min_Normal;

      function Finish
        (Plain           : Result;
         V, S, Lo, Hi, G : Real_Array;
         Names           : String;
         R               : Correlation) return Measured_Result;

      function Finish
        (Plain           : Result;
         V, S, Lo, Hi, G : Real_Array;
         Names           : String;
         R               : Correlation) return Measured_Result
      is
         E : constant Error :=
           Check_Std_Dev (S) or Check_Correlation (R, V'Length);
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         elsif not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         return
           (Ok        => True,
            Out_Value => Build (V, S, Lo, Hi, G, Names, Plain.Value, R));
      end Finish;

      function Sandia_Both
        (Poa, Air, Wind, A, B, Dt : Measured; R : Correlation; Cell : Boolean)
         return Measured_Result;

      function Sandia_Both
        (Poa, Air, Wind, A, B, Dt : Measured; R : Correlation; Cell : Boolean)
         return Measured_Result
      is
         Plain : constant Result :=
           (if Cell
            then
              Sandia_Cell_Temperature
                (Poa.Value, Air.Value, Wind.Value, A.Value, B.Value, Dt.Value)
            else
              Sandia_Module_Temperature
                (Poa.Value, Air.Value, Wind.Value, A.Value, B.Value));
         Ex    : constant Real :=
           Real (Libm.Exp (Long_Float (A.Value + B.Value * Wind.Value)));
         Dd    : constant Real := (if Cell then Dt.Value / C1000 else 0.0);
      begin
         if Cell then
            return
              Finish
                (Plain,
                 [Poa.Value,
                  Air.Value,
                  Wind.Value,
                  A.Value,
                  B.Value,
                  Dt.Value],
                 [Poa.Std_Dev,
                  Air.Std_Dev,
                  Wind.Std_Dev,
                  A.Std_Dev,
                  B.Std_Dev,
                  Dt.Std_Dev],
                 [0.0, No_Lo, 0.0, No_Lo, No_Lo, No_Lo],
                 [No_Hi, No_Hi, No_Hi, No_Hi, No_Hi, No_Hi],
                 [Ex + Dd,
                  1.0,
                  Poa.Value * B.Value * Ex,
                  Poa.Value * Ex,
                  Poa.Value * Wind.Value * Ex,
                  Poa.Value / C1000],
                 "poa_global,temp_air,wind_speed,a,b,delta_t",
                 R);
         end if;
         return
           Finish
             (Plain,
              [Poa.Value, Air.Value, Wind.Value, A.Value, B.Value],
              [Poa.Std_Dev, Air.Std_Dev, Wind.Std_Dev, A.Std_Dev, B.Std_Dev],
              [0.0, No_Lo, 0.0, No_Lo, No_Lo],
              [No_Hi, No_Hi, No_Hi, No_Hi, No_Hi],
              [Ex,
               1.0,
               Poa.Value * B.Value * Ex,
               Poa.Value * Ex,
               Poa.Value * Wind.Value * Ex],
              "poa_global,temp_air,wind_speed,a,b",
              R);
      end Sandia_Both;

      function Sandia_Module_Temperature
        (Poa, Air, Wind, A, B : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is (Sandia_Both (Poa, Air, Wind, A, B, Exact (0.0), R, False));

      function Sandia_Cell_Temperature
        (Poa, Air, Wind, A, B, Delta_T : Measured;
         R                             : Correlation := No_Correlation)
         return Measured_Result
      is (Sandia_Both (Poa, Air, Wind, A, B, Delta_T, R, True));

      function Faiman_Temperature
        (Poa, Air, Wind, U0, U1 : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is
         D : constant Real := U0.Value + U1.Value * Wind.Value;
         Q : constant Real := Poa.Value / (D * D);
      begin
         return
           Finish
             (Faiman_Temperature
                (Poa.Value, Air.Value, Wind.Value, U0.Value, U1.Value),
              [Poa.Value, Air.Value, Wind.Value, U0.Value, U1.Value],
              [Poa.Std_Dev, Air.Std_Dev, Wind.Std_Dev, U0.Std_Dev, U1.Std_Dev],
              [0.0, No_Lo, 0.0, Pos_Lo, 0.0],
              [No_Hi, No_Hi, No_Hi, No_Hi, No_Hi],
              [1.0 / D, 1.0, -Q * U1.Value, -Q, -Q * Wind.Value],
              "poa_global,temp_air,wind_speed,u0,u1",
              R);
      end Faiman_Temperature;

      function Pvsyst_Temperature
        (Poa, Air, Wind, U_C, U_V, Eff, Alpha : Measured;
         R                                    : Correlation := No_Correlation)
         return Measured_Result
      is
         D : constant Real := U_C.Value + U_V.Value * Wind.Value;
         N : constant Real := Poa.Value * Alpha.Value * (1.0 - Eff.Value);
         Q : constant Real := N / (D * D);
      begin
         return
           Finish
             (Pvsyst_Temperature
                (Poa.Value,
                 Air.Value,
                 Wind.Value,
                 U_C.Value,
                 U_V.Value,
                 Eff.Value,
                 Alpha.Value),
              [Poa.Value,
               Air.Value,
               Wind.Value,
               U_C.Value,
               U_V.Value,
               Eff.Value,
               Alpha.Value],
              [Poa.Std_Dev,
               Air.Std_Dev,
               Wind.Std_Dev,
               U_C.Std_Dev,
               U_V.Std_Dev,
               Eff.Std_Dev,
               Alpha.Std_Dev],
              [0.0, No_Lo, 0.0, Pos_Lo, 0.0, 0.0, 0.0],
              [No_Hi, No_Hi, No_Hi, No_Hi, No_Hi, 1.0, 1.0],
              [Alpha.Value * (1.0 - Eff.Value) / D,
               1.0,
               -Q * U_V.Value,
               -Q,
               -Q * Wind.Value,
               -Poa.Value * Alpha.Value / D,
               Poa.Value * (1.0 - Eff.Value) / D],
              "poa_global,temp_air,wind_speed,u_c,u_v,module_efficiency,"
              & "alpha_absorption",
              R);
      end Pvsyst_Temperature;

      function Ross_Temperature
        (Poa, Air, Noct : Measured; R : Correlation := No_Correlation)
         return Measured_Result
      is (Finish
            (Ross_Temperature (Poa.Value, Air.Value, Noct.Value),
             [Poa.Value, Air.Value, Noct.Value],
             [Poa.Std_Dev, Air.Std_Dev, Noct.Std_Dev],
             [0.0, No_Lo, No_Lo],
             [No_Hi, No_Hi, No_Hi],
             [(Noct.Value - C20) / C800, 1.0, Poa.Value / C800],
             "poa_global,temp_air,noct",
             R));

      function Noct_Simple_Temperature
        (Poa, Air, Noct, Eff, Tau : Measured;
         R                        : Correlation := No_Correlation)
         return Measured_Result
      is
         K : constant Real := Noct.Value - C20;
         F : constant Real := 1.0 - Eff.Value / Tau.Value;
      begin
         return
           Finish
             (Noct_Simple_Temperature
                (Poa.Value, Air.Value, Noct.Value, Eff.Value, Tau.Value),
              [Poa.Value, Air.Value, Noct.Value, Eff.Value, Tau.Value],
              [Poa.Std_Dev,
               Air.Std_Dev,
               Noct.Std_Dev,
               Eff.Std_Dev,
               Tau.Std_Dev],
              [0.0, No_Lo, No_Lo, 0.0, Min_Normal],
              [No_Hi, No_Hi, No_Hi, 1.0, 1.0],
              [K * F / C800,
               1.0,
               Poa.Value * F / C800,
               -Poa.Value * K / (C800 * Tau.Value),
               Poa.Value * K * Eff.Value / (C800 * Tau.Value * Tau.Value)],
              "poa_global,temp_air,noct,module_efficiency,"
              & "transmittance_absorptance",
              R);
      end Noct_Simple_Temperature;

      function Generic_Linear_Temperature
        (Poa, Air, Wind, U0, U1, Eff, Absorp : Measured;
         R                                   : Correlation := No_Correlation)
         return Measured_Result
      is
         D : constant Real := U0.Value + U1.Value * Wind.Value;
         X : constant Real := Absorp.Value - Eff.Value;
         Q : constant Real := Poa.Value * X / (D * D);
      begin
         return
           Finish
             (Generic_Linear_Temperature
                (Poa.Value,
                 Air.Value,
                 Wind.Value,
                 U0.Value,
                 U1.Value,
                 Eff.Value,
                 Absorp.Value),
              [Poa.Value,
               Air.Value,
               Wind.Value,
               U0.Value,
               U1.Value,
               Eff.Value,
               Absorp.Value],
              [Poa.Std_Dev,
               Air.Std_Dev,
               Wind.Std_Dev,
               U0.Std_Dev,
               U1.Std_Dev,
               Eff.Std_Dev,
               Absorp.Std_Dev],
              [0.0, No_Lo, 0.0, Pos_Lo, 0.0, 0.0, Min_Normal],
              [No_Hi, No_Hi, No_Hi, No_Hi, No_Hi, 1.0, 1.0],
              [X / D,
               1.0,
               -Q * U1.Value,
               -Q,
               -Q * Wind.Value,
               -Poa.Value / D,
               Poa.Value / D],
              "poa_global,temp_air,wind_speed,u_const,du_wind,"
              & "module_efficiency,absorptance",
              R);
      end Generic_Linear_Temperature;
   end Generic_Models;
end Ricemath_Solar.Cell_Temperature;
