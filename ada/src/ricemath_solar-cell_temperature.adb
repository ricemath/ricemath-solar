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
      function Value (V : Real) return Result
      is (if Finite (V)
          then (Ok => True, Value => V)
          else
            (Ok      => False,
             Failure =>
               No_Value_Error
                 ("the result is not a finite value of the type")));

      type Model is
        (Module_Model, Cell_Model, Faiman, Pvsyst, Ross, Noct, Linear);
      type Args is array (Positive range <>) of Real;
      function Parameters (N : Model; A : Args) return Error
      is (First_Error
            ((case N is
                when Module_Model | Cell_Model =>
                  [Check_Finite ("a", A (4)),
                   Check_Finite ("b", A (5)),
                   (if N = Cell_Model
                    then Check_Finite ("delta_t", A (6))
                    else (Kind => No_Error))],
                when Faiman                    =>
                  [Positive_Value ("u0", A (4)),
                   Check_Range ("u1", A (5), 0.0, Real'Last)],
                when Pvsyst                    =>
                  [Positive_Value ("u_c", A (4)),
                   Check_Range ("u_v", A (5), 0.0, Real'Last),
                   Efficiency (A (6)),
                   Check_Range ("alpha_absorption", A (7), 0.0, 1.0)],
                when Ross | Noct               =>
                  [Positive_Value ("noct", A (3) - Real (C20)),
                   (if N = Noct
                    then Efficiency (A (4))
                    else (Kind => No_Error)),
                   (if N = Noct
                    then Positive_Value ("transmittance_absorptance", A (5))
                    else (Kind => No_Error)),
                   (if N = Noct
                    then
                      Check_Range
                        ("transmittance_absorptance", A (5), Min_Normal, 1.0)
                    else (Kind => No_Error))],
                when Linear                    =>
                  [Positive_Value ("u_const", A (4)),
                   Check_Range ("du_wind", A (5), 0.0, Real'Last),
                   Efficiency (A (6)),
                   Positive_Value ("absorptance", A (7)),
                   Check_Range ("absorptance", A (7), Min_Normal, 1.0)])));
      function Calculate (N : Model; A : Args) return Result;
      function Calculate (N : Model; A : Args) return Result is
         Module : Result;
      begin
         case N is
            when Module_Model | Cell_Model =>
               Module :=
                 Value
                   (A (1)
                    * Real (Libm.Exp (Long_Float (A (4) + A (5) * A (3))))
                    + A (2));
               if N = Module_Model or else not Module.Ok then
                  return Module;
               end if;
               return Value (Module.Value + A (1) / Real (C1000) * A (6));

            when Faiman                    =>
               return Value (A (2) + A (1) / (A (4) + A (5) * A (3)));

            when Pvsyst                    =>
               return
                 Value
                   (A (2)
                    + A (1) * A (7) * (1.0 - A (6)) / (A (4) + A (5) * A (3)));

            when Ross                      =>
               return
                 Value (A (2) + (A (3) - Real (C20)) / Real (C800) * A (1));

            when Noct                      =>
               return
                 Value
                   (A (2)
                    + A (1)
                      / Real (C800)
                      * (A (3) - Real (C20))
                      * (1.0 - A (4) / A (5)));

            when Linear                    =>
               return
                 Value
                   (A (2) + A (1) * (A (7) - A (6)) / (A (4) + A (5) * A (3)));
         end case;
      end Calculate;
      function Evaluate (N : Model; A : Args) return Result;
      function Evaluate (N : Model; A : Args) return Result is
         E : constant Error :=
           First_Error
             ([Check_Range ("poa_global", A (1), 0.0, Real'Last),
               Check_Finite ("temp_air", A (2)),
               (if N in Ross | Noct
                then (Kind => No_Error)
                else Check_Range ("wind_speed", A (3), 0.0, Real'Last)),
               Parameters (N, A)]);
      begin
         return
           (if E.Kind /= No_Error
            then (Ok => False, Failure => E)
            else Calculate (N, A));
      end Evaluate;
      function Sandia_Module_Temperature
        (Poa_Global, Temp_Air, Wind_Speed, A, B : Real) return Result
      is (Evaluate (Module_Model, [Poa_Global, Temp_Air, Wind_Speed, A, B]));
      function Sandia_Cell_Temperature
        (Poa_Global, Temp_Air, Wind_Speed, A, B, Delta_T : Real) return Result
      is (Evaluate
            (Cell_Model, [Poa_Global, Temp_Air, Wind_Speed, A, B, Delta_T]));
      function Faiman_Temperature
        (Poa_Global, Temp_Air, Wind_Speed, U0, U1 : Real) return Result
      is (Evaluate (Faiman, [Poa_Global, Temp_Air, Wind_Speed, U0, U1]));
      function Pvsyst_Temperature
        (Poa_Global,
         Temp_Air,
         Wind_Speed,
         U_C,
         U_V,
         Module_Efficiency,
         Alpha_Absorption : Real) return Result
      is (Evaluate
            (Pvsyst,
             [Poa_Global,
              Temp_Air,
              Wind_Speed,
              U_C,
              U_V,
              Module_Efficiency,
              Alpha_Absorption]));
      function Ross_Temperature
        (Poa_Global, Temp_Air, Noct : Real) return Result
      is (Evaluate (Ross, [Poa_Global, Temp_Air, Noct]));
      function Noct_Simple_Temperature
        (Poa_Global,
         Temp_Air,
         Noct,
         Module_Efficiency,
         Transmittance_Absorptance : Real) return Result
      is (Evaluate
            (Noct,
             [Poa_Global,
              Temp_Air,
              Noct,
              Module_Efficiency,
              Transmittance_Absorptance]));
      function Generic_Linear_Temperature
        (Poa_Global,
         Temp_Air,
         Wind_Speed,
         U_Const,
         Du_Wind,
         Module_Efficiency,
         Absorptance : Real) return Result
      is (Evaluate
            (Linear,
             [Poa_Global,
              Temp_Air,
              Wind_Speed,
              U_Const,
              Du_Wind,
              Module_Efficiency,
              Absorptance]));
   end Generic_Models;
end Ricemath_Solar.Cell_Temperature;
