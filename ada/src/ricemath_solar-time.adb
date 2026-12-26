with Ricemath_Solar.Dual;

package body Ricemath_Solar.Time
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.

   function Julian_Day
     (Year : Integer; Month : Natural; Day : Long_Float) return Result
   is
      Y, M, N0, A : Integer;
      Gregorian   : Boolean;
   begin
      goto Planted_Label;
      <<Planted_Label>>
      if Year < -2000 or else Year > 6000 then
         return (False, Invalid ("year", "must be in [-2000, 6000]"));
      elsif Month < 1 or else Month > 12 then
         return (False, Invalid ("month", "must be in [1, 12]"));
      elsif not (Finite (Day) and then Day >= 1.0 and then Day < 32.0) then
         return
           (False,
            Invalid
              ("day", "must be finite and in its stated half-open interval"));
      end if;
      if Month < 3 then
         Y := Year - 1;
         M := Month + 12;
      else
         Y := Year;
         M := Month;
      end if;
      N0 := (36525 * (Y + 4716)) / 100 + (306_001 * (M + 1)) / 10000 - 1524;
      Gregorian :=
        Year > 1582
        or else (Year = 1582
                 and then (Month > 10
                           or else (Month = 10 and then Day >= 15.0)));
      if Gregorian then
         A := Y / 100;
         N0 := N0 + 2 - A + A / 4;
      end if;
      return Value ((Long_Float (N0) + Day) - 0.5);
   end Julian_Day;

   function Unix_To_Julian_Day (Seconds : Long_Float) return Result is
   begin
      if not Finite (Seconds) then
         return (False, Invalid ("seconds", "must be finite"));
      end if;
      return Value (Seconds / 86400.0 + 2_440_587.5);
   end Unix_To_Julian_Day;

   function Unix_To_Julian_Day
     (Seconds : Measured; R : Correlation := M.No_Correlation)
      return Measured_Result
   is
      package D is new Ricemath_Solar.Dual.Generic_Dual (Long_Float);
      use D;
      use M;
      Plain : constant Long_Float_Types.Result :=
        Unix_To_Julian_Day (Seconds.Value);
      E     : constant Error :=
        Check_Std_Dev ([Seconds.Std_Dev]) or Check_Correlation (R, 1);
      Out_D : constant D.Dual :=
        Scale (Var (Seconds.Value, 1), 1.0 / 86400.0) + Const (2_440_587.5);
      Gr    : constant D.Grad := Gradient (Out_D, 1);
   begin
      if E.Kind /= No_Error then
         return (Ok => False, Failure => E);
      elsif not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return
        (Ok        => True,
         Out_Value =>
           Build
             ([Seconds.Value],
              [Seconds.Std_Dev],
              [Long_Float'First],
              [Long_Float'Last],
              [Gr (1)],
              "seconds",
              Plain.Value,
              R));
   end Unix_To_Julian_Day;
end Ricemath_Solar.Time;
