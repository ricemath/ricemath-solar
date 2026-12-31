with Ada.Text_IO;
with Interfaces;
with GNAT.OS_Lib;
with AUnit.Assertions;
with Ricemath_Solar.Whole_Task;

package body Whole_Task_Tests is
   use AUnit.Assertions;
   use Ricemath_Solar;
   use Whole_Task;
   use type Interfaces.Unsigned_64;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Args    : GNAT.OS_Lib.Argument_List :=
        [new String'("-n"),
         new String'("10"),
         new String'("cargo"),
         new String'("run"),
         new String'("--offline"),
         new String'("--locked"),
         new String'("-j"),
         new String'("2"),
         new String'("--quiet"),
         new String'("--example"),
         new String'("panel_energy_day_records")];
      Success : Boolean;
      Code    : Integer;
      File    : Ada.Text_IO.File_Type;
      Rows    : Natural := 0;
      type Numbers is array (Positive range <>) of Long_Float;
      A       : Numbers (1 .. 29);
      function Decode (Text : String) return Long_Float;

      function Decode (Text : String) return Long_Float is
         Bits     : constant Interfaces.Unsigned_64 :=
           Interfaces.Unsigned_64'Value ("16#" & Text & "#");
         Exp      : constant Integer :=
           Integer (Interfaces.Shift_Right (Bits, 52) and 16#7FF#);
         Mantissa : constant Long_Float :=
           Long_Float (Bits and 16#000F_FFFF_FFFF_FFFF#) / 2.0**52;
      begin
         if Exp = 2047 then
            return 0.0; --  Absent peak is checked through Has_Peak_Hour.

         end if;
         return
           (if Bits > 16#7FFF_FFFF_FFFF_FFFF# then -1.0 else 1.0)
           * (if Exp = 0 then Mantissa else 1.0 + Mantissa)
           * 2.0**(if Exp = 0 then -1022 else Exp - 1023);
      end Decode;
   begin
      GNAT.OS_Lib.Spawn
        ("/usr/bin/nice",
         Args,
         "../target/ada/day-records.tsv",
         Success,
         Code);
      for Arg of Args loop
         GNAT.OS_Lib.Free (Arg);
      end loop;
      Assert (Success and then Code = 0, "native day records");
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "../target/ada/day-records.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            First : Positive := Line'First;
         begin
            for I in A'Range loop
               A (I) := Decode (Line (First .. First + 15));
               First := First + 17;
            end loop;
            declare
               Where   : constant Long_Float_Types.Site :=
                 (A (5), A (6), A (7), A (8), A (9), A (10));
               Surface : constant Panel := (A (11), A (12), A (13), A (14));
               Sky     : constant Clear_Sky :=
                 (A (15), A (16), A (17), A (18));
               R       : constant Day_Result :=
                 Panel_Energy_Day
                   (Integer (A (1)),
                    Natural (A (2)),
                    Natural (A (3)),
                    A (4),
                    Where,
                    Surface,
                    Sky,
                    Natural (A (19)));
               Bad     : constant Day_Result :=
                 Panel_Energy_Day
                   (2026, 13, 1, A (4), Where, Surface, Sky, 24);
            begin
               Assert (R.Ok, "daily result");
               Assert (not Bad.Ok, "invalid month");
               declare
                  Got : constant Numbers :=
                    [R.Value.Beam,
                     R.Value.Sky_Diffuse,
                     R.Value.Ground_Reflected,
                     R.Value.Plane_Energy,
                     R.Value.Horizontal_Energy,
                     R.Value.Peak_Irradiance,
                     R.Value.Peak_Hour,
                     R.Value.Sun_Hours,
                     R.Value.Output_Kwh];
               begin
                  for I in Got'Range loop
                     Assert
                       (abs (Got (I) - A (19 + I))
                        <= 4096.0
                           * Long_Float'Model_Epsilon
                           * Long_Float'Max (1.0, abs A (19 + I)),
                        "day field");
                  end loop;
                  Assert
                    (R.Value.Has_Peak_Hour = (A (29) = 1.0), "peak presence");
               end;
            end;
            Rows := Rows + 1;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows = 4, "all native records");
   end Replay;

   overriding
   function Name (T : Day_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("daily panel energy");
   end Name;

   overriding
   procedure Register_Tests (T : in out Day_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T,
         Replay'Access,
         "Given native days, When integrated, Then records match");
   end Register_Tests;
end Whole_Task_Tests;
