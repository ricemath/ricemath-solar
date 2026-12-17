with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Solar.Fixtures;
with Ricemath_Solar.Libm;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Ricemath_Solar.Fixtures;
   package EF renames Ada.Numerics.Long_Elementary_Functions;
   package Lm renames Ricemath_Solar.Libm;
   package Cell_Temperature_Checks is
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Cell_Temperature_Checks;
   package body Cell_Temperature_Checks is separate;
   package Geometry_Checks is
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Geometry_Checks;
   package body Geometry_Checks is separate;
   package Position_Checks is
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Position_Checks;
   package body Position_Checks is separate;
   procedure Ignore_Row
     (Line    : String;
      Fields  : Field_Array;
      Columns : Positive;
      Line_No : Positive)
   is null;
   function Read_File is new Read (Ignore_Row);
   function Header_Rows (Path : String) return Natural;
   procedure Check_File (Path : String);
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bad_Row_Names_Line
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Parse (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Exp (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Log (T : in out AUnit.Test_Cases.Test_Case'Class);
   function Header_Rows (Path : String) return Natural is
      --  The header line of a fixture file says "; N rows".
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Semi : constant Natural := Ada.Strings.Fixed.Index (Line, "; ");
            Stop : constant Natural := Ada.Strings.Fixed.Index (Line, " rows");
         begin
            if Semi > 0 and then Stop > Semi and then Line (Line'First) = '#'
            then
               Ada.Text_IO.Close (File);
               return Natural'Value (Line (Semi + 2 .. Stop - 1));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return 0;
   end Header_Rows;
   procedure Check_File (Path : String) is
      S : constant Status := Read_File (Path);
   begin
      Assert (S.Ok, Path & ": " & Image (S));
      Assert
        (S.Rows > 0 and then S.Rows = Header_Rows (Path),
         Path & ": row count differs from the header: " & Image (S));
   end Check_File;
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_File ("../tests/fixtures/values.tsv");
      Check_File ("../tests/fixtures/values_f32.tsv");
   end Test_Row_Counts;
   procedure Test_Bad_Row_Names_Line
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Path : constant String := "../target/ada/bad_rows.tsv";
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line
        (File,
         "# c"
         & ASCII.LF
         & "function"
         & ASCII.HT
         & "a1"
         & ASCII.LF
         & "f"
         & ASCII.HT
         & "1.0"
         & ASCII.LF
         & "f");
      Ada.Text_IO.Close (File);
      declare
         S : constant Status := Read_File (Path);
      begin
         Assert (not S.Ok, "a bad row must give an error");
         Assert (S.Line = 4, "the error must name line 4: " & Image (S));
      end;
   end Test_Bad_Row_Names_Line;
   procedure Test_Parse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A, B : Long_Float;
   begin
      Assert (Parse ("1.5e3", A) and then A = 1500.0, "1.5e3");
      Assert (Parse ("NaN", A) and then A /= A, "NaN");
      Assert (A /= A, "parsed NaN stays NaN");
      Assert (Parse ("-inf", B) and then B < -Long_Float'Last, "-inf");
      Assert (B < -Long_Float'Last, "parsed infinity stays infinite");
      Assert (not Parse ("", A) and then A = 0.0, "empty field");
      Assert (A = 0.0, "empty field resets output");
      Assert (not Parse ("x1", A) and then A = 0.0, "bad field");
      Assert (A = 0.0, "bad field resets output");
   end Test_Parse;
   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 4.0 * Long_Float'Epsilon * abs (B)
       or else abs (A - B) < 1.0E-15);
   procedure Test_Exp (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : Long_Float := -700.0;
   begin
      Assert (Lm.Exp (0.0) = 1.0 and Lm.Exp (-800.0) = 0.0, "exp ends");
      while X < 700.0 loop
         Assert (Close (Lm.Exp (X), EF.Exp (X)), "exp at" & X'Image);
         X := X + 0.37;
      end loop;
   end Test_Exp;
   procedure Test_Log (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : Long_Float := 1.0E-300;
   begin
      Assert
        (Lm.Log (1.0) = 0.0 and Lm.Log (0.0) < -Long_Float'Last, "log ends");
      while X < 1.0E300 loop
         Assert (Close (Lm.Log (X), EF.Log (X)), "log at" & X'Image);
         X := X * 1.7;
      end loop;
   end Test_Log;
   overriding
   function Name (T : Fixture_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader and libm ports");
   end Name;
   overriding
   procedure Register_Tests (T : in out Fixture_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T,
         Cell_Temperature_Checks.Run'Access,
         "temperature and irradiance: both precisions");
      Register_Routine
        (T, Geometry_Checks.Run'Access, "geometry: both precisions");
      Register_Routine
        (T,
         Position_Checks.Run'Access,
         "time, position and transposition: both precisions");
      Register_Routine (T, Test_Row_Counts'Access, "row counts equal header");
      Register_Routine (T, Test_Bad_Row_Names_Line'Access, "bad row line");
      Register_Routine (T, Test_Parse'Access, "field parser");
      Register_Routine (T, Test_Exp'Access, "libm exp");
      Register_Routine (T, Test_Log'Access, "libm log");
   end Register_Tests;
end Fixture_Tests;
