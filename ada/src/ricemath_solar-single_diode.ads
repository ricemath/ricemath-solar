--  Current and voltage of a solar module with the single-diode model and the
--  De Soto parameters. Units: A, V, ohm, W/m2, degrees C. A is the modified
--  ideality factor in V. Rsh may be infinite.
--  Invalid_Input: the first input that breaks its rule, in argument order.
--  No_Value: a nonfinite result. The solvers end within 500 steps.

package Ricemath_Solar.Single_Diode
  with SPARK_Mode => Off --  Models use IEEE arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;

      type Desoto_Values is record
         Il  : Real := 0.0;  --  Photocurrent, A.
         I0  : Real := 0.0;  --  Diode saturation current, A.
         A   : Real := 0.0;  --  Modified ideality factor, V.
         Rs  : Real := 0.0;  --  Series resistance, ohm.
         Rsh : Real := 0.0;  --  Shunt resistance, ohm; infinite at S = 0.
      end record;

      type Max_Power_Values is record
         V_Mp        : Real := 0.0;  --  Voltage at maximum power, V.
         I_Mp        : Real := 0.0;  --  Current at maximum power, A.
         P_Mp        : Real := 0.0;  --  Maximum power, W.
         I_Sc        : Real := 0.0;  --  Short-circuit current, A.
         V_Oc        : Real := 0.0;  --  Open-circuit voltage, V.
         Fill_Factor : Real := 0.0;  --  P_Mp / (I_Sc * V_Oc); 0 if that is 0.
      end record;

      type Desoto_Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Desoto_Values;

            when False =>
               Failure : Error;
         end case;
      end record;

      type Max_Power_Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Max_Power_Values;

            when False =>
               Failure : Error;
         end case;
      end record;

      --  Five circuit values at irradiance S (W/m2) and cell temperature
      --  T_Cell (C). Alpha_Sc in A/K, A_Ref in V, Il_Ref and I0_Ref in A,
      --  Rsh_Ref and Rs in ohm, Eg_Ref in eV, Deg_Dt in 1/K.
      --  Errors: s, t_cell (above -273.15), alpha_sc, a_ref, il_ref, i0_ref,
      --  rsh_ref, rs, eg_ref, deg_dt; No_Value if IL < 0.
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
         Deg_Dt : Real) return Desoto_Result;

      --  Module current in A at V (V, at least 0). Errors: v, il, i0, a, rs,
      --  rsh.
      function Current_At_Voltage (V, Il, I0, A, Rs, Rsh : Real) return Result;

      --  Module voltage in V at I (A, in [0, il]). Errors: il, i0, a, rs,
      --  rsh, then i.
      function Voltage_At_Current (I, Il, I0, A, Rs, Rsh : Real) return Result;

      --  Voltage at zero current, V. Errors: il, i0, a, rs, rsh.
      function Open_Circuit_Voltage (Il, I0, A, Rs, Rsh : Real) return Result;

      --  Current at zero voltage, A. Errors: il, i0, a, rs, rsh.
      function Short_Circuit_Current (Il, I0, A, Rs, Rsh : Real) return Result;

      --  Maximum power point with the end points. Errors: il, i0, a, rs, rsh.
      function Max_Power_Point
        (Il, I0, A, Rs, Rsh : Real) return Max_Power_Result;
   end Generic_Models;
end Ricemath_Solar.Single_Diode;
