with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Numerics;
with Interfaces;
with Ricemath_Solar.Geometry;

separate (Fixture_Tests)
package body Geometry_Checks is
   --  Error cases pass IEEE NaN and infinity to the public checks.
   pragma Suppress (Validity_Check);
   pragma Suppress (Range_Check);
   use Ricemath_Solar;
   use Ada.Numerics;
   use type Texts.Bounded_String;
   generic
      type Real is digits <>;
   package Precision_Checks is
      procedure Check;
   end Precision_Checks;
   package body Precision_Checks is
      package G is new Geometry.Generic_Models (Real);
      subtype Result is G.Result;
      type Counts is array (1 .. 4) of Natural;
      Rows, Errors : Counts := [others => 0];
      Eps          : constant Long_Float := Long_Float (Real'Model_Epsilon);
      function Tag (R : Result) return String
      is (if R.Ok
          then "-"
          elsif R.Failure.Kind = No_Value
          then "NoValue"
          else "InvalidInput:" & Texts.To_String (R.Failure.Name));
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
         function Arg (I : Positive) return Real
         is (if Field (I + 2) = "-" then 0.0 else Real (Number (I + 2)));
         Name    : constant String := Field (1);
         Context : constant String := Name & Num'Image;
         R       : Result;
         K       : Positive;
         Y, O    : Long_Float;
         Bound   : Long_Float;
      begin
         if Name = "cos_angle_of_incidence" then
            K := 1;
            R := G.Cos_Angle_Of_Incidence (Arg (1), Arg (2), Arg (3), Arg (4));
         elsif Name = "relative_air_mass" then
            K := 2;
            R := G.Relative_Air_Mass (Arg (1));
         elsif Name = "absolute_air_mass" then
            K := 3;
            R := G.Absolute_Air_Mass (Arg (1), Arg (2));
         elsif Name = "extraterrestrial_irradiance" then
            K := 4;
            R := G.Extraterrestrial_Irradiance (Arg (1), Arg (2));
         else
            return;
         end if;
         Rows (K) := Rows (K) + 1;
         Assert (Tag (R) = Field (13), Context & " " & Tag (R));
         if R.Ok then
            Y := Long_Float (R.Value);
            O := Number (14);
            Bound := Number (17) * Eps * Number (16);
            Assert (abs (Y - O) <= Bound, Context & " route O");
            if Field (18) /= "-" then
               Assert
                 (abs (Y - Number (18)) <= Bound + abs (Number (18) - O),
                  Context & " route X");
            else
               null;
            end if;
         else
            Errors (K) := Errors (K) + 1;
         end if;
      end Row;
      function Replay is new Read (Row);
      procedure Must (Condition : Boolean; Text : String);
      procedure Must (Condition : Boolean; Text : String) is
      begin
         Assert (Condition, Text);
      end Must;
      type Reals is array (Positive range <>) of Real;
      function Near (A, B, Tol : Real) return Boolean
      is (abs (A - B) <= Tol);
      procedure Invalid_Is (R : Result; Name : String);
      procedure Invalid_Is (R : Result; Name : String) is
      begin
         Must (Tag (R) = "InvalidInput:" & Name, Name & " " & Tag (R));
      end Invalid_Is;
      procedure Rust_Tests;
      procedure Rust_Tests is
         Nan : constant Real := Real (Lm.Log (-1.0));
         Am  : constant Real := G.Relative_Air_Mass (60.0).Value;
         Tol : constant Real := 4.0 * Real'Model_Epsilon;
      begin
         --  limits_and_errors
         Must (G.Cos_Angle_Of_Incidence (0.0, 0.0, 0.0, 0.0).Value = 1.0, "1");
         Must
           (G.Cos_Angle_Of_Incidence (180.0, 0.0, 0.0, 0.0).Value = -1.0,
            "-1");
         Invalid_Is
           (G.Cos_Angle_Of_Incidence (181.0, 0.0, 0.0, 0.0), "surface_tilt");
         Must (Tag (G.Relative_Air_Mass (90.5)) = "NoValue", "above 90");
         Must (Near (G.Relative_Air_Mass (0.0).Value, 1.0, 1.0E-3), "am 0");
         Must (not G.Absolute_Air_Mass (1.0, 0.0).Ok, "pressure 0");
         Must (not G.Extraterrestrial_Irradiance (367.0, 1361.0).Ok, "d 367");
         --  inputs_are_checked_in_order
         Invalid_Is
           (G.Cos_Angle_Of_Incidence (Nan, 400.0, 0.0, 0.0), "surface_tilt");
         Invalid_Is (G.Absolute_Air_Mass (-1.0, 0.0), "relative_air_mass");
         --  air_mass_and_extraterrestrial_properties
         Must (Near (Am, 2.0, 1.0E-2), "am 60");
         Must
           (Near
              (2.0 * G.Absolute_Air_Mass (Am, 101_325.0 / 2.0).Value,
               Am,
               Tol * Am),
            "half pressure");
         Must
           (G.Extraterrestrial_Irradiance (3.0, 1361.0).Value
            > G.Extraterrestrial_Irradiance (185.0, 1361.0).Value,
            "january");
         for D of Reals'([1.0, 60.0, 120.0, 200.0, 300.0, 366.5]) loop
            Must
              (Near
                 (G.Extraterrestrial_Irradiance (D, 1361.0).Value / 1361.0,
                  1.0,
                  0.036),
               "extraterrestrial band");
         end loop;
         --  incidence_properties
         for Z of Reals'([0.0, 10.0, 45.0, 80.0, 120.0]) loop
            Must
              (Near
                 (G.Cos_Angle_Of_Incidence (0.0, 180.0, Z, 37.0).Value,
                  Real (EF.Cos (Long_Float (Z) * 0.017453292519943295)),
                  8.0 * Real'Model_Epsilon),
               "horizontal plane");
         end loop;
      end Rust_Tests;
      procedure Tracker_Tests;
      procedure Tracker_Tests is
         Nan   : constant Real := Real (Lm.Log (-1.0));
         Eight : constant Real := 8.0 * Real'Model_Epsilon;
         S     : G.Surface_Result;
         R     : Result;
      begin
         --  profile angle does not change under a common azimuth rotation
         for A of Reals'([-90.0, 0.0, 45.0, 180.0, 300.0]) loop
            Must
              (Near (G.Profile_Angle (45.0, A, A).Value, 45.0, 100.0 * Eight),
               "profile angle rotation");
         end loop;
         --  a flat axis at rotation zero faces up with azimuth zero
         S := G.Tracker_Surface (0.0, -0.0, 0.0);
         Must (S.Ok and then S.Value.Tilt = 0.0, "flat tracker tilt");
         Must (S.Value.Azimuth = 0.0, "tracker north azimuth is zero");
         Must
           (G.Tracker_Surface (200.0, 0.0, 0.0).Failure.Name
            = Texts.To_Bounded_String ("rotation"),
            "rotation range");
         Must
           (Tag (G.Tracker_Ideal_Rotation (0.0, 0.0, 0.0, 0.0)) = "-",
            "overhead sun is finite");
         R := G.Tracker_Rotation (95.0, 0.0, 0.0, 0.0, 45.0, 0.4, True);
         Must (Tag (R) = "NoValue", "sun below the horizon");
         R := G.Tracker_Rotation (60.0, 90.0, 0.0, 0.0, 45.0, 0.4, False);
         Must
           (R.Ok and then R.Value <= 45.0 and then R.Value >= -45.0,
            "max angle");
         Invalid_Is
           (G.Tracker_Rotation (60.0, 90.0, 0.0, 0.0, 0.0, 0.4, True),
            "max_angle");
         Invalid_Is
           (G.Tracker_Rotation (60.0, 90.0, 0.0, 0.0, 45.0, 1.5, True), "gcr");
         Invalid_Is
           (G.Tracker_Ideal_Rotation (Nan, 0.0, 0.0, 0.0), "solar_zenith");
         Invalid_Is (G.Profile_Angle (10.0, 400.0, 0.0), "solar_azimuth");
         Must
           (Tag (G.Profile_Angle (91.0, 0.0, 0.0)) = "NoValue",
            "profile below horizon");
         Must (G.Masking_Angle (0.0, 0.5, 0.5).Value = 0.0, "flat masking");
         Invalid_Is (G.Masking_Angle (10.0, 0.0, 0.5), "gcr");
         Must (G.Row_Shaded_Fraction (30.0, 30.0, 0.5).Ok, "shade ok");
         Must
           (G.Row_Shaded_Fraction (30.0, 30.0, 0.5).Value in 0.0 .. 1.0,
            "shade fraction");
         Must
           (Tag (G.Row_Shaded_Fraction (0.0, 0.0, 0.5)) = "NoValue",
            "parallel plane");
         Must
           (Tag (G.Row_Shaded_Fraction (100.0, 80.0, 0.5)) = "NoValue",
            "behind plane");
         Must
           (Near (G.Masked_Sky_View_Factor (0.0, 0.0).Value, 1.0, Eight),
            "view factor 1");
         Must
           (Near (G.Masked_Sky_View_Factor (90.0, 90.0).Value, 0.0, Eight),
            "view factor 0");
         Invalid_Is (G.Masked_Sky_View_Factor (91.0, 0.0), "surface_tilt");
         Invalid_Is (G.Masked_Sky_View_Factor (0.0, Nan), "masking_angle");
      end Tracker_Tests;
      --  Given generated rows, replay both routes and errors.
      procedure Extra_Row
        (Line : String; F : Field_Array; Cols, Num : Positive);
      procedure Extra_Row
        (Line : String; F : Field_Array; Cols, Num : Positive)
      is
         function Field (I : Positive) return String
         is (Line (F (I).First .. F (I).Last));
         function Number (I : Positive) return Long_Float;
         function Number (I : Positive) return Long_Float is
            V : Long_Float;
         begin
            Assert (Parse (Field (I), V), "extra number" & Num'Image);
            return V;
         end Number;
         function Arg (I : Positive) return Real
         is (if Field (I + 1) = "-" then 0.0 else Real (Number (I + 1)));
         Name           : constant String := Field (1);
         Context        : constant String := Name & Num'Image;
         function Gap (A, B : Long_Float) return Long_Float
         is (if Name = "tracker_surface_azimuth"
             then Long_Float'Min (abs (A - B), abs (360.0 - abs (A - B)))
             else abs (A - B));
         E              : constant Positive := Cols - 4;
         R              : Result;
         S              : G.Surface_Result;
         O, X, Bound, Y : Long_Float;
      begin
         if Name = "tracker_ideal_rotation" then
            R := G.Tracker_Ideal_Rotation (Arg (1), Arg (2), Arg (3), Arg (4));
         elsif Name = "tracker_rotation" then
            R :=
              G.Tracker_Rotation
                (Arg (1),
                 Arg (2),
                 Arg (3),
                 Arg (4),
                 Arg (5),
                 Arg (6),
                 Arg (7) /= 0.0);
         elsif Name in "tracker_surface" | "tracker_surface_azimuth" then
            S := G.Tracker_Surface (Arg (1), Arg (2), Arg (3));
            R :=
              (if not S.Ok
               then (False, S.Failure)
               else
                 (True,
                  (if Name = "tracker_surface"
                   then S.Value.Tilt
                   else S.Value.Azimuth)));
         elsif Name = "profile_angle" then
            R := G.Profile_Angle (Arg (1), Arg (2), Arg (3));
         elsif Name = "masking_angle" then
            R := G.Masking_Angle (Arg (1), Arg (2), Arg (3));
         elsif Name = "row_shaded_fraction" then
            R := G.Row_Shaded_Fraction (Arg (1), Arg (2), Arg (3));
         else
            Assert (Name = "masked_sky_view_factor", Context);
            R := G.Masked_Sky_View_Factor (Arg (1), Arg (2));
         end if;
         if Field (E) = "-" then
            Assert (R.Ok, Context & " unexpected error");
            Y := Long_Float (R.Value);
            O := Number (E + 1);
            X := Number (E + 4);
            Bound := Number (E + 3) * Eps * Number (E + 2);
            Assert (Gap (Y, O) <= Bound, Context & " route O");
            Assert (Gap (Y, X) <= Bound + Gap (X, O), Context & " route X");
         else
            Assert
              (Tag (R)
               = (if Cols = 9 and then Field (E) /= "NoValue"
                  then "InvalidInput:" & Field (E)
                  else Field (E)),
               Context & " " & Tag (R));
         end if;
      end Extra_Row;
      function Tracker_Replay is new Read (Extra_Row, 13);
      function Shading_Replay is new Read (Extra_Row, 9);
      procedure Properties;
      procedure Properties is
         Tol               : constant Real := 64.0 * Real'Model_Epsilon;
         Ideal, Best, P, Q : Real;
         type Pair is array (1 .. 2) of Real;
         type Pairs is array (Positive range <>) of Pair;
         function At_Rotation (R, B, A, Z, Sun : Real) return Real;
         function At_Rotation (R, B, A, Z, Sun : Real) return Real is
            S : constant G.Surface_Result := G.Tracker_Surface (R, B, A);
         begin
            return
              G.Cos_Angle_Of_Incidence (S.Value.Tilt, S.Value.Azimuth, Z, Sun)
                .Value;
         end At_Rotation;
      begin
         --  Given a plane and sun, swapping their angles preserves incidence.
         for Z of Reals'([0.0, 10.0, 45.0, 80.0, 120.0]) loop
            for A of Pairs'([[30.0, 180.0], [75.0, 90.0]]) loop
               P := G.Cos_Angle_Of_Incidence (A (1), A (2), Z, 135.0).Value;
               Q := G.Cos_Angle_Of_Incidence (Z, 135.0, A (1), A (2)).Value;
               Must (Near (P, Q, 8.0 * Real'Model_Epsilon), "symmetry");
               Must (P in -1.0 .. 1.0, "incidence range");
            end loop;
         end loop;
         Must
           (abs G.Tracker_Ideal_Rotation (40.0, 180.0, 0.0, 180.0).Value
            <= Tol,
            "noon ideal");
         Must
           (abs G.Tracker_Rotation (40.0, 180.0, 0.0, 180.0, 60.0, 0.4, True)
                  .Value
            <= Tol,
            "noon tracker");
         for Axis of Pairs'([[0.0, 180.0], [10.0, 180.0], [20.0, 200.0]]) loop
            for Sun of
              Pairs'
                ([[30.0, 100.0], [50.0, 140.0], [70.0, 250.0], [80.0, 290.0]])
            loop
               Ideal :=
                 G.Tracker_Ideal_Rotation
                   (Sun (1), Sun (2), Axis (1), Axis (2))
                   .Value;
               Best :=
                 At_Rotation (Ideal, Axis (1), Axis (2), Sun (1), Sun (2));
               for D of Reals'([-20.0, -5.0, -0.5, 0.5, 5.0, 20.0]) loop
                  Must
                    (Best
                     >= At_Rotation
                          (Ideal + D, Axis (1), Axis (2), Sun (1), Sun (2))
                        - Tol,
                     "ideal maximizes incidence");
               end loop;
            end loop;
         end loop;
      end Properties;
      procedure Shading_Properties;
      procedure Shading_Properties is
         package M is new Ada.Numerics.Generic_Elementary_Functions (Real);
         Tol                                   : constant Real :=
           64.0 * Real'Model_Epsilon;
         Ideal, Theta, Cutoff, Previous, Shade : Real;
         type Pair is array (1 .. 2) of Real;
         type Pairs is array (Positive range <>) of Pair;
      begin
         for Gcr of Reals'([0.3, 0.5, 1.0]) loop
            for Sun of
              Pairs'
                ([[20.0, 100.0], [60.0, 110.0], [80.0, 95.0], [75.0, 265.0]])
            loop
               Ideal :=
                 G.Tracker_Ideal_Rotation (Sun (1), Sun (2), 0.0, 180.0).Value;
               Theta :=
                 G.Tracker_Rotation
                   (Sun (1), Sun (2), 0.0, 180.0, 90.0, Gcr, True)
                   .Value;
               Must
                 (Gcr * M.Cos ((Ideal - Theta) * Real (Pi / 180.0))
                  <= abs M.Cos (Ideal * Real (Pi / 180.0)) + Tol,
                  "backtracking leaves no shade");
            end loop;
            for B of Reals'([0.0, 10.0, 45.0, 90.0]) loop
               Must
                 (abs G.Masking_Angle (B, Gcr, 1.0).Value <= Tol,
                  "top has no masking");
               Cutoff := G.Masking_Angle (B, Gcr, 0.0).Value;
               if Cutoff > Tol then
                  Must
                    (G.Row_Shaded_Fraction (Cutoff / 2.0, B, Gcr).Value > 0.0,
                     "below cutoff");
               end if;
               Previous := 1.0;
               for A in 1 .. 89 loop
                  Shade := G.Row_Shaded_Fraction (Real (A), B, Gcr).Value;
                  Must (Shade <= Previous + Tol, "shade decreases");
                  if Real (A) >= Cutoff then
                     Must (Shade <= Tol, "above cutoff");
                  end if;
                  Previous := Shade;
               end loop;
               Must
                 (Near
                    (G.Masked_Sky_View_Factor (B, 0.0).Value,
                     M.Cos (B * Real (Pi / 360.0))**2,
                     Tol),
                  "open sky");
            end loop;
         end loop;
      end Shading_Properties;
      procedure Seam_Properties;
      procedure Seam_Properties is
         Surface : G.Surface_Result;
      begin
         for R of
           Reals'
             ([0.0,
               1.0E-12,
               -1.0E-12,
               1.0E-6,
               -1.0E-6,
               1.0E-3,
               -1.0E-3,
               0.5,
               -0.5])
         loop
            for B of Reals'([0.0, 1.0E-6, 10.0, 30.0, 60.0, 89.0]) loop
               for A of
                 Reals'
                   ([-360.0,
                     -180.0,
                     -1.0E-6,
                     0.0,
                     1.0E-6,
                     179.999,
                     180.0,
                     180.001,
                     359.999,
                     360.0])
               loop
                  Surface := G.Tracker_Surface (R, B, A);
                  Must
                    (Surface.Ok
                     and then Surface.Value.Azimuth >= 0.0
                     and then Surface.Value.Azimuth < 360.0,
                     "azimuth seam");
               end loop;
            end loop;
         end loop;
      end Seam_Properties;
      procedure Check is
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      begin
         Assert (Replay ("../tests/fixtures/values" & Suffix).Ok, "geometry");
         Assert
           (Rows
            = (if Real'Machine_Mantissa = 24
               then [509, 19, 24, 30]
               else [576, 19, 24, 30]),
            "geometry fixture rows");
         Assert (Errors = [16, 6, 8, 8], "geometry fixture error rows");
         declare
            Tracker : constant Status :=
              Tracker_Replay ("../tests/data/tracker" & Suffix);
            Shading : constant Status :=
              Shading_Replay ("../tests/data/row_shading" & Suffix);
         begin
            Assert (Tracker.Ok and then Tracker.Rows = 1680, Image (Tracker));
            Assert (Shading.Ok and then Shading.Rows = 28, Image (Shading));
         end;
         Rust_Tests;
         Tracker_Tests;
         Properties;
         Shading_Properties;
         Seam_Properties;
      end Check;
   end Precision_Checks;
   package Float_Checks is new Precision_Checks (Float);
   package Long_Float_Checks is new Precision_Checks (Long_Float);
   procedure Cross_Precision;
   procedure Cross_Precision is
      package F is new Geometry.Generic_Models (Float);
      package D is new Geometry.Generic_Models (Long_Float);
      use type Interfaces.Unsigned_64;
      State : Interfaces.Unsigned_64 := 16#9E37_79B9_7F4A_7C15#;
      type Float_Array is array (Positive range <>) of Float;
      Z, A  : Float;
      B     : Long_Float;
   begin
      for I in 0 .. 199 loop
         State :=
           State * 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407;
         Z :=
           (if I = 0
            then 90.0
            else Float (Interfaces.Shift_Right (State, 48)) / 65_536.0 * 90.0);
         Assert
           (F.Relative_Air_Mass (Z).Value
            = Float (D.Relative_Air_Mass (Long_Float (Z)).Value),
            "rounded once");
      end loop;
      for Zenith of Float_Array'([0.0, 20.0, 50.0, 70.0, 85.0]) loop
         A := F.Relative_Air_Mass (Zenith).Value;
         B := D.Relative_Air_Mass (Long_Float (Zenith)).Value;
         Assert
           (abs (Long_Float (A) - B)
            <= 64.0 * Long_Float (Float'Model_Epsilon) * B,
            "air mass precision");
         A := F.Cos_Angle_Of_Incidence (30.0, 180.0, Zenith, 150.0).Value;
         B :=
           D.Cos_Angle_Of_Incidence (30.0, 180.0, Long_Float (Zenith), 150.0)
             .Value;
         Assert
           (abs (Long_Float (A) - B)
            <= 16.0 * Long_Float (Float'Model_Epsilon),
            "incidence precision");
      end loop;
   end Cross_Precision;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Cross_Precision;
      Float_Checks.Check;
      Long_Float_Checks.Check;
   end Run;
end Geometry_Checks;
