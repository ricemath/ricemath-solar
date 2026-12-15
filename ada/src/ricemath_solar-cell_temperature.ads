--  Units: W/m2, degrees C, m/s, and optical fractions.
--  Loss coefficients are W/(m2 K), with wind terms per m/s.
--  Invalid_Input: nonfinite inputs, negative poa or wind, or conditions below.
--  Inputs are checked in argument order. No_Value: a nonfinite result.
--  Float Sandia rounds binary64 Exp; native expf bit parity is pending.

package Ricemath_Solar.Cell_Temperature
  with SPARK_Mode => Off --  Models use IEEE arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;
      --  Shared input checks and finite-result conversion for model packages.
      function Finite (V : Real) return Boolean;
      function Check_Finite (Name : String; V : Real) return Error;
      function Check_Range (Name : String; V, Lo, Hi : Real) return Error;
      function Positive_Value (Name : String; V : Real) return Error;
      function "or" (Left, Right : Error) return Error;
      function Value (V : Real) return Result;
      --  poa*exp(a + b*wind) + air; a and b*wind have no units. Common errors.
      function Sandia_Module_Temperature
        (Poa, Air, Wind, A, B : Real) return Result;
      --  Module + poa/1000*delta_t; delta_t is C at 1000 W/m2. Common errors.
      function Sandia_Cell_Temperature
        (Poa, Air, Wind, A, B, Delta_T : Real) return Result;
      --  air + poa/(u0 + u1*wind). Errors: u1 < 0 or u0 <= 0.
      function Faiman_Temperature
        (Poa, Air, Wind, U0, U1 : Real) return Result;
      --  air + poa * alpha * (1 - eff) / (u_c + u_v * wind).
      --  Errors: u_v < 0, u_c <= 0, eff outside [0,1), alpha outside [0,1].
      function Pvsyst_Temperature
        (Poa, Air, Wind, U_C, U_V, Eff, Alpha : Real) return Result;
      --  air + (noct - 20)/800*poa. Errors: noct <= 20.
      function Ross_Temperature (Poa, Air, Noct : Real) return Result;
      --  air + poa / 800 * (noct - 20) * (1 - eff / tau).
      --  Errors: noct <= 20, eff outside [0,1), tau outside (0,1].
      function Noct_Simple_Temperature
        (Poa, Air, Noct, Eff, Tau : Real) return Result;
      --  air + poa * (absorp - eff) / (u0 + u1 * wind).
      --  Errors: u1 < 0, u0 <= 0, eff outside [0,1),
      --  or absorptance outside (0,1].
      function Generic_Linear_Temperature
        (Poa, Air, Wind, U0, U1, Eff, Absorp : Real) return Result;
   end Generic_Models;
end Ricemath_Solar.Cell_Temperature;
