with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Solar;
with Ricemath_Solar.Geometry;
with Ricemath_Solar.Position;
with Ricemath_Solar.Time;
with Ricemath_Solar.Transposition;

package body Second_Half_Tests is
   use AUnit.Assertions;
   use Ricemath_Solar;
   package GM is new Ricemath_Solar.Geometry.Generic_Models (Long_Float);
   package PM is new Ricemath_Solar.Position.Generic_Models (Long_Float);
   package TM renames Ricemath_Solar.Time;
   package TP is new Ricemath_Solar.Transposition.Generic_Models (Long_Float);

   Reference : constant String := "../tests/data/uncertain_reference.tsv";

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-9 * Long_Float'Max (1.0, abs B));

   procedure Test_Reference (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Cols  : array (1 .. 40) of String (1 .. 80) :=
              [others => [others => ' ']];
            Lens  : array (1 .. 40) of Natural := [others => 0];
            N     : Natural := 0;
            First : Positive := Line'First;
         begin
            for I in Line'First .. Line'Last + 1 loop
               if I > Line'Last or else Line (I) = ASCII.HT then
                  N := N + 1;
                  Lens (N) := I - First;
                  Cols (N) (1 .. Lens (N)) := Line (First .. I - 1);
                  First := I + 1;
               end if;
            end loop;
            declare
               Name : constant String := Cols (1) (1 .. Lens (1));
               function V (I : Positive) return Long_Float
               is (Long_Float'Value (Cols (2 + I) (1 .. Lens (2 + I))));
               function U (I : Positive) return Long_Float
               is (Long_Float'Value (Cols (9 + I) (1 .. Lens (9 + I))));
               function X (I : Positive) return GM.Measured
               is ((Value => V (I), Std_Dev => U (I)));
               Want : constant Long_Float :=
                 (if Name'Length > 0
                    and then Lens (24) > 0
                    and then Cols (24) (1) /= '-'
                    and then Cols (24) (1) /= 's'
                  then Long_Float'Value (Cols (24) (1 .. Lens (24)))
                  else -1.0);
            begin
               if Name = "tracker_ideal_rotation" then
                  declare
                     P : constant GM.Types.Result :=
                       GM.Tracker_Ideal_Rotation (V (1), V (2), V (3), V (4));
                     R : constant GM.Measured_Result :=
                       GM.Tracker_Ideal_Rotation (X (1), X (2), X (3), X (4));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (GM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (GM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "tracker_rotation" then
                  declare
                     P : constant GM.Types.Result :=
                       GM.Tracker_Rotation
                         (V (1), V (2), V (3), V (4), V (5), V (6), True);
                     R : constant GM.Measured_Result :=
                       GM.Tracker_Rotation
                         (X (1), X (2), X (3), X (4), X (5), X (6), True);
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (GM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (GM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name in "tracker_surface.tilt" | "tracker_surface.azimuth"
               then
                  declare
                     P    : constant GM.Surface_Result :=
                       GM.Tracker_Surface (V (1), V (2), V (3));
                     R    : constant GM.Measured_Surface :=
                       GM.Tracker_Surface (X (1), X (2), X (3));
                     Tilt : constant Boolean := Name = "tracker_surface.tilt";
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       ((if Tilt
                         then GM.M.Value (R.Tilt) = P.Value.Tilt
                         else GM.M.Value (R.Azimuth) = P.Value.Azimuth),
                        Name & ": nominal is bit-identical");
                     Assert
                       (Close
                          (GM.M.Std_Dev (if Tilt then R.Tilt else R.Azimuth),
                           Want),
                        Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "sunset_hour_angle" then
                  declare
                     P : constant PM.Types.Result :=
                       PM.Sunset_Hour_Angle (V (1), V (2));
                     R : constant PM.Measured_Result :=
                       PM.Sunset_Hour_Angle
                         ((Value => V (1), Std_Dev => U (1)),
                          (Value => V (2), Std_Dev => U (2)));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (PM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (PM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "relative_air_mass" then
                  declare
                     P : constant GM.Types.Result :=
                       GM.Relative_Air_Mass (V (1));
                     R : constant GM.Measured_Result :=
                       GM.Relative_Air_Mass (X (1));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (GM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (GM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "row_shaded_fraction" then
                  declare
                     P : constant GM.Types.Result :=
                       GM.Row_Shaded_Fraction (V (1), V (2), V (3));
                     R : constant GM.Measured_Result :=
                       GM.Row_Shaded_Fraction (X (1), X (2), X (3));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (GM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (GM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "reindl_sky_diffuse" then
                  declare
                     function Y (I : Positive) return TP.Measured
                     is ((Value => V (I), Std_Dev => U (I)));
                     P : constant TP.Result :=
                       TP.Reindl_Sky_Diffuse
                         (V (1), V (2), V (3), V (4), V (5), V (6), V (7),
                          V (8));
                     R : constant TP.Measured_Result :=
                       TP.Reindl_Sky_Diffuse
                         (Y (1), Y (2), Y (3), Y (4), Y (5), Y (6), Y (7),
                          Y (8));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (TP.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (TP.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "unix_to_julian_day" then
                  declare
                     P : constant Long_Float_Types.Result :=
                       TM.Unix_To_Julian_Day (V (1));
                     R : constant TM.Measured_Result :=
                       TM.Unix_To_Julian_Day
                         ((Value => V (1), Std_Dev => U (1)));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (TM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (TM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               end if;
            end;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 10, "too few reference rows");
   end Test_Reference;

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant TM.Measured_Result :=
        TM.Unix_To_Julian_Day ((Value => 0.0, Std_Dev => -1.0));
      S : constant GM.Measured_Surface :=
        GM.Tracker_Surface
          (GM.M.Exact (200.0), GM.M.Exact (0.0), GM.M.Exact (0.0));
   begin
      Assert (not R.Ok, "a negative std_dev is rejected");
      Assert (not S.Ok, "rotation outside [-180, 180] is rejected");
   end Test_Rules;

   overriding
   function Name (T : Second_Half_Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Second half measured forms"));

   overriding
   procedure Register_Tests (T : in out Second_Half_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Reference'Access, "reference rows");
      Register_Routine (T, Test_Rules'Access, "error rules");
   end Register_Tests;
end Second_Half_Tests;
