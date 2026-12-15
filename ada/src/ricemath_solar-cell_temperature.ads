--  Photovoltaic temperature models. Parameters come from the caller.
--  Generic_Models supports Float and Long_Float; tests instantiate both.
--  Sandia currently rounds the Long_Float libm Exp helper to Real.
--  A native Float expf helper is still needed for exact Rust f32 bit parity.

package Ricemath_Solar.Cell_Temperature
  with
    SPARK_Mode => Off  --  Models use IEEE float arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;

      --  poa_global * exp(a + b * wind_speed) + temp_air, in degrees C.
      --  Irradiance is W/m2; wind is m/s; a and b*wind are dimensionless.
      --  Invalid_Input: negative irradiance or wind, or a nonfinite input.
      --  No_Value: the computed temperature is nonfinite.
      function Sandia_Module_Temperature
        (Poa_Global, Temp_Air, Wind_Speed, A, B : Real) return Result;

      --  Module temperature + poa_global / 1000 * delta_t, in degrees C.
      --  Irradiance is W/m2; wind is m/s; delta_t is degrees C at 1000 W/m2.
      --  Invalid_Input: same as module, or nonfinite delta_t.
      --  No_Value: the module or cell temperature is nonfinite.
      function Sandia_Cell_Temperature
        (Poa_Global, Temp_Air, Wind_Speed, A, B, Delta_T : Real) return Result;

      --  temp_air + poa_global / (u0 + u1 * wind_speed), in degrees C.
      --  Irradiance is W/m2; wind is m/s; loss is W/(m2 K).
      --  Invalid_Input: nonfinite inputs, negative irradiance, wind or u1,
      --  or u0 <= 0. No_Value: a nonfinite result.
      function Faiman_Temperature
        (Poa_Global, Temp_Air, Wind_Speed, U0, U1 : Real) return Result;

      --  temp_air + poa_global * alpha_absorption * (1 - module_efficiency)
      --  / (u_c + u_v * wind_speed), in degrees C. Irradiance is W/m2;
      --  Wind is m/s; loss is W/(m2 K).
      --  Efficiency and absorption are fractions.
      --  Invalid_Input: nonfinite inputs, negative irradiance, wind or u_v,
      --  u_c <= 0, efficiency outside [0,1), or absorption outside [0,1].
      --  No_Value: a nonfinite result.
      function Pvsyst_Temperature
        (Poa_Global,
         Temp_Air,
         Wind_Speed,
         U_C,
         U_V,
         Module_Efficiency,
         Alpha_Absorption : Real) return Result;

      --  temp_air + (noct - 20) / 800 * poa_global, in degrees C.
      --  Irradiance is W/m2; noct is degrees C.
      --  Invalid_Input: nonfinite inputs, negative irradiance or noct <= 20.
      --  No_Value: a nonfinite result.
      function Ross_Temperature
        (Poa_Global, Temp_Air, Noct : Real) return Result;

      --  temp_air + poa_global / 800 * (noct - 20)
      --  * (1 - module_efficiency / transmittance_absorptance), in degrees C.
      --  Irradiance is W/m2; noct is degrees C; optical inputs are fractions.
      --  Invalid_Input: nonfinite inputs, negative irradiance, noct <= 20,
      --  efficiency outside [0,1), or optical product outside (0,1].
      --  No_Value: a nonfinite result.
      function Noct_Simple_Temperature
        (Poa_Global,
         Temp_Air,
         Noct,
         Module_Efficiency,
         Transmittance_Absorptance : Real) return Result;

      --  temp_air + poa_global * (absorptance - module_efficiency)
      --  / (u_const + du_wind * wind_speed), in degrees C.
      --  Irradiance is W/m2; wind is m/s; loss is W/(m2 K).
      --  Optical inputs are fractions.
      --  Invalid_Input: nonfinite inputs, negative irradiance, wind, du_wind,
      --  u_const <= 0, efficiency outside [0,1), absorptance outside (0,1].
      --  No_Value: a nonfinite result.
      function Generic_Linear_Temperature
        (Poa_Global,
         Temp_Air,
         Wind_Speed,
         U_Const,
         Du_Wind,
         Module_Efficiency,
         Absorptance : Real) return Result;
   end Generic_Models;

end Ricemath_Solar.Cell_Temperature;
