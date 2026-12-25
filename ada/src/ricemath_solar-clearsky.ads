with Ricemath_Solar.Uncertain;

--  Clear-sky irradiance in W/m2. Zenith is degrees, altitude is metres.
--  Inputs are checked in signature order, including at night.
--  No_Value: a nonfinite output.

package Ricemath_Solar.Clearsky
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   generic
      type Real is digits <>;
   package Generic_Models is
      package Types is new Generic_Types (Real);
      subtype Result is Types.Result;
      subtype Components_Result is Types.Components_Result;
      --  1098*cos(z)*exp(-0.059/cos(z)), zero at z >= 90 degrees.
      --  Evaluate in Long_Float, then round once. Output: W/m2.
      --  Invalid_Input: nonfinite zenith or outside [0,180].
      function Haurwitz_Ghi (Zenith : Real) return Result;
      --  GHI = cg1*extra*cos(z)*exp(-cg2*am*(fh1+fh2*(tl-1))).
      --  DNI = min(b*extra*exp(-0.09*am*(tl-1)), GHI*(1-q)/cos(z)).
      --  DHI = GHI*q on the second branch, else GHI-DNI*cos(z).
      --  fh1=exp(-alt/8000), fh2=exp(-alt/1250), b=0.664+0.163/fh1;
      --  cg1=5.09e-5*alt+0.868, cg2=3.92e-5*alt+0.0387;
      --  q=(0.1-0.2*exp(-tl))/(0.1+0.882/fh1). Zero at z >= 90.
      --  Output: W/m2. Air mass and turbidity have no units.
      --  Invalid_Input: z outside [0,180], am <= 0, tl < 1,
      --  alt outside [-1000,10000], extra <= 0, or nonfinite input.
      function Ineichen_Perez
        (Zenith, Air_Mass, Linke_Turbidity, Altitude, Dni_Extra : Real)
         return Components_Result;
      --  Measured overloads: same names and argument order, Measured
      --  arguments and an optional Correlation (identity by default). The
      --  nominal value is the plain result. A clamp or branch is a corner: a
      --  nominal point within two standard deviations of it gives the
      --  result with a near_limit note.
      package M is new Ricemath_Solar.Uncertain.Generic_Measured (Real);
      subtype Measured is M.Measured;
      subtype Measured_Result is M.Result;
      subtype Correlation is M.Correlation;
      type Measured_Components (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Ghi : M.Output;
               Dni : M.Output;
               Dhi : M.Output;

            when False =>
               Failure : Error;
         end case;
      end record;
      function Haurwitz_Ghi
        (Zenith : Measured; R : Correlation := M.No_Correlation)
         return Measured_Result;
      function Ineichen_Perez
        (Zenith, Air_Mass, Linke_Turbidity, Altitude, Dni_Extra : Measured;
         R                                                      :
           Correlation := M.No_Correlation) return Measured_Components;
   end Generic_Models;
end Ricemath_Solar.Clearsky;
