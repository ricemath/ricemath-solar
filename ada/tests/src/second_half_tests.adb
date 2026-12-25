with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Solar;
with Ricemath_Solar.Delta_T;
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
   procedure Test_Reindl (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Perez (T : in out AUnit.Test_Cases.Test_Case'Class);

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
               elsif Name = "profile_angle" then
                  declare
                     P : constant GM.Types.Result :=
                       GM.Profile_Angle (V (1), V (2), V (3));
                     R : constant GM.Measured_Result :=
                       GM.Profile_Angle (X (1), X (2), X (3));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (GM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (GM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "masking_angle" then
                  declare
                     P : constant GM.Types.Result :=
                       GM.Masking_Angle (V (1), V (2), V (3));
                     R : constant GM.Measured_Result :=
                       GM.Masking_Angle (X (1), X (2), X (3));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (GM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (GM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "masked_sky_view_factor" then
                  declare
                     P : constant GM.Types.Result :=
                       GM.Masked_Sky_View_Factor (V (1), V (2));
                     R : constant GM.Measured_Result :=
                       GM.Masked_Sky_View_Factor (X (1), X (2));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (GM.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (GM.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "isotropic_sky_diffuse" then
                  declare
                     P : constant TP.Types.Result :=
                       TP.Isotropic_Sky_Diffuse (V (1), V (2));
                     R : constant TP.Measured_Result :=
                       TP.Isotropic_Sky_Diffuse
                         ((V (1), U (1)), (V (2), U (2)));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (TP.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (TP.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "king_sky_diffuse" then
                  declare
                     P : constant TP.Types.Result :=
                       TP.King_Sky_Diffuse (V (1), V (2), V (3), V (4));
                     R : constant TP.Measured_Result :=
                       TP.King_Sky_Diffuse
                         ((V (1), U (1)),
                          (V (2), U (2)),
                          (V (3), U (3)),
                          (V (4), U (4)));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (TP.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (TP.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "klucher_sky_diffuse" then
                  declare
                     P : constant TP.Types.Result :=
                       TP.Klucher_Sky_Diffuse
                         (V (1), V (2), V (3), V (4), V (5), V (6));
                     R : constant TP.Measured_Result :=
                       TP.Klucher_Sky_Diffuse
                         ((V (1), U (1)),
                          (V (2), U (2)),
                          (V (3), U (3)),
                          (V (4), U (4)),
                          (V (5), U (5)),
                          (V (6), U (6)));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (TP.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert (Close (TP.M.Std_Dev (R.Out_Value), Want), Name);
                  end;
                  Rows := Rows + 1;
               elsif Name = "delta_t" then
                  declare
                     P : constant Long_Float_Types.Result :=
                       Ricemath_Solar.Delta_T.Delta_T (V (1));
                     R : constant Ricemath_Solar.Delta_T.Measured_Result :=
                       Ricemath_Solar.Delta_T.Delta_T ((V (1), U (1)));
                  begin
                     Assert (P.Ok and then R.Ok, Name & ": ok");
                     Assert
                       (Ricemath_Solar.Delta_T.M.Value (R.Out_Value) = P.Value,
                        Name & ": nominal is bit-identical");
                     Assert
                       (Close
                          (Ricemath_Solar.Delta_T.M.Std_Dev (R.Out_Value),
                           Want),
                        Name);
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

   --  The reference table holds 7 inputs per row; Reindl has 8. The standard
   --  deviation is checked against a central difference of the plain form.
   procedure Test_Reindl (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Vec is array (1 .. 8) of Long_Float;
      Base : constant Vec :=
        [30.0, 180.0, 40.0, 150.0, 800.0, 900.0, 100.0, 1361.0];
      Sd   : constant Vec := [0.5, 1.0, 0.5, 1.0, 20.0, 20.0, 5.0, 2.0];
      function Plain (X : Vec) return Long_Float
      is (TP.Reindl_Sky_Diffuse
            (X (1), X (2), X (3), X (4), X (5), X (6), X (7), X (8))
            .Value);
      function Y (I : Positive) return TP.Measured
      is ((Value => Base (I), Std_Dev => Sd (I)));
      R    : constant TP.Measured_Result :=
        TP.Reindl_Sky_Diffuse
          (Y (1), Y (2), Y (3), Y (4), Y (5), Y (6), Y (7), Y (8));
      Sum  : Long_Float := 0.0;
      function Root (X : Long_Float) return Long_Float
      renames Ada.Numerics.Long_Elementary_Functions.Sqrt;
   begin
      Assert (R.Ok, "reindl: ok");
      Assert
        (TP.M.Value (R.Out_Value) = Plain (Base),
         "reindl: nominal is bit-identical");
      for I in Vec'Range loop
         declare
            H  : constant Long_Float := Sd (I) * 1.0E-4;
            Lo : Vec := Base;
            Hi : Vec := Base;
            D  : Long_Float;
         begin
            Lo (I) := Base (I) - H;
            Hi (I) := Base (I) + H;
            D := (Plain (Hi) - Plain (Lo)) / (2.0 * H);
            Sum := Sum + (D * Sd (I))**2;
         end;
      end loop;
      Assert
        (abs (TP.M.Std_Dev (R.Out_Value) - Root (Sum)) <= 1.0E-6 * Root (Sum),
         "reindl: std_dev matches the finite difference");
   end Test_Reindl;

   --  The Perez fixture rows (columns: name, a1 to a8, part, error, o, scale,
   --  k): the plain form agrees with o to k eps scale, the Measured form has
   --  the same nominal value, and its Std_Dev matches a central difference.
   procedure Test_Perez (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File    : Ada.Text_IO.File_Type;
      Rows    : Natural := 0;
      Checked : Natural := 0;
      type Vec is array (1 .. 8) of Long_Float;
      function Plain (X : Vec) return Long_Float
      is (TP.Perez_Sky_Diffuse
            (X (1), X (2), X (3), X (4), X (5), X (6), X (7), X (8))
            .Value);
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "../tests/data/perez_sky_diffuse.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Cols  : array (1 .. 16) of String (1 .. 40) :=
              [others => [others => ' ']];
            Lens  : array (1 .. 16) of Natural := [others => 0];
            N     : Natural := 0;
            First : Positive := Line'First;
         begin
            for I in Line'First .. Line'Last + 1 loop
               if I > Line'Last or else Line (I) = ASCII.HT then
                  N := N + 1;
                  if N <= 16 and then I - First <= 40 then
                     Lens (N) := I - First;
                     Cols (N) (1 .. Lens (N)) := Line (First .. I - 1);
                  end if;
                  First := I + 1;
               end if;
            end loop;
            if N >= 14
              and then Cols (1) (1 .. Lens (1)) = "perez_sky_diffuse"
              and then Cols (11) (1 .. Lens (11)) = "-"
              and then Cols (12) (1 .. Lens (12)) /= "-"
            then
               declare
                  X     : Vec;
                  Sd    : constant Vec :=
                    [0.5, 1.0, 0.5, 1.0, 20.0, 5.0, 2.0, 0.05];
                  Want  : constant Long_Float :=
                    Long_Float'Value (Cols (12) (1 .. Lens (12)));
                  Bound : constant Long_Float :=
                    Long_Float'Value (Cols (14) (1 .. Lens (14)))
                    * 2.0**(-52)
                    * Long_Float'Value (Cols (13) (1 .. Lens (13)));
                  Sum   : Long_Float := 0.0;
                  function Y (I : Positive) return TP.Measured
                  is ((Value => X (I), Std_Dev => Sd (I)));
               begin
                  for I in Vec'Range loop
                     X (I) :=
                       Long_Float'Value (Cols (I + 1) (1 .. Lens (I + 1)));
                  end loop;
                  Assert
                    (abs (Plain (X) - Want) <= Bound,
                     "perez: plain vs fixture");
                  declare
                     R : constant TP.Measured_Result :=
                       TP.Perez_Sky_Diffuse
                         (Y (1),
                          Y (2),
                          Y (3),
                          Y (4),
                          Y (5),
                          Y (6),
                          Y (7),
                          Y (8));
                  begin
                     Assert (R.Ok, "perez: ok");
                     Assert
                       (TP.M.Value (R.Out_Value) = Plain (X),
                        "perez: nominal is bit-identical");
                     for I in Vec'Range loop
                        exit when
                          Checked >= 3
                          or else X (1) < 1.0
                          or else X (3) < 1.0
                          or else X (3) > 80.0;
                        declare
                           H  : constant Long_Float := Sd (I) * 1.0E-6;
                           Lo : Vec := X;
                           Hi : Vec := X;
                           D  : Long_Float;
                        begin
                           Lo (I) := X (I) - H;
                           Hi (I) := X (I) + H;
                           D := (Plain (Hi) - Plain (Lo)) / (2.0 * H);
                           Sum := Sum + (D * Sd (I))**2;
                        end;
                     end loop;
                     --  Rows next to a clamp or a bin edge are skipped: the
                     --  difference quotient is not smooth there.
                     if X (1) >= 1.0
                       and then X (3) >= 1.0
                       and then X (3) <= 80.0
                       and then Checked < 3
                     then
                        Checked := Checked + 1;
                        Assert
                          (abs (TP.M.Std_Dev (R.Out_Value)
                                - Ada.Numerics.Long_Elementary_Functions.Sqrt
                                    (Sum))
                           <= 1.0E-4 * (1.0 + TP.M.Std_Dev (R.Out_Value)),
                           "perez: std_dev matches the finite difference");
                     end if;
                  end;
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 3, "perez: too few rows");
   end Test_Perez;

   overriding
   function Name (T : Second_Half_Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Second half measured forms"));

   overriding
   procedure Register_Tests (T : in out Second_Half_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Reference'Access, "reference rows");
      Register_Routine (T, Test_Rules'Access, "error rules");
      Register_Routine (T, Test_Reindl'Access, "reindl std_dev");
      Register_Routine (T, Test_Perez'Access, "perez fixture rows");
   end Register_Tests;
end Second_Half_Tests;
