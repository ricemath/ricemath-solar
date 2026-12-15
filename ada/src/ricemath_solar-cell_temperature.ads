--  Photovoltaic temperature models. Parameters come from the caller.
--  Irradiance is W/m2, temperature is degrees C, and wind is m/s.
--  Optical inputs are fractions. Generic_Models supports both precisions.
--  Loss coefficients are W/(m2 K), with wind terms per m/s.
--  Invalid_Input means a nonfinite input, negative poa, or a condition below.
--  Wind models also reject negative wind. No_Value means a nonfinite result.
--  Inputs are checked in argument order. Delta_T is in C at 1000 W/m2.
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
      --  poa * exp(a + b * wind) + air, in degrees C.
      --  a and b*wind are dimensionless. Errors: the common conditions above.
      function Sandia_Module_Temperature
        (Poa, Air, Wind, A, B : Real) return Result;
      --  Module temperature + poa / 1000 * delta_t, in degrees C.
      --  Errors: the common conditions above.
      function Sandia_Cell_Temperature
        (Poa, Air, Wind, A, B, Delta_T : Real) return Result;
      --  air + poa / (u0 + u1 * wind), in degrees C.
      --  Errors: u1 < 0 or u0 <= 0.
      function Faiman_Temperature
        (Poa, Air, Wind, U0, U1 : Real) return Result;
      --  air + poa * alpha * (1 - eff)
      --  / (u_c + u_v * wind), in degrees C.
      --  Errors: u_v < 0, u_c <= 0, eff outside [0,1), alpha outside [0,1].
      function Pvsyst_Temperature
        (Poa, Air, Wind, U_C, U_V, Eff, Alpha : Real) return Result;
      --  air + (noct - 20) / 800 * poa, in degrees C.
      --  Errors: noct <= 20.
      function Ross_Temperature (Poa, Air, Noct : Real) return Result;
      --  air + poa / 800 * (noct - 20)
      --  * (1 - eff / tau), in degrees C.
      --  Errors: noct <= 20, eff outside [0,1), tau outside (0,1].
      function Noct_Simple_Temperature
        (Poa, Air, Noct, Eff, Tau : Real) return Result;
      --  air + poa * (absorptance - eff)
      --  / (u_const + du_wind * wind), in degrees C.
      --  Errors: du_wind < 0, u_const <= 0, eff outside [0,1),
      --  or absorptance outside (0,1].
      function Generic_Linear_Temperature
        (Poa, Air, Wind, U_Const, Du_Wind, Eff, Absorptance : Real)
         return Result;
   end Generic_Models;
end Ricemath_Solar.Cell_Temperature;
