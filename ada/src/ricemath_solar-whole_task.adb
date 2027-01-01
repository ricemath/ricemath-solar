with Ricemath_Solar.Time;
with Ricemath_Solar.Geometry;
with Ricemath_Solar.Clearsky;
with Ricemath_Solar.Transposition;
with Ricemath_Solar.Position;
with Ricemath_Solar.Spa_Topocentric;

package body Ricemath_Solar.Whole_Task
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   package G is new Geometry.Generic_Models (Long_Float);
   package C is new Clearsky.Generic_Models (Long_Float);
   package T is new Transposition.Generic_Models (Long_Float);

   function Check_Inputs
     (Year             : Integer;
      Month, Day       : Natural;
      Utc_Offset_Hours : Long_Float;
      Surface          : Panel;
      Sky              : Clear_Sky;
      Steps            : Natural) return Error;

   function Check_Inputs
     (Year             : Integer;
      Month, Day       : Natural;
      Utc_Offset_Hours : Long_Float;
      Surface          : Panel;
      Sky              : Clear_Sky;
      Steps            : Natural) return Error
   is
      E    : Error :=
        Check_Range ("utc_offset_hours", Utc_Offset_Hours, -14.0, 14.0);
      Days : Natural := 31;
   begin
      if Steps not in 24 .. 86_400 then
         E := E or Invalid ("steps", "must be in [24, 86400]");
      end if;
      E :=
        E
        or Check_Range ("tilt", Surface.Tilt, 0.0, 180.0)
        or Check_Range ("azimuth", Surface.Azimuth, 0.0, 360.0)
        or Positive_Value ("area_m2", Surface.Area_M2)
        or Positive_Value ("efficiency", Surface.Efficiency);
      if Surface.Efficiency > 1.0 then
         E := E or Invalid ("efficiency", "must be at most 1");
      end if;
      E :=
        E
        or Check_Range
             ("linke_turbidity", Sky.Linke_Turbidity, 1.0, Long_Float'Last)
        or Check_Range ("albedo", Sky.Albedo, 0.0, 1.0)
        or Positive_Value ("solar_constant", Sky.Solar_Constant);
      if Year not in -2000 .. 6000 then
         E := E or Invalid ("year", "must be in [-2000, 6000]");
      end if;
      if Month not in 1 .. 12 then
         E := E or Invalid ("month", "must be in [1, 12]");
      end if;
      if Month = 2 then
         Days :=
           (if Year mod 4 = 0
              and then (Year mod 100 /= 0 or else Year mod 400 = 0)
            then 29
            else 28);
      elsif Month in 4 | 6 | 9 | 11 then
         Days := 30;
      end if;
      if Day not in 1 .. Days then
         E := E or Invalid ("day", "must be a day of the month");
      end if;
      return E;
   end Check_Inputs;

   function Panel_Energy_Day
     (Year             : Integer;
      Month, Day       : Natural;
      Utc_Offset_Hours : Long_Float;
      Where            : Site;
      Surface          : Panel;
      Sky              : Clear_Sky;
      Steps            : Natural) return Day_Result
   is
      E                       : constant Error :=
        Check_Inputs (Year, Month, Day, Utc_Offset_Hours, Surface, Sky, Steps);
      R                       : Day_Record;
      Jd, Start, Extra, Hours : Long_Float;
   begin
      if E.Kind /= No_Error then
         return (Ok => False, Failure => E);
      end if;
      declare
         Date : constant Result :=
           Time.Julian_Day (Year, Month, Long_Float (Day));
      begin
         if not Date.Ok then
            return (Ok => False, Failure => Date.Failure);
         end if;
         Jd := Date.Value;
      end;
      Start := Jd - Utc_Offset_Hours / 24.0;
      declare
         E0 : constant G.Result :=
           G.Extraterrestrial_Irradiance
             (Jd - Time.Julian_Day (Year, 1, 1.0).Value + 1.0,
              Sky.Solar_Constant);
      begin
         if not E0.Ok then
            return (Ok => False, Failure => E0.Failure);
         end if;
         Extra := E0.Value;
      end;
      Hours := 24.0 / Long_Float (Steps);
      for K in 0 .. Steps - 1 loop
         declare
            Fraction : constant Long_Float :=
              (Long_Float (K) + 0.5) / Long_Float (Steps);
            P        : constant Spa_Topocentric.Topocentric_Result :=
              Position.Solar_Position (Start + Fraction, Sky.Delta_T, Where);
         begin
            if not P.Ok then
               return (Ok => False, Failure => P.Failure);
            end if;
            if P.Value.Zenith < 90.0 then
               declare
                  Am           : constant G.Result :=
                    G.Absolute_Air_Mass
                      (G.Relative_Air_Mass (P.Value.Zenith).Value,
                       100.0 * Where.Pressure);
                  Irr          : constant C.Components_Result :=
                    C.Ineichen_Perez
                      (P.Value.Zenith,
                       Am.Value,
                       Sky.Linke_Turbidity,
                       Where.Elevation,
                       Extra);
                  B, D, Ground : T.Result;
               begin
                  if not Irr.Ok then
                     return (Ok => False, Failure => Irr.Failure);
                  end if;
                  B :=
                    T.Beam_Component
                      (Surface.Tilt,
                       Surface.Azimuth,
                       P.Value.Zenith,
                       P.Value.Azimuth,
                       Irr.Value.Dni);
                  D :=
                    T.Hay_Davies_Sky_Diffuse
                      (Surface.Tilt,
                       Surface.Azimuth,
                       P.Value.Zenith,
                       P.Value.Azimuth,
                       Irr.Value.Dni,
                       Irr.Value.Dhi,
                       Extra);
                  Ground :=
                    T.Ground_Diffuse (Surface.Tilt, Irr.Value.Ghi, Sky.Albedo);
                  if not B.Ok then
                     return (Ok => False, Failure => B.Failure);
                  elsif not D.Ok then
                     return (Ok => False, Failure => D.Failure);
                  elsif not Ground.Ok then
                     return (Ok => False, Failure => Ground.Failure);
                  end if;
                  R.Beam := R.Beam + B.Value;
                  R.Sky_Diffuse := R.Sky_Diffuse + D.Value;
                  R.Ground_Reflected := R.Ground_Reflected + Ground.Value;
                  R.Horizontal_Energy := R.Horizontal_Energy + Irr.Value.Ghi;
                  R.Sun_Hours := R.Sun_Hours + 1.0;
                  if B.Value + D.Value + Ground.Value > R.Peak_Irradiance then
                     R.Peak_Irradiance := B.Value + D.Value + Ground.Value;
                     R.Peak_Hour := 24.0 * Fraction;
                     R.Has_Peak_Hour := True;
                  end if;
               end;
            end if;
         end;
      end loop;
      R.Plane_Energy := (R.Beam + R.Sky_Diffuse + R.Ground_Reflected) * Hours;
      R.Beam := R.Beam * Hours;
      R.Sky_Diffuse := R.Sky_Diffuse * Hours;
      R.Ground_Reflected := R.Ground_Reflected * Hours;
      R.Horizontal_Energy := R.Horizontal_Energy * Hours;
      R.Sun_Hours := R.Sun_Hours * Hours;
      R.Output_Kwh :=
        R.Plane_Energy * Surface.Area_M2 * Surface.Efficiency / 1000.0;
      return (Ok => True, Value => R);
   end Panel_Energy_Day;
end Ricemath_Solar.Whole_Task;
