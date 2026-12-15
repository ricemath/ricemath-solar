with Ricemath_Solar.Geometry;

separate (Fixture_Tests)
package body Geometry_Checks is
   --  Error cases pass IEEE NaN and infinity to the public checks.
   pragma Suppress (Validity_Check);
   pragma Suppress (Range_Check);
   use Ricemath_Solar;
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
      procedure Tracker_Tests is
         Nan : constant Real := Real (Lm.Log (-1.0));
         Eight : constant Real := 8.0 * Real'Model_Epsilon;
         S : G.Surface_Result;
         R : Result;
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
         Must (Tag (G.Tracker_Ideal_Rotation (0.0, 0.0, 0.0, 0.0)) = "-",
               "overhead sun is finite");
         R := G.Tracker_Rotation (95.0, 0.0, 0.0, 0.0, 45.0, 0.4, True);
         Must (Tag (R) = "NoValue", "sun below the horizon");
         R := G.Tracker_Rotation (60.0, 90.0, 0.0, 0.0, 45.0, 0.4, False);
         Must (R.Ok and then R.Value <= 45.0 and then R.Value >= -45.0,
               "max angle");
         Invalid_Is
           (G.Tracker_Rotation (60.0, 90.0, 0.0, 0.0, 0.0, 0.4, True),
            "max_angle");
         Invalid_Is
           (G.Tracker_Rotation (60.0, 90.0, 0.0, 0.0, 45.0, 1.5, True),
            "gcr");
         Invalid_Is (G.Tracker_Ideal_Rotation (Nan, 0.0, 0.0, 0.0),
                     "solar_zenith");
         Invalid_Is (G.Profile_Angle (10.0, 400.0, 0.0), "solar_azimuth");
         Must (Tag (G.Profile_Angle (91.0, 0.0, 0.0)) = "NoValue",
               "profile below horizon");
         Must (G.Masking_Angle (0.0, 0.5, 0.5).Value = 0.0, "flat masking");
         Invalid_Is (G.Masking_Angle (10.0, 0.0, 0.5), "gcr");
         Must (G.Row_Shaded_Fraction (30.0, 30.0, 0.5).Ok, "shade ok");
         Must (G.Row_Shaded_Fraction (30.0, 30.0, 0.5).Value in 0.0 .. 1.0,
               "shade fraction");
         Must (Tag (G.Row_Shaded_Fraction (0.0, 0.0, 0.5)) = "NoValue",
               "parallel plane");
         Must (Tag (G.Row_Shaded_Fraction (100.0, 80.0, 0.5)) = "NoValue",
               "behind plane");
         Must (Near (G.Masked_Sky_View_Factor (0.0, 0.0).Value, 1.0, Eight),
               "view factor 1");
         Must (Near (G.Masked_Sky_View_Factor (90.0, 90.0).Value, 0.0, Eight),
               "view factor 0");
         Invalid_Is (G.Masked_Sky_View_Factor (91.0, 0.0), "surface_tilt");
         Invalid_Is (G.Masked_Sky_View_Factor (0.0, Nan), "masking_angle");
      end Tracker_Tests;
      procedure Check is
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      begin
         Assert (Replay ("../tests/fixtures/values" & Suffix).Ok, "geometry");
         Assert
           (Rows = (if Real'Machine_Mantissa = 24
                    then [509, 19, 24, 30]
                    else [576, 19, 24, 30]),
            "geometry fixture rows");
         Assert
           (Errors = [16, 6, 8, 8], "geometry fixture error rows");
         Rust_Tests;
         Tracker_Tests;
      end Check;
   end Precision_Checks;
   package Float_Checks is new Precision_Checks (Float);
   package Long_Float_Checks is new Precision_Checks (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Check;
      Long_Float_Checks.Check;
   end Run;
end Geometry_Checks;
