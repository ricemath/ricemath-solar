with Ricemath_Solar.Uncertain;

--  Time scales: the Julian day of a calendar date and of a Unix time.
--  Long_Float only (Rust f64). The Julian day is in days, in the time scale
--  of the input. Invalid_Input names the input; No_Value is a nonfinite
--  output.

package Ricemath_Solar.Time
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   use Long_Float_Types;

   --  JD = (n0 + day) - 0.5, with the integer part n0 of the Rust code:
   --  (y, m) = (year - 1, month + 12) if month < 3;
   --  n0 = 36525 (y + 4716) / 100 + 306001 (m + 1) / 10000 - 1524, and for
   --  a Gregorian date a = y / 100, n0 = n0 + 2 - a + a / 4. Units: days.
   --  Invalid_Input, in this order: "year" outside [-2000,6000]; "month"
   --  outside [1,12]; "day" nonfinite or outside [1,32).
   function Julian_Day
     (Year : Integer; Month : Natural; Day : Long_Float) return Result;

   --  JD = seconds / 86400 + 2440587.5. Units: seconds since 1970-01-01
   --  UTC, result in days. Invalid_Input: "seconds" nonfinite.
   function Unix_To_Julian_Day (Seconds : Long_Float) return Result;

   --  Measured overload: same name and argument, a Measured number and an
   --  optional Correlation (identity by default). The value is the plain
   --  result. The formula is linear: there is no seam and no limit. The
   --  Std_Dev is in days.
   package M is new Ricemath_Solar.Uncertain.Generic_Measured (Long_Float);
   subtype Measured is M.Measured;
   subtype Measured_Result is M.Result;
   subtype Correlation is M.Correlation;
   function Unix_To_Julian_Day
     (Seconds : Measured; R : Correlation := M.No_Correlation)
      return Measured_Result;
end Ricemath_Solar.Time;
