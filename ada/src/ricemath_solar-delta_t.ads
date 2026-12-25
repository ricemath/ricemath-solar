with Ricemath_Solar.Uncertain;

--  Delta T (TT - UT1) in seconds of a decimal year, from the polynomial
--  pieces of the C and Rust library. Long_Float only (Rust f64). The
--  pieces are half-open [lo, hi): a border year belongs to the piece that
--  starts there. The Canon correction is not applied.
--  Invalid_Input: "year" outside [-2000, 6000]. No_Value: nonfinite output.

package Ricemath_Solar.Delta_T
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   use Long_Float_Types;

   function Delta_T (Year : Long_Float) return Result;

   --  Measured overload: same name and argument, a Measured number and an
   --  optional Correlation (identity by default). The value is the plain
   --  result. Each edge between two pieces is a seam: a nominal year within
   --  two standard deviations of an edge gives the result with a near_limit
   --  note. Std_Dev is in seconds.
   package M is new Ricemath_Solar.Uncertain.Generic_Measured (Long_Float);
   subtype Measured is M.Measured;
   subtype Measured_Result is M.Result;
   subtype Correlation is M.Correlation;
   function Delta_T
     (Year : Measured; R : Correlation := M.No_Correlation)
      return Measured_Result;
end Ricemath_Solar.Delta_T;
