with Ricemath_Solar.Position;
with Ricemath_Solar.Time;
with Ricemath_Solar.Transposition;
with Ricemath_Solar.Spa_Geocentric;
with Ricemath_Solar.Spa_Topocentric;

separate (Fixture_Tests)
package body Position_Checks is
   --  Error cases pass IEEE NaN and infinity to the public checks.
   pragma Suppress (Validity_Check);
   pragma Suppress (Range_Check);
   use Ricemath_Solar;
   subtype Site is Long_Float_Types.Site;

   --  One layout of a fixture file: the column of each part of a row.
   type Layout is record
      First_Arg : Positive; --  Field of the first argument.
      Err, O    : Positive;
      Scale, K  : Positive;
      X         : Positive;
   end record;
   Values_Layout   : constant Layout := (3, 13, 14, 16, 17, 18);
   Geometry_Layout : constant Layout := (2, 5, 6, 7, 8, 9);
   Trans_Layout    : constant Layout := (2, 13, 14, 15, 16, 17);
   Perez_Layout    : constant Layout := (2, 11, 12, 13, 14, 15);

   --  The outcome of one function call, the same type for every function.
   type Outcome is record
      Known : Boolean := True;
      Ok    : Boolean := False;
      Y     : Long_Float := 0.0;
      Tag   : Texts.Bounded_String;
   end record;

   function Tag_Of (E : Error) return Texts.Bounded_String
   is (if E.Kind = No_Value
       then Texts.To_Bounded_String ("NoValue")
       else
         Texts.To_Bounded_String ("InvalidInput:" & Texts.To_String (E.Name)));

   generic
      type Real is digits <>;
   package Precision_Checks is
      procedure Check;
   end Precision_Checks;

   package body Precision_Checks is
      package Pg is new Position.Generic_Models (Real);
      package Tg is new Transposition.Generic_Models (Real);
      type Args is array (1 .. 11) of Real;
      type Wide_Args is array (1 .. 11) of Long_Float;
      Eps  : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Rows : Natural := 0;

      function Done (R : Tg.Result) return Outcome
      is (if R.Ok
          then (True, True, Long_Float (R.Value), Texts.Null_Bounded_String)
          else (True, False, 0.0, Tag_Of (R.Failure)));
      function Done_P (R : Pg.Result) return Outcome
      is (if R.Ok
          then (True, True, Long_Float (R.Value), Texts.Null_Bounded_String)
          else (True, False, 0.0, Tag_Of (R.Failure)));
      function Done_Wide (R : Long_Float_Types.Result) return Outcome
      is (if R.Ok
          then (True, True, R.Value, Texts.Null_Bounded_String)
          else (True, False, 0.0, Tag_Of (R.Failure)));
      function Done_Top
        (R : Spa_Topocentric.Topocentric_Result; Variant : String)
         return Outcome;
      function Done_Top
        (R : Spa_Topocentric.Topocentric_Result; Variant : String)
         return Outcome is
      begin
         if not R.Ok then
            return (True, False, 0.0, Tag_Of (R.Failure));
         end if;
         return
           (True,
            True,
            (if Variant = "hour_angle"
             then R.Value.Hour_Angle
             elsif Variant = "right_ascension"
             then R.Value.Right_Ascension
             elsif Variant = "declination"
             then R.Value.Declination
             elsif Variant = "elevation_uncorrected"
             then R.Value.Elevation_Uncorrected
             elsif Variant = "elevation"
             then R.Value.Elevation
             elsif Variant = "zenith"
             then R.Value.Zenith
             else R.Value.Azimuth),
            Texts.Null_Bounded_String);
      end Done_Top;

      function Eval
        (Name, Variant : String; A : Args; W : Wide_Args) return Outcome;
      function Eval
        (Name, Variant : String; A : Args; W : Wide_Args) return Outcome
      is
         Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
         Where : constant Site := (W (3), W (4), W (5), W (6), W (7), W (8));
      begin
         if Name = "isotropic_sky_diffuse" then
            return Done (Tg.Isotropic_Sky_Diffuse (A (1), A (2)));
         elsif Name = "ground_diffuse" then
            return Done (Tg.Ground_Diffuse (A (1), A (2), A (3)));
         elsif Name = "beam_component" then
            return
              Done (Tg.Beam_Component (A (1), A (2), A (3), A (4), A (5)));
         elsif Name = "hay_davies_sky_diffuse" then
            return
              Done
                (Tg.Hay_Davies_Sky_Diffuse
                   (A (1), A (2), A (3), A (4), A (5), A (6), A (7)));
         elsif Name = "reindl_sky_diffuse" then
            return
              Done
                (Tg.Reindl_Sky_Diffuse
                   (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8)));
         elsif Name = "klucher_sky_diffuse" then
            return
              Done
                (Tg.Klucher_Sky_Diffuse
                   (A (1), A (2), A (3), A (4), A (5), A (6)));
         elsif Name = "king_sky_diffuse" then
            return Done (Tg.King_Sky_Diffuse (A (1), A (2), A (3), A (4)));
         elsif Name = "perez_sky_diffuse" then
            return
              Done
                (Tg.Perez_Sky_Diffuse
                   (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8)));
         elsif Name = "perez_components" then
            --  Field 10 of the row (the part number) arrives as A (9).
            declare
               R : constant Tg.Perez_Result :=
                 Tg.Perez_Components
                   (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8));
            begin
               if not R.Ok then
                  return (True, False, 0.0, Tag_Of (R.Failure));
               end if;
               return
                 (True,
                  True,
                  Long_Float
                    (if A (9) = 0.0
                     then R.Value.Isotropic
                     elsif A (9) = 1.0
                     then R.Value.Circumsolar
                     else R.Value.Horizon),
                  Texts.Null_Bounded_String);
            end;
         elsif Name = "hour_angle" then
            return Done_P (Pg.Hour_Angle (A (1), A (2), A (3)));
         elsif Name = "sunset_hour_angle" then
            return Done_P (Pg.Sunset_Hour_Angle (A (1), A (2)));
         elsif Name = "daily_extraterrestrial_horizontal" then
            return
              Done_P
                (Pg.Daily_Extraterrestrial_Horizontal (A (1), A (2), A (3)));
         elsif Name = "analytic_sun_position" or else Name = "azimuth" then
            declare
               R : constant Pg.Pair_Result :=
                 Pg.Analytic_Sun_Position (A (1), A (2), A (3));
            begin
               if not R.Ok then
                  return (True, False, 0.0, Tag_Of (R.Failure));
               end if;
               return
                 (True,
                  True,
                  Long_Float
                    (if Name = "azimuth"
                     then R.Value.Azimuth
                     else R.Value.Zenith),
                  Texts.Null_Bounded_String);
            end;
         elsif Name = "julian_day" and then Slash > 0 then
            return
              Done_Wide
                (Time.Julian_Day
                   (Integer'Value (Variant (Variant'First .. Slash - 1)),
                    Natural'Value (Variant (Slash + 1 .. Variant'Last)),
                    W (1)));
         elsif Name = "unix_to_julian_day" then
            return Done_Wide (Time.Unix_To_Julian_Day (W (1)));
         elsif Name = "solar_position" then
            return
              Done_Top
                (Position.Solar_Position (W (1), W (2), Where), Variant);
         elsif Name = "sun_rise_transit_set" then
            declare
               R : constant Position.Sun_Times_Result :=
                 Position.Sun_Rise_Transit_Set (W (1), W (2), Where);
            begin
               if not R.Ok then
                  return (True, False, 0.0, Tag_Of (R.Failure));
               end if;
               return
                 (True,
                  True,
                  (if Variant = "transit"
                   then R.Value.Transit
                   elsif Variant = "sunrise"
                   then R.Value.Sunrise
                   else R.Value.Sunset),
                  Texts.Null_Bounded_String);
            end;
         end if;
         return (Known => False, others => <>);
      end Eval;

      generic
         L : Layout;
      procedure Row (Line : String; F : Field_Array; Cols, Num : Positive);
      procedure Row (Line : String; F : Field_Array; Cols, Num : Positive) is
         pragma Unreferenced (Cols);
         function Field (I : Positive) return String
         is (Line (F (I).First .. F (I).Last));
         function Number (I : Positive) return Long_Float;
         function Number (I : Positive) return Long_Float is
            V : Long_Float;
         begin
            Assert (Parse (Field (I), V), "bad number" & Num'Image);
            return V;
         end Number;
         Name    : constant String := Field (1);
         Variant : constant String :=
           (if L.First_Arg = 3 then Field (2) else "-");
         Context : constant String := Name & Num'Image;
         A       : Args := [others => 0.0];
         W       : Wide_Args := [others => 0.0];
         Last    : constant Positive := Positive'Min (L.Err - 1, 12);
         Out_Of  : Outcome;
         Y, O    : Long_Float;
         Bound   : Long_Float;
         Gap     : Long_Float;
         Err     : constant String := Field (L.Err);
      begin
         for I in 1 .. Last - L.First_Arg + 1 loop
            if Field (L.First_Arg + I - 1) /= "-" and then I <= A'Last then
               W (I) := Number (L.First_Arg + I - 1);
               A (I) := Real (W (I));
            end if;
         end loop;
         Out_Of := Eval (Name, Variant, A, W);
         if not Out_Of.Known then
            return;
         end if;
         Rows := Rows + 1;
         if Err /= "-" then
            Assert (not Out_Of.Ok, Context & " must fail: " & Err);
            Assert
              (Texts.To_String (Out_Of.Tag) = Err
               or else Texts.To_String (Out_Of.Tag) = "InvalidInput:" & Err,
               Context & " error " & Texts.To_String (Out_Of.Tag));
            return;
         end if;
         Assert (Out_Of.Ok, Context & " " & Texts.To_String (Out_Of.Tag));
         Y := Out_Of.Y;
         O := Number (L.O);
         Bound := Number (L.K) * Eps * Number (L.Scale);
         Gap := abs (Y - O);
         if Name = "azimuth" then
            Gap := Long_Float'Min (Gap, abs (Gap - 360.0));
         end if;
         Assert (Gap <= Bound, Context & " route O" & Gap'Image);
      end Row;

      procedure Values_Row is new Row (Values_Layout);
      procedure Geometry_Row is new Row (Geometry_Layout);
      procedure Trans_Row is new Row (Trans_Layout);
      function Values_Replay is new Read (Values_Row);
      function Geometry_Replay is new Read (Geometry_Row);
      function Trans_Replay is new Read (Trans_Row);
      procedure Perez_Row is new Row (Perez_Layout);
      function Perez_Replay is new Read (Perez_Row);

      procedure Must (Condition : Boolean; Text : String);
      procedure Must (Condition : Boolean; Text : String) is
      begin
         Assert (Condition, Text);
      end Must;

      function Tag (R : Tg.Result) return String
      is (if R.Ok then "-" else Texts.To_String (Tag_Of (R.Failure)));

      procedure Rust_Tests;
      procedure Rust_Tests is
         Tol : constant Real := 1920.0 * Real'Model_Epsilon;
         B   : Real;
         Z   : constant Real := 40.0;
         Dhi : constant Real := 120.0;
         Iso : Tg.Result;
         R1  : Tg.Result;
      begin
         --  hour_angle, sunset_hour_angle, daily and analytic doc examples
         Must (Pg.Hour_Angle (12.0, 0.0, 0.0).Value = 0.0, "hour angle noon");
         Must (Pg.Sunset_Hour_Angle (0.0, 0.0).Value = 90.0, "sunset 90");
         Must
           (Pg.Daily_Extraterrestrial_Horizontal (80.0, -24.0, 1361.0).Value
            = 0.0,
            "polar night");
         Must
           (abs (Pg.Analytic_Sun_Position (40.0, 0.0, 0.0).Value.Zenith - 40.0)
            < 1.0E-4,
            "zenith at noon");
         Must
           (Texts.To_String (Tag_Of (Pg.Hour_Angle (25.0, 0.0, 0.0).Failure))
            = "InvalidInput:hours_ut",
            "hours_ut");
         --  Transposition: a clear sky with no beam gives the isotropic sky.
         for Tilt in 0 .. 3 loop
            B := Real (Tilt) * 60.0;
            Iso := Tg.Isotropic_Sky_Diffuse (B, Dhi);
            R1 :=
              Tg.Reindl_Sky_Diffuse
                (B, 180.0, Z, 180.0, 0.0, Dhi, Dhi, 1361.0);
            Must (abs (R1.Value - Iso.Value) <= Tol, "reindl " & Tag (R1));
            R1 := Tg.Klucher_Sky_Diffuse (B, 180.0, Z, 180.0, Dhi, Dhi);
            Must (abs (R1.Value - Iso.Value) <= Tol, "klucher " & Tag (R1));
         end loop;
         R1 := Tg.King_Sky_Diffuse (0.0, Z, Dhi, Dhi);
         Must (abs (R1.Value - Dhi) <= Tol, "king horizontal");
         Must
           (Tag (Tg.King_Sky_Diffuse (181.0, Z, Dhi, Dhi))
            = "InvalidInput:surface_tilt",
            "king tilt");
         Must
           (Tag
              (Tg.Reindl_Sky_Diffuse
                 (30.0, 180.0, 120.0, 180.0, 800.0, 900.0, 120.0, 1361.0))
            = "NoValue",
            "reindl no value");
         Must
           (Tag
              (Tg.Perez_Sky_Diffuse
                 (30.0, 180.0, 40.0, 180.0, 800.0, 100.0, 0.0, 1.3))
            = "InvalidInput:dni_extra",
            "perez dni_extra");
         Must
           (abs
              (Tg.Perez_Sky_Diffuse
                 (30.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3)
                 .Value
               - 119.9355632)
            <= 1.0E-3,
            "perez documented example");
         Must
           (abs
              (Tg.Perez_Sky_Diffuse
                 (0.0, 180.0, 40.0, 180.0, 800.0, 100.0, 1361.0, 1.3)
                 .Value
               - 100.0)
            <= Tol,
            "perez horizontal");
         Must
           (Tag (Tg.Beam_Component (0.0, 0.0, 0.0, 0.0, -1.0))
            = "InvalidInput:dni",
            "dni");
      end Rust_Tests;

      procedure Check is
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      begin
         Assert
           (Values_Replay ("../tests/fixtures/values" & Suffix).Ok, "values");
         Assert
           (Geometry_Replay ("../tests/data/sun_geometry" & Suffix).Ok,
            "sun_geometry");
         Assert
           (Trans_Replay ("../tests/data/transposition_more" & Suffix).Ok,
            "transposition_more");
         Assert
           (Perez_Replay ("../tests/data/perez_sky_diffuse" & Suffix).Ok,
            "perez_sky_diffuse");
         if Real'Machine_Mantissa /= 24 then
            Assert
              (Values_Replay ("../tests/data/sun_times.tsv").Ok, "sun_times");
         end if;
         Assert (Rows > 300, "rows replayed:" & Rows'Image);
         Rust_Tests;
      end Check;
   end Precision_Checks;

   package Float_Checks is new Precision_Checks (Float);
   package Long_Float_Checks is new Precision_Checks (Long_Float);

   --  Ports of the Rust tests of time.rs, position.rs and sun_times.rs.
   procedure Time_And_Position_Tests;
   procedure Time_And_Position_Tests is
      use Long_Float_Types;
      function Julian (Y : Integer; M : Natural; D : Long_Float) return Result
      renames Time.Julian_Day;
      function Name_Of (R : Result) return String
      is (Texts.To_String (R.Failure.Name));
      A, B     : Result;
      Paper    : constant Site :=
        (39.742_476, -105.1786, 1830.14, 820.0, 11.0, 0.5667);
      High     : constant Site := (78.2, 15.6, 50.0, 1005.0, -10.0, 0.5667);
      Bad      : constant Site :=
        (91.0, 200.0, Lm.Log (-1.0), 0.0, -300.0, 9.0);
      Sites    : constant array (1 .. 2) of Site := [Paper, High];
      Bad_Jds  : constant array (1 .. 4) of Long_Float :=
        [990_557.0, 3_912_881.0, Lm.Log (-1.0), Lm.Exp (1000.0)];
      Months   : constant array (1 .. 4) of Natural := [3, 6, 9, 12];
      Polar    : constant array (1 .. 2) of Natural := [6, 12];
      type Instant is record
         Y  : Integer;
         M  : Natural;
         D  : Long_Float;
         Dt : Long_Float;
      end record;
      Instants : constant array (1 .. 5) of Instant :=
        [(2003, 10, 17.0 + 70_230.0 / 86_400.0, 67.0),
         (2000, 1, 1.5, 64.0),
         (-2000, 1, 1.0, -8_000.0),
         (6000, 1, 1.0, 8_000.0),
         (2024, 6, 21.5, 69.0)];
   begin
      --  calendar_reform_and_errors
      A := Julian (1582, 10, 4.0);
      B := Julian (1582, 10, 15.0);
      Assert (B.Value - A.Value = 1.0, "calendar reform");
      Assert (Name_Of (Julian (6001, 1, 1.0)) = "year", "year");
      Assert (Name_Of (Julian (2000, 0, 1.0)) = "month", "month");
      Assert (Name_Of (Julian (2000, 1, 32.0)) = "day", "day");
      Assert (not Time.Unix_To_Julian_Day (Lm.Log (-1.0)).Ok, "nan");
      Assert
        (Time.Unix_To_Julian_Day (946_728_000.0).Value = 2_451_545.0, "J2000");
      --  equals_parts_for_five_instants_and_two_sites
      for I of Instants loop
         declare
            Jd : constant Long_Float := Julian (I.Y, I.M, I.D).Value;
            G  : constant Spa_Geocentric.Geocentric_Result :=
              Spa_Geocentric.Spa_Geocentric (Jd, I.Dt);
         begin
            for S of Sites loop
               declare
                  Got : constant Spa_Topocentric.Topocentric_Result :=
                    Position.Solar_Position (Jd, I.Dt, S);
                  Exp : constant Spa_Topocentric.Topocentric_Result :=
                    Spa_Topocentric.Spa_Topocentric (G.Value, S);
               begin
                  Assert (Got.Ok and then Exp.Ok, "position ok");
                  Assert (Got.Value = Exp.Value, "equals the two parts");
                  Assert
                    (abs (Got.Value.Zenith + Got.Value.Elevation - 90.0)
                     <= 1.0E-12,
                     "zenith and elevation");
               end;
            end loop;
         end;
      end loop;
      --  paper_example_zenith_and_azimuth
      declare
         T : constant Spa_Topocentric.Topocentric_Result :=
           Position.Solar_Position
             (Julian (2003, 10, 17.0 + 70_230.0 / 86_400.0).Value,
              67.0,
              Paper);
      begin
         Assert (abs (T.Value.Zenith - 50.111_62) <= 1.0E-5, "paper zenith");
         Assert (abs (T.Value.Azimuth - 194.340_24) <= 1.0E-5, "paper az");
      end;
      --  jd_out_of_range_before_invalid_site
      for Jd of Bad_Jds loop
         Assert
           (Texts.To_String
              (Position.Solar_Position (Jd, 67.0, Bad).Failure.Name)
            = "jd",
            "jd first");
      end loop;
      Assert
        (Texts.To_String
           (Position.Solar_Position (2_451_545.0, 8_001.0, Bad).Failure.Name)
         = "delta_t",
         "delta_t second");
      Assert
        (Texts.To_String
           (Position.Solar_Position (2_451_545.0, 67.0, Bad).Failure.Name)
         = "latitude",
         "latitude third");
      --  sun_times: midlatitude order and polar no value
      for M of Months loop
         declare
            T : constant Position.Sun_Times_Result :=
              Position.Sun_Rise_Transit_Set
                (Julian (2024, M, 21.0).Value,
                 69.0,
                 (40.0, 0.0, 0.0, 1013.25, 15.0, 0.5667));
         begin
            Assert (T.Ok, "midlatitude");
            Assert
              (0.0 <= T.Value.Sunrise
               and then T.Value.Sunrise < T.Value.Transit
               and then T.Value.Transit < T.Value.Sunset
               and then T.Value.Sunset < 1.0,
               "day order");
         end;
      end loop;
      for M of Polar loop
         Assert
           (Position.Sun_Rise_Transit_Set
              (Julian (2024, M, 21.0).Value,
               69.0,
               (89.99, 0.0, 0.0, 1013.25, 15.0, 0.5667))
              .Failure
              .Kind
            = No_Value,
            "polar");
      end loop;
      Assert
        (Name_Of
           (Result'
              (False,
               Position.Sun_Rise_Transit_Set (2_460_389.0, 69.0, Paper)
                 .Failure))
         = "jd_0h_ut",
         "midnight");
   end Time_And_Position_Tests;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Check;
      Long_Float_Checks.Check;
      Time_And_Position_Tests;
   end Run;
end Position_Checks;
