with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Solar.Clearsky;
with Ricemath_Solar.Decomposition;
with Ricemath_Solar.Geometry;
with Ricemath_Solar.Position;
with Ricemath_Solar.Transposition;
with Ricemath_Solar.Uncertain;

package body Decomposition_Tests is
   use AUnit.Assertions;
   package DM is new Ricemath_Solar.Decomposition.Generic_Models (Long_Float);

   package GM is new Ricemath_Solar.Geometry.Generic_Models (Long_Float);
   package CM is new Ricemath_Solar.Clearsky.Generic_Models (Long_Float);
   package TM is new Ricemath_Solar.Transposition.Generic_Models (Long_Float);
   package PM is new Ricemath_Solar.Position.Generic_Models (Long_Float);

   type Reals is array (1 .. 7) of Long_Float;

   generic
      with package X is new Ricemath_Solar.Uncertain.Generic_Measured (<>);
   procedure Take
     (O : X.Output; N : Natural; Val, Sd : out Long_Float; Gr : in out Reals);

   procedure Take
     (O : X.Output; N : Natural; Val, Sd : out Long_Float; Gr : in out Reals)
   is
   begin
      Val := Long_Float (X.Value (O));
      Sd := Long_Float (X.Std_Dev (O));
      for I in 1 .. N loop
         Gr (I) := Long_Float (X.Gradient (O, I));
      end loop;
   end Take;

   procedure Take_D is new Take (DM.M);
   procedure Take_G is new Take (GM.M);
   procedure Take_P is new Take (PM.M);
   procedure Take_C is new Take (CM.M);
   procedure Take_T is new Take (TM.M);

   Reference : constant String := "../tests/data/uncertain_reference.tsv";

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-9 * Long_Float'Max (1.0, abs B));

   function Count (Name : String) return Natural
   is (if Name
          in "clearness_index"
           | "erbs"
           | "orgill_hollands"
           | "closure_dni"
           | "closure_ghi"
           | "closure_dhi"
           | "clearsky_index"
           | "boland_diffuse_fraction"
           | "analytic_sun_position"
           | "hour_angle"
           | "daily_extraterrestrial_horizontal"
       then 3
       elsif Name in "absolute_air_mass" | "extraterrestrial_irradiance"
       then 2
       elsif Name in "cos_angle_of_incidence"
       then 4
       elsif Name = "haurwitz_ghi"
       then 1
       elsif Name = "ground_diffuse"
       then 3
       elsif Name = "beam_component"
       then 5
       elsif Name = "hay_davies_sky_diffuse"
       then 7
       elsif Name = "ineichen_perez"
       then 5
       elsif Name = "boland"
       then 5
       elsif Name
             in "erbs_diffuse_fraction" | "orgill_hollands_diffuse_fraction"
       then 1
       else 0);

   procedure Test_Reference (T : in out AUnit.Test_Cases.Test_Case'Class);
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
               Full : constant String := Cols (1) (1 .. Lens (1));
               Dot  : constant Natural := Ada.Strings.Fixed.Index (Full, ".");
               Name : constant String :=
                 (if Dot = 0 then Full else Full (Full'First .. Dot - 1));
               Part : constant String :=
                 (if Dot = 0 then "" else Full (Dot + 1 .. Full'Last));
               NIn  : constant Natural := Count (Name);
            begin
               if NIn > 0 then
                  declare
                     V : Reals := [others => 0.0];
                     U : Reals := [others => 0.0];
                  begin
                     for I in 1 .. NIn loop
                        V (I) :=
                          Long_Float'Value (Cols (2 + I) (1 .. Lens (2 + I)));
                        U (I) :=
                          Long_Float'Value (Cols (9 + I) (1 .. Lens (9 + I)));
                     end loop;
                     declare
                        function Mm (I : Positive) return DM.Measured
                        is ((Value => V (I), Std_Dev => U (I)));
                        function Mm (I : Positive) return GM.Measured
                        is ((Value => V (I), Std_Dev => U (I)));
                        function Mm (I : Positive) return TM.Measured
                        is ((Value => V (I), Std_Dev => U (I)));
                        function Mm (I : Positive) return CM.Measured
                        is ((Value => V (I), Std_Dev => U (I)));
                        function Mm (I : Positive) return PM.Measured
                        is ((Value => V (I), Std_Dev => U (I)));
                        Want  : constant Long_Float :=
                          Long_Float'Value (Cols (24) (1 .. Lens (24)));
                        Val   : Long_Float := 0.0;
                        Sd    : Long_Float := 0.0;
                        Gr    : Reals := [others => 0.0];
                        Plain : Long_Float := 0.0;
                        Ok    : Boolean := False;

                        procedure Pick
                          (P : GM.Types.Result; M : GM.Measured_Result);
                        procedure Pick
                          (P : TM.Types.Result; M : TM.Measured_Result);
                        procedure Pick
                          (P : CM.Types.Result; M : CM.Measured_Result);
                        procedure Pick
                          (P : CM.Components_Result;
                           M : CM.Measured_Components);
                        procedure Pick
                          (P : PM.Types.Result; M : PM.Measured_Result);
                        procedure Pick
                          (P : PM.Pair_Result; M : PM.Measured_Pair);
                        procedure Pick
                          (P : DM.Components_Result;
                           M : DM.Measured_Components);
                        procedure Pick
                          (P : DM.Types.Result; M : DM.Measured_Result);
                        procedure Pick
                          (P : TM.Types.Result; M : TM.Measured_Result) is
                        begin
                           Ok := P.Ok and then M.Ok;
                           if Ok then
                              Plain := P.Value;
                              Take_T (M.Out_Value, NIn, Val, Sd, Gr);
                           end if;
                        end Pick;

                        procedure Pick
                          (P : CM.Types.Result; M : CM.Measured_Result) is
                        begin
                           Ok := P.Ok and then M.Ok;
                           if Ok then
                              Plain := P.Value;
                              Take_C (M.Out_Value, NIn, Val, Sd, Gr);
                           end if;
                        end Pick;

                        procedure Pick
                          (P : CM.Components_Result;
                           M : CM.Measured_Components) is
                        begin
                           Ok := P.Ok and then M.Ok;
                           if Ok then
                              Plain :=
                                (if Part = "dni"
                                 then P.Value.Dni
                                 elsif Part = "dhi"
                                 then P.Value.Dhi
                                 else P.Value.Ghi);
                              Take_C
                                ((if Part = "dni"
                                  then M.Dni
                                  elsif Part = "dhi"
                                  then M.Dhi
                                  else M.Ghi),
                                 NIn,
                                 Val,
                                 Sd,
                                 Gr);
                           end if;
                        end Pick;

                        procedure Pick
                          (P : GM.Types.Result; M : GM.Measured_Result) is
                        begin
                           Ok := P.Ok and then M.Ok;
                           if Ok then
                              Plain := P.Value;
                              Take_G (M.Out_Value, NIn, Val, Sd, Gr);
                           end if;
                        end Pick;

                        procedure Pick
                          (P : PM.Types.Result; M : PM.Measured_Result) is
                        begin
                           Ok := P.Ok and then M.Ok;
                           if Ok then
                              Plain := P.Value;
                              Take_P (M.Out_Value, NIn, Val, Sd, Gr);
                           end if;
                        end Pick;

                        procedure Pick
                          (P : PM.Pair_Result; M : PM.Measured_Pair) is
                        begin
                           Ok := P.Ok and then M.Ok;
                           if Ok then
                              Plain :=
                                (if Part = "zenith"
                                 then P.Value.Zenith
                                 else P.Value.Azimuth);
                              Take_P
                                ((if Part = "zenith"
                                  then M.Zenith
                                  else M.Azimuth),
                                 NIn,
                                 Val,
                                 Sd,
                                 Gr);
                           end if;
                        end Pick;

                        procedure Pick
                          (P : DM.Components_Result;
                           M : DM.Measured_Components) is
                        begin
                           Ok := P.Ok and then M.Ok;
                           if Ok then
                              Plain :=
                                (if Part = "dni"
                                 then P.Value.Dni
                                 elsif Part = "dhi"
                                 then P.Value.Dhi
                                 else P.Value.Ghi);
                              Take_D
                                ((if Part = "dni"
                                  then M.Dni
                                  elsif Part = "dhi"
                                  then M.Dhi
                                  else M.Ghi),
                                 NIn,
                                 Val,
                                 Sd,
                                 Gr);
                           end if;
                        end Pick;

                        procedure Pick
                          (P : DM.Types.Result; M : DM.Measured_Result) is
                        begin
                           Ok := P.Ok and then M.Ok;
                           if Ok then
                              Plain := P.Value;
                              Take_D (M.Out_Value, NIn, Val, Sd, Gr);
                           end if;
                        end Pick;
                     begin
                        if Name = "clearness_index" then
                           Pick
                             (DM.Clearness_Index (V (1), V (2), V (3)),
                              DM.Clearness_Index (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "erbs_diffuse_fraction" then
                           Pick
                             (DM.Erbs_Diffuse_Fraction (V (1)),
                              DM.Erbs_Diffuse_Fraction (Mm (1)));
                        elsif Name = "boland_diffuse_fraction" then
                           Pick
                             (DM.Boland_Diffuse_Fraction (V (1), V (2), V (3)),
                              DM.Boland_Diffuse_Fraction
                                (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "orgill_hollands_diffuse_fraction" then
                           Pick
                             (DM.Orgill_Hollands_Diffuse_Fraction (V (1)),
                              DM.Orgill_Hollands_Diffuse_Fraction (Mm (1)));
                        elsif Name = "closure_dni" then
                           Pick
                             (DM.Closure_Dni (V (1), V (2), V (3)),
                              DM.Closure_Dni (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "closure_ghi" then
                           Pick
                             (DM.Closure_Ghi (V (1), V (2), V (3)),
                              DM.Closure_Ghi (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "closure_dhi" then
                           Pick
                             (DM.Closure_Dhi (V (1), V (2), V (3)),
                              DM.Closure_Dhi (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "clearsky_index" then
                           Pick
                             (DM.Clearsky_Index (V (1), V (2), V (3)),
                              DM.Clearsky_Index (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "cos_angle_of_incidence" then
                           Pick
                             (GM.Cos_Angle_Of_Incidence
                                (V (1), V (2), V (3), V (4)),
                              GM.Cos_Angle_Of_Incidence
                                (Mm (1), Mm (2), Mm (3), Mm (4)));
                        elsif Name = "absolute_air_mass" then
                           Pick
                             (GM.Absolute_Air_Mass (V (1), V (2)),
                              GM.Absolute_Air_Mass (Mm (1), Mm (2)));
                        elsif Name = "extraterrestrial_irradiance" then
                           Pick
                             (GM.Extraterrestrial_Irradiance (V (1), V (2)),
                              GM.Extraterrestrial_Irradiance (Mm (1), Mm (2)));
                        elsif Name = "hour_angle" then
                           Pick
                             (PM.Hour_Angle (V (1), V (2), V (3)),
                              PM.Hour_Angle (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "analytic_sun_position" then
                           Pick
                             (PM.Analytic_Sun_Position (V (1), V (2), V (3)),
                              PM.Analytic_Sun_Position
                                (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "daily_extraterrestrial_horizontal" then
                           Pick
                             (PM.Daily_Extraterrestrial_Horizontal
                                (V (1), V (2), V (3)),
                              PM.Daily_Extraterrestrial_Horizontal
                                (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "haurwitz_ghi" then
                           Pick
                             (CM.Haurwitz_Ghi (V (1)),
                              CM.Haurwitz_Ghi (Mm (1)));
                        elsif Name = "ineichen_perez" then
                           Pick
                             (CM.Ineichen_Perez
                                (V (1), V (2), V (3), V (4), V (5)),
                              CM.Ineichen_Perez
                                (Mm (1), Mm (2), Mm (3), Mm (4), Mm (5)));
                        elsif Name = "ground_diffuse" then
                           Pick
                             (TM.Ground_Diffuse (V (1), V (2), V (3)),
                              TM.Ground_Diffuse (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "beam_component" then
                           Pick
                             (TM.Beam_Component
                                (V (1), V (2), V (3), V (4), V (5)),
                              TM.Beam_Component
                                (Mm (1), Mm (2), Mm (3), Mm (4), Mm (5)));
                        elsif Name = "hay_davies_sky_diffuse" then
                           Pick
                             (TM.Hay_Davies_Sky_Diffuse
                                (V (1),
                                 V (2),
                                 V (3),
                                 V (4),
                                 V (5),
                                 V (6),
                                 V (7)),
                              TM.Hay_Davies_Sky_Diffuse
                                (Mm (1),
                                 Mm (2),
                                 Mm (3),
                                 Mm (4),
                                 Mm (5),
                                 Mm (6),
                                 Mm (7)));
                        elsif Name = "erbs" then
                           Pick
                             (DM.Erbs (V (1), V (2), V (3)),
                              DM.Erbs (Mm (1), Mm (2), Mm (3)));
                        elsif Name = "orgill_hollands" then
                           Pick
                             (DM.Orgill_Hollands (V (1), V (2), V (3)),
                              DM.Orgill_Hollands (Mm (1), Mm (2), Mm (3)));
                        else
                           Pick
                             (DM.Boland (V (1), V (2), V (3), V (4), V (5)),
                              DM.Boland
                                (Mm (1), Mm (2), Mm (3), Mm (4), Mm (5)));
                        end if;
                        Assert (Ok, Full & ": ok");
                        Assert
                          (Val = Plain, Full & ": nominal is bit-identical");
                        for I in 1 .. NIn loop
                           Assert
                             (Close
                                (Gr (I),
                                 Long_Float'Value
                                   (Cols (16 + I) (1 .. Lens (16 + I)))),
                              Full & ": gradient" & I'Image);
                        end loop;
                        Assert (Close (Sd, Want), Full & ": std_dev");
                     end;
                     Rows := Rows + 1;
                  end;
               end if;
            end;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 20, "decomposition reference rows");
   end Test_Reference;

   overriding
   function Name (T : Decomposition_Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Decomposition measured"));

   overriding
   procedure Register_Tests (T : in out Decomposition_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Reference'Access, "reference rows");
   end Register_Tests;
end Decomposition_Tests;
