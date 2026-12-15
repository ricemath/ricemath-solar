with Ricemath_Solar.Libm;

package body Ricemath_Solar.Cell_Temperature
  with
    SPARK_Mode => Off  --  Models use IEEE float arithmetic and error strings.
is
   --  IEEE nonfinite values must reach the explicit Rust-compatible checks.
   pragma Suppress (Validity_Check);
   pragma Suppress (Range_Check);
   package body Generic_Models is
      C20        : constant Long_Float := 20.0;
      C800       : constant Long_Float := 800.0;
      C1000      : constant Long_Float := 1000.0;
      Min_Normal : constant Real := Real'Scaling (1.0, Real'Machine_Emin - 1);
      type Checks is array (Positive range <>) of Error;
      function Finite (V : Real) return Boolean
      is (V >= -Real'Last and then V <= Real'Last);
      function Check_Finite (Name : String; V : Real) return Error
      is (if Finite (V)
          then (Kind => No_Error)
          else Invalid (Name, "must be finite"));
      function Check_Range (Name : String; V, Lo, Hi : Real) return Error
      is (if Finite (V) and then V >= Lo and then V <= Hi
          then (Kind => No_Error)
          else Invalid (Name, "must be finite and in its stated interval"));
      function Positive_Value (Name : String; V : Real) return Error
      is (if Finite (V) and then V > 0.0
          then (Kind => No_Error)
          else Invalid (Name, "must be finite and greater than 0"));
      function Efficiency (V : Real) return Error
      is (if Finite (V) and then V >= 0.0 and then V < 1.0
          then (Kind => No_Error)
          else
            Invalid
              ("module_efficiency",
               "must be finite and in its stated half-open interval"));
      function First_Error (Items : Checks) return Error;
      function First_Error (Items : Checks) return Error is
      begin
         for Item of Items loop
            if Item.Kind /= No_Error then
               return Item;
            end if;
         end loop;
         return (Kind => No_Error);
      end First_Error;
      function Inputs (Poa, Air, Wind : Real) return Error
      is (First_Error
            ([Check_Range ("poa_global", Poa, 0.0, Real'Last),
              Check_Finite ("temp_air", Air),
              Check_Range ("wind_speed", Wind, 0.0, Real'Last)]));
      function Value (V : Real) return Result
      is (if Finite (V)
          then (Ok => True, Value => V)
          else
            (Ok      => False,
             Failure =>
               No_Value_Error
                 ("the result is not a finite value of the type")));

      function Sandia_Module_Temperature
        (Poa, Air, Wind, A, B : Real) return Result
      is (declare
            E : constant Error :=
              First_Error
                ([Inputs (Poa, Air, Wind),
                  Check_Finite ("a", A),
                  Check_Finite ("b", B)]);
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else
               Value
                 (Poa * Real (Libm.Exp (Long_Float (A + B * Wind))) + Air)));

      function Sandia_Cell_Temperature
        (Poa, Air, Wind, A, B, Delta_T : Real) return Result
      is
         E      : constant Error :=
           First_Error
             ([Inputs (Poa, Air, Wind),
               Check_Finite ("a", A),
               Check_Finite ("b", B),
               Check_Finite ("delta_t", Delta_T)]);
         Module : Result;
      begin
         if E.Kind /= No_Error then
            return (Ok => False, Failure => E);
         end if;
         Module := Sandia_Module_Temperature (Poa, Air, Wind, A, B);
         if not Module.Ok then
            return Module;
         end if;
         return Value (Module.Value + Poa / Real (C1000) * Delta_T);
      end Sandia_Cell_Temperature;

      function Faiman_Temperature (Poa, Air, Wind, U0, U1 : Real) return Result
      is (declare
            E : constant Error :=
              First_Error
                ([Inputs (Poa, Air, Wind),
                  Positive_Value ("u0", U0),
                  Check_Range ("u1", U1, 0.0, Real'Last)]);
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else Value (Air + Poa / (U0 + U1 * Wind))));

      function Pvsyst_Temperature
        (Poa, Air, Wind, U_C, U_V, Eff, Alpha : Real) return Result
      is (declare
            E : constant Error :=
              First_Error
                ([Inputs (Poa, Air, Wind),
                  Positive_Value ("u_c", U_C),
                  Check_Range ("u_v", U_V, 0.0, Real'Last),
                  Efficiency (Eff),
                  Check_Range ("alpha_absorption", Alpha, 0.0, 1.0)]);
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else
               Value (Air + Poa * Alpha * (1.0 - Eff) / (U_C + U_V * Wind))));

      function Ross_Temperature (Poa, Air, Noct : Real) return Result
      is (declare
            E : constant Error :=
              First_Error
                ([Check_Range ("poa_global", Poa, 0.0, Real'Last),
                  Check_Finite ("temp_air", Air),
                  Positive_Value ("noct", Noct - Real (C20))]);
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else Value (Air + (Noct - Real (C20)) / Real (C800) * Poa)));

      function Noct_Simple_Temperature
        (Poa, Air, Noct, Eff, Tau : Real) return Result
      is (declare
            E : constant Error :=
              First_Error
                ([Check_Range ("poa_global", Poa, 0.0, Real'Last),
                  Check_Finite ("temp_air", Air),
                  Positive_Value ("noct", Noct - Real (C20)),
                  Efficiency (Eff),
                  Positive_Value ("transmittance_absorptance", Tau),
                  Check_Range
                    ("transmittance_absorptance", Tau, Min_Normal, 1.0)]);
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else
               Value
                 (Air
                  + Poa
                    / Real (C800)
                    * (Noct - Real (C20))
                    * (1.0 - Eff / Tau))));

      function Generic_Linear_Temperature
        (Poa, Air, Wind, U_Const, Du_Wind, Eff, Absorptance : Real)
         return Result
      is (declare
            E : constant Error :=
              First_Error
                ([Inputs (Poa, Air, Wind),
                  Positive_Value ("u_const", U_Const),
                  Check_Range ("du_wind", Du_Wind, 0.0, Real'Last),
                  Efficiency (Eff),
                  Positive_Value ("absorptance", Absorptance),
                  Check_Range ("absorptance", Absorptance, Min_Normal, 1.0)]);
          begin
            (if E.Kind /= No_Error
             then (Ok => False, Failure => E)
             else
               Value
                 (Air
                  + Poa * (Absorptance - Eff) / (U_Const + Du_Wind * Wind))));
   end Generic_Models;
end Ricemath_Solar.Cell_Temperature;
