with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Solar;
with Ricemath_Solar.Cell_Temperature;
with Ricemath_Solar.Iam;
with Ricemath_Solar.Spa_Geocentric;
with Ricemath_Solar.Position;
with Ricemath_Solar.Spa_Topocentric;

package body Uncertain_Tests is
   use AUnit.Assertions;
   use Ricemath_Solar;
   package CT is new
     Ricemath_Solar.Cell_Temperature.Generic_Models (Long_Float);
   package IM is new Ricemath_Solar.Iam.Generic_Models (Long_Float);
   use type CT.M.Note_Kind;
   use type IM.M.Note_Kind;

   Reference : constant String := "../tests/data/uncertain_reference.tsv";

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-9 * Long_Float'Max (1.0, abs B));

   function Plain_Of
     (Name : String; V : CT.M.Real_Array) return CT.Types.Result;
   function Measured_Of
     (Name : String; V, U : CT.M.Real_Array; R : CT.Correlation)
      return CT.Measured_Result;
   procedure Test_Reference (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Iam_Reference (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Iam_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Geocentric (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Topocentric (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Solar_Position (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Sun_Times (T : in out AUnit.Test_Cases.Test_Case'Class);

   function Plain_Of
     (Name : String; V : CT.M.Real_Array) return CT.Types.Result
   is (if Name = "sandia_module_temperature"
       then CT.Sandia_Module_Temperature (V (1), V (2), V (3), V (4), V (5))
       elsif Name = "sandia_cell_temperature"
       then
         CT.Sandia_Cell_Temperature (V (1), V (2), V (3), V (4), V (5), V (6))
       elsif Name = "faiman_temperature"
       then CT.Faiman_Temperature (V (1), V (2), V (3), V (4), V (5))
       elsif Name = "pvsyst_temperature"
       then
         CT.Pvsyst_Temperature
           (V (1), V (2), V (3), V (4), V (5), V (6), V (7))
       elsif Name = "ross_temperature"
       then CT.Ross_Temperature (V (1), V (2), V (3))
       elsif Name = "noct_simple_temperature"
       then CT.Noct_Simple_Temperature (V (1), V (2), V (3), V (4), V (5))
       else
         CT.Generic_Linear_Temperature
           (V (1), V (2), V (3), V (4), V (5), V (6), V (7)));

   function Measured_Of
     (Name : String; V, U : CT.M.Real_Array; R : CT.Correlation)
      return CT.Measured_Result
   is
      function M (I : Positive) return CT.Measured
      is ((Value => V (I), Std_Dev => U (I)));
   begin
      if Name = "sandia_module_temperature" then
         return
           CT.Sandia_Module_Temperature (M (1), M (2), M (3), M (4), M (5), R);
      elsif Name = "sandia_cell_temperature" then
         return
           CT.Sandia_Cell_Temperature
             (M (1), M (2), M (3), M (4), M (5), M (6), R);
      elsif Name = "faiman_temperature" then
         return CT.Faiman_Temperature (M (1), M (2), M (3), M (4), M (5), R);
      elsif Name = "pvsyst_temperature" then
         return
           CT.Pvsyst_Temperature
             (M (1), M (2), M (3), M (4), M (5), M (6), M (7), R);
      elsif Name = "ross_temperature" then
         return CT.Ross_Temperature (M (1), M (2), M (3), R);
      elsif Name = "noct_simple_temperature" then
         return
           CT.Noct_Simple_Temperature (M (1), M (2), M (3), M (4), M (5), R);
      end if;
      return
        CT.Generic_Linear_Temperature
          (M (1), M (2), M (3), M (4), M (5), M (6), M (7), R);
   end Measured_Of;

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
            begin
               if Name'Length > 12
                 and then Name (Name'Last - 11 .. Name'Last) = "_temperature"
               then
                  declare
                     NIn : constant Natural :=
                       (if Name
                           in "sandia_module_temperature"
                            | "faiman_temperature"
                            | "noct_simple_temperature"
                        then 5
                        elsif Name = "sandia_cell_temperature"
                        then 6
                        elsif Name = "ross_temperature"
                        then 3
                        else 7);
                     V   : CT.M.Real_Array (1 .. NIn);
                     U   : CT.M.Real_Array (1 .. NIn);
                  begin
                     for I in 1 .. NIn loop
                        V (I) :=
                          Long_Float'Value (Cols (2 + I) (1 .. Lens (2 + I)));
                        U (I) :=
                          Long_Float'Value (Cols (9 + I) (1 .. Lens (9 + I)));
                     end loop;
                     declare
                        P    : constant CT.Types.Result := Plain_Of (Name, V);
                        R    : constant CT.Measured_Result :=
                          Measured_Of (Name, V, U, CT.M.No_Correlation);
                        Want : constant Long_Float :=
                          Long_Float'Value (Cols (24) (1 .. Lens (24)));
                     begin
                        Assert (P.Ok and then R.Ok, Name & ": ok");
                        Assert
                          (CT.M.Value (R.Out_Value) = P.Value,
                           Name & ": nominal is bit-identical");
                        for I in 1 .. NIn loop
                           Assert
                             (Close
                                (CT.M.Gradient (R.Out_Value, I),
                                 Long_Float'Value
                                   (Cols (16 + I) (1 .. Lens (16 + I)))),
                              Name & ": gradient" & I'Image);
                        end loop;
                        Assert
                          (Want >= 0.0
                           and then Close (CT.M.Std_Dev (R.Out_Value), Want),
                           Name & ": std_dev");
                     end;
                     Rows := Rows + 1;
                  end;
               end if;
            end;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows > 0, "no reference rows");
   end Test_Reference;

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use CT;
      function X (V : Long_Float) return Measured
      is (M.Exact (V));
      R    : Measured_Result;
      Two  : constant Long_Float := Long_Float'Value ("2.0");
      Huge : constant Long_Float := Long_Float'Last * Two;
   begin
      --  Entirely exact inputs: zero standard deviation.
      R := Ross_Temperature (X (800.0), X (25.0), X (45.0));
      Assert (R.Ok and then M.Std_Dev (R.Out_Value) = 0.0, "exact");
      --  Correlation: ross, perfect correlation of poa and noct.
      declare
         C   : constant Correlation (1 .. 3, 1 .. 3) :=
           [[1.0, 0.0, 0.5], [0.0, 1.0, 0.0], [0.5, 0.0, 1.0]];
         A   : constant Measured := (800.0, 10.0);
         N   : constant Measured := (45.0, 2.0);
         I   : constant Measured_Result := Ross_Temperature (A, X (25.0), N);
         K   : constant Measured_Result :=
           Ross_Temperature (A, X (25.0), N, C);
         G1  : constant Long_Float := 25.0 / 800.0;
         G3  : constant Long_Float := 1.0;
         Var : constant Long_Float :=
           G1 * G1 * 100.0 + G3 * G3 * 4.0 + 2.0 * G1 * G3 * 10.0 * 2.0 * 0.5;
      begin
         Assert
           (Close (M.Std_Dev (I.Out_Value)**2, G1 * G1 * 100.0 + 4.0),
            "identity");
         Assert (Close (M.Std_Dev (K.Out_Value)**2, Var), "correlated");
      end;
      --  Invalid deviation and nominal values.
      R := Ross_Temperature ((800.0, -1.0), X (25.0), X (45.0));
      Assert
        (not R.Ok
         and then R.Failure.Kind = Invalid_Input
         and then Texts.To_String (R.Failure.Name) = "std_dev",
         "std_dev");
      R := Ross_Temperature ((800.0, Huge), X (25.0), X (45.0));
      Assert (not R.Ok, "infinite std_dev");
      R := Ross_Temperature (X (-1.0), X (25.0), X (45.0));
      Assert
        (not R.Ok and then Texts.To_String (R.Failure.Name) = "poa_global",
         "plain error kept");
      --  Near limit: success with a note naming the input.
      R := Ross_Temperature ((10.0, 8.0), X (25.0), X (45.0));
      Assert
        (R.Ok and then M.Note_Of (R.Out_Value).Kind = M.Near_Limit,
         "near limit");
      Assert
        (M.Image (M.Note_Of (R.Out_Value))
         = "near_limit: input poa_global is within two standard "
           & "deviations of its limit",
         "image");
   end Test_Rules;

   procedure Test_Iam_Reference (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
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
               NIn  : constant Natural :=
                 (if Name = "schlick_iam"
                  then 1
                  elsif Name in "ashrae_iam" | "martin_ruiz_iam"
                  then 2
                  elsif Name = "physical_iam"
                  then 4
                  else 0);
            begin
               if NIn > 0 then
                  declare
                     V : IM.M.Real_Array (1 .. 4) := [others => 0.0];
                     U : IM.M.Real_Array (1 .. 4) := [others => 0.0];
                  begin
                     for I in 1 .. NIn loop
                        V (I) :=
                          Long_Float'Value (Cols (2 + I) (1 .. Lens (2 + I)));
                        U (I) :=
                          Long_Float'Value (Cols (9 + I) (1 .. Lens (9 + I)));
                     end loop;
                     declare
                        function Mm (I : Positive) return IM.Measured
                        is ((Value => V (I), Std_Dev => U (I)));
                        P    : constant IM.Types.Result :=
                          (if Name = "schlick_iam"
                           then IM.Schlick_Iam (V (1))
                           elsif Name = "ashrae_iam"
                           then IM.Ashrae_Iam (V (1), V (2))
                           elsif Name = "martin_ruiz_iam"
                           then IM.Martin_Ruiz_Iam (V (1), V (2))
                           else IM.Physical_Iam (V (1), V (2), V (3), V (4)));
                        R    : constant IM.Measured_Result :=
                          (if Name = "schlick_iam"
                           then IM.Schlick_Iam (Mm (1))
                           elsif Name = "ashrae_iam"
                           then IM.Ashrae_Iam (Mm (1), Mm (2))
                           elsif Name = "martin_ruiz_iam"
                           then IM.Martin_Ruiz_Iam (Mm (1), Mm (2))
                           else
                             IM.Physical_Iam (Mm (1), Mm (2), Mm (3), Mm (4)));
                        Want : constant Long_Float :=
                          Long_Float'Value (Cols (24) (1 .. Lens (24)));
                     begin
                        Assert (P.Ok and then R.Ok, Name & ": ok");
                        Assert
                          (IM.M.Value (R.Out_Value) = P.Value,
                           Name & ": nominal is bit-identical");
                        for I in 1 .. NIn loop
                           Assert
                             (Close
                                (IM.M.Gradient (R.Out_Value, I),
                                 Long_Float'Value
                                   (Cols (16 + I) (1 .. Lens (16 + I)))),
                              Name & ": gradient" & I'Image);
                        end loop;
                        Assert
                          (Close (IM.M.Std_Dev (R.Out_Value), Want),
                           Name & ": std_dev");
                     end;
                     Rows := Rows + 1;
                  end;
               end if;
            end;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 8, "iam reference rows");
   end Test_Iam_Reference;

   procedure Test_Iam_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use IM;
      A      : constant Measured := (40.0, 1.0);
      B      : constant Measured := (0.05, 0.005);
      C      : constant Correlation (1 .. 2, 1 .. 2) :=
        [[1.0, 0.5], [0.5, 1.0]];
      I      : constant Measured_Result := Ashrae_Iam (A, B);
      K      : constant Measured_Result := Ashrae_Iam (A, B, C);
      G1, G2 : Long_Float;
      R      : Measured_Result;
   begin
      G1 := M.Gradient (I.Out_Value, 1);
      G2 := M.Gradient (I.Out_Value, 2);
      Assert
        (Close
           (M.Std_Dev (K.Out_Value)**2,
            G1 * G1 * 1.0 + G2 * G2 * 0.005**2 + 2.0 * G1 * G2 * 0.005 * 0.5),
         "correlated variance");
      Assert (M.Note_Of (I.Out_Value).Kind = M.None, "no note away from seam");
      --  Seam at 90 degrees: success with a near_limit note naming aoi.
      R := Schlick_Iam ((89.0, 1.0));
      Assert
        (R.Ok and then M.Note_Of (R.Out_Value).Kind = M.Near_Limit,
         "seam note");
      Assert
        (M.Image (M.Note_Of (R.Out_Value))
         = "near_limit: input aoi is within two standard "
           & "deviations of its limit",
         "seam image");
      --  Invalid deviation and invalid nominal.
      R := Schlick_Iam ((40.0, -1.0));
      Assert
        (not R.Ok and then Texts.To_String (R.Failure.Name) = "std_dev",
         "std_dev");
      R := Schlick_Iam ((200.0, 1.0));
      Assert
        (not R.Ok and then Texts.To_String (R.Failure.Name) = "aoi",
         "plain error kept");
   end Test_Iam_Rules;

   procedure Test_Geocentric (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package G renames Ricemath_Solar.Spa_Geocentric;
      Jd        : constant Long_Float := 2_451_545.0;
      Dt        : constant Long_Float := 64.0;
      P         : constant G.Geocentric_Result := G.Spa_Geocentric (Jd, Dt);
      Res       : constant G.Measured_Geocentric :=
        G.Spa_Geocentric ((Jd, 0.01), (Dt, 1.0));
      Bad       : constant G.Measured_Geocentric :=
        G.Spa_Geocentric ((Jd, -1.0), (Dt, 1.0));
      Out_Range : constant G.Measured_Geocentric :=
        G.Spa_Geocentric ((1.0, 0.01), (Dt, 1.0));
   begin
      Assert (P.Ok and then Res.Ok, "ok");
      Assert
        (G.M.Value (Res.Declination) = P.Value.Declination
         and then G.M.Value (Res.Equation_Of_Time) = P.Value.Equation_Of_Time
         and then G.M.Value (Res.Radius_Vector) = P.Value.Radius_Vector,
         "nominal values are the plain values");
      Assert (G.M.Std_Dev (Res.Declination) > 0.0, "declination std_dev");
      Assert (G.M.Std_Dev (Res.Right_Ascension) > 0.0, "ra std_dev");
      Assert (not Bad.Ok, "negative std_dev is an error");
      Assert (not Out_Range.Ok, "jd out of range is an error");
   end Test_Geocentric;

   procedure Test_Topocentric (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package P renames Ricemath_Solar.Spa_Topocentric;
      Sun   : constant Ricemath_Solar.Long_Float_Types.Geocentric :=
        (Right_Ascension        => 202.0,
         Declination            => -9.3,
         Radius_Vector          => 0.996,
         Apparent_Sidereal_Time => 318.0,
         others                 => 0.0);
      Place : constant Ricemath_Solar.Long_Float_Types.Site :=
        (39.74, -105.18, 1830.0, 820.0, 11.0, 0.5667);
      Plain : constant P.Topocentric_Result := P.Spa_Topocentric (Sun, Place);
      Res   : constant P.Measured_Topocentric :=
        P.Spa_Topocentric
          ((202.0, 0.01),
           P.M.Exact (-9.3),
           P.M.Exact (0.996),
           P.M.Exact (318.0),
           ((39.74, 0.01),
            (-105.18, 0.01),
            P.M.Exact (1830.0),
            P.M.Exact (820.0),
            P.M.Exact (11.0),
            P.M.Exact (0.5667)));
      Bad   : constant P.Measured_Topocentric :=
        P.Spa_Topocentric
          ((202.0, -1.0),
           P.M.Exact (-9.3),
           P.M.Exact (0.996),
           P.M.Exact (318.0),
           (P.M.Exact (39.74),
            P.M.Exact (-105.18),
            P.M.Exact (1830.0),
            P.M.Exact (820.0),
            P.M.Exact (11.0),
            P.M.Exact (0.5667)));
   begin
      Assert (Plain.Ok and then Res.Ok, "ok");
      Assert
        (P.M.Value (Res.Zenith) = Plain.Value.Zenith
         and then P.M.Value (Res.Azimuth) = Plain.Value.Azimuth,
         "nominal values are the plain values");
      Assert (P.M.Std_Dev (Res.Zenith) > 0.0, "zenith std_dev");
      Assert (not Bad.Ok, "negative std_dev is an error");
   end Test_Topocentric;

   procedure Test_Solar_Position (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package P renames Ricemath_Solar.Position;
      package Tp renames Ricemath_Solar.Spa_Topocentric;
      Place : constant Ricemath_Solar.Long_Float_Types.Site :=
        (39.74, -105.18, 1830.0, 820.0, 11.0, 0.5667);
      Plain : constant Tp.Topocentric_Result :=
        P.Solar_Position (2_452_930.5, 67.0, Place);
      Res   : constant Tp.Measured_Topocentric :=
        P.Solar_Position
          ((2_452_930.5, 0.001),
           Tp.M.Exact (67.0),
           ((39.74, 0.01),
            (-105.18, 0.01),
            Tp.M.Exact (1830.0),
            Tp.M.Exact (820.0),
            Tp.M.Exact (11.0),
            Tp.M.Exact (0.5667)));
      Bad   : constant Tp.Measured_Topocentric :=
        P.Solar_Position
          ((1.0, 0.001),
           Tp.M.Exact (67.0),
           (Tp.M.Exact (39.74),
            Tp.M.Exact (-105.18),
            Tp.M.Exact (1830.0),
            Tp.M.Exact (820.0),
            Tp.M.Exact (11.0),
            Tp.M.Exact (0.5667)));
   begin
      Assert (Plain.Ok and then Res.Ok, "ok");
      Assert
        (Tp.M.Value (Res.Zenith) = Plain.Value.Zenith
         and then Tp.M.Value (Res.Azimuth) = Plain.Value.Azimuth,
         "nominal values are the plain values");
      Assert (Tp.M.Std_Dev (Res.Zenith) > 0.0, "zenith std_dev");
      Assert (not Bad.Ok, "jd out of range is an error");
   end Test_Solar_Position;

   procedure Test_Sun_Times (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package P renames Ricemath_Solar.Position;
      package Tp renames Ricemath_Solar.Spa_Topocentric;
      Place : constant Ricemath_Solar.Long_Float_Types.Site :=
        (39.74, -105.18, 1830.0, 820.0, 11.0, 0.5667);
      Plain : constant P.Sun_Times_Result :=
        P.Sun_Rise_Transit_Set (2_452_930.5, 67.0, Place);
      Res   : constant P.Measured_Sun_Times :=
        P.Sun_Rise_Transit_Set
          ((2_452_930.5, 0.001),
           Tp.M.Exact (67.0),
           ((39.74, 0.01),
            (-105.18, 0.01),
            Tp.M.Exact (1830.0),
            Tp.M.Exact (820.0),
            Tp.M.Exact (11.0),
            Tp.M.Exact (0.5667)));
      Bad   : constant P.Measured_Sun_Times :=
        P.Sun_Rise_Transit_Set
          ((1.0, 0.001),
           Tp.M.Exact (67.0),
           (Tp.M.Exact (39.74),
            Tp.M.Exact (-105.18),
            Tp.M.Exact (1830.0),
            Tp.M.Exact (820.0),
            Tp.M.Exact (11.0),
            Tp.M.Exact (0.5667)));
   begin
      Assert (Plain.Ok and then Res.Ok, "ok");
      Assert
        (Tp.M.Value (Res.Sunrise) = Plain.Value.Sunrise
         and then Tp.M.Value (Res.Sunset) = Plain.Value.Sunset
         and then Tp.M.Value (Res.Transit) = Plain.Value.Transit,
         "nominal values are the plain values");
      Assert (Tp.M.Std_Dev (Res.Sunrise) > 0.0, "sunrise std_dev");
      Assert (not Bad.Ok, "jd out of range is an error");
   end Test_Sun_Times;

   overriding

     function Name (T : Uncertain_Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Uncertain"));

   overriding
   procedure Register_Tests (T : in out Uncertain_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Reference'Access, "reference rows");
      Register_Routine (T, Test_Rules'Access, "exact, correlation, errors");
      Register_Routine (T, Test_Iam_Reference'Access, "iam reference rows");
      Register_Routine (T, Test_Iam_Rules'Access, "iam seam, correlation");
      Register_Routine (T, Test_Geocentric'Access, "spa geocentric measured");
      Register_Routine
        (T, Test_Topocentric'Access, "spa topocentric measured");
      Register_Routine
        (T, Test_Solar_Position'Access, "solar position measured");
      Register_Routine
        (T, Test_Sun_Times'Access, "sun rise transit set measured");
   end Register_Tests;
end Uncertain_Tests;
