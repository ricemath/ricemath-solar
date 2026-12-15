with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Solar.Fixtures;
with Ricemath_Solar.Libm;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Ricemath_Solar.Fixtures;

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bad_Row_Names_Line
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Parse (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Exp (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Log (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Ignore_Row
     (Line    : String;
      Fields  : Field_Array;
      Columns : Positive;
      Line_No : Positive) is null;

   function Read_File is new Read (Ignore_Row);

   function Header_Rows (Path : String) return Natural;
   --  The header line of a fixture file says "; N rows".

   function Header_Rows (Path : String) return Natural is
      File : Ada.Text_IO.File_Type;
      Tag  : constant String := " rows";
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Semi : constant Natural := Ada.Strings.Fixed.Index (Line, "; ");
            Stop : constant Natural := Ada.Strings.Fixed.Index (Line, Tag);
         begin
            if Line'Length > 0 and then Line (Line'First) = '#'
              and then Semi > 0 and then Stop > Semi
            then
               Ada.Text_IO.Close (File);
               return Natural'Value (Line (Semi + 2 .. Stop - 1));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return 0;
   end Header_Rows;

   procedure Check_File (Path : String);

   procedure Check_File (Path : String) is
      S : constant Status := Read_File (Path);
   begin
      Assert (S.Ok, Path & ": " & Image (S));
      Assert (S.Rows > 0 and then S.Rows = Header_Rows (Path),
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
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "function" & ASCII.HT & "a1");
      Ada.Text_IO.Put_Line (File, "f" & ASCII.HT & "1.0");
      Ada.Text_IO.Put_Line (File, "f");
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

      function Value (Text : String) return Long_Float;
      function Accepted (Text : String) return Boolean;

      function Value (Text : String) return Long_Float is
         V  : Long_Float;
         Ok : constant Boolean := Parse (Text, V);
      begin
         return (if Ok then V else 0.0);
      end Value;

      function Accepted (Text : String) return Boolean is
         V : Long_Float;
      begin
         return Parse (Text, V);
      end Accepted;
   begin
      Assert (Value ("1.5e3") = 1500.0, "1.5e3");
      Assert (Value ("2e-1") = 0.2, "2e-1");
      Assert (Value ("NaN") /= Value ("NaN"), "NaN");
      Assert (Value ("inf") > Long_Float'Last, "inf");
      Assert (Value ("-inf") < -Long_Float'Last, "-inf");
      Assert (not Accepted (""), "empty field");
      Assert (not Accepted ("x1"), "bad field");
   end Test_Parse;

   procedure Test_Exp (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package EF renames Ada.Numerics.Long_Elementary_Functions;
      X : Long_Float := -700.0;
   begin
      Assert (Ricemath_Solar.Libm.Exp (0.0) = 1.0, "exp 0");
      Assert (Ricemath_Solar.Libm.Exp (800.0) > Long_Float'Last, "overflow");
      Assert (Ricemath_Solar.Libm.Exp (-800.0) = 0.0, "underflow");
      while X < 700.0 loop
         declare
            A : constant Long_Float := Ricemath_Solar.Libm.Exp (X);
            B : constant Long_Float := EF.Exp (X);
         begin
            --  The libm bound is 1 ulp; the Ada library may differ by 1 more.
            Assert
              (abs (A - B) <= 4.0 * Long_Float'Epsilon * abs (B),
               "exp at" & X'Image);
         end;
         X := X + 0.37;
      end loop;
   end Test_Exp;

   procedure Test_Log (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package EF renames Ada.Numerics.Long_Elementary_Functions;
      X : Long_Float := 1.0E-300;
   begin
      Assert (Ricemath_Solar.Libm.Log (1.0) = 0.0, "log 1");
      Assert (Ricemath_Solar.Libm.Log (0.0) < -Long_Float'Last, "log 0");
      Assert (Ricemath_Solar.Libm.Log (-1.0) /= Ricemath_Solar.Libm.Log (-1.0),
              "log of a negative number is NaN");
      while X < 1.0E300 loop
         declare
            A : constant Long_Float := Ricemath_Solar.Libm.Log (X);
            B : constant Long_Float := EF.Log (X);
         begin
            Assert
              (abs (A - B) <= 4.0 * Long_Float'Epsilon * abs (B)
               or else abs (B) < 1.0E-3 and then abs (A - B) < 1.0E-15,
               "log at" & X'Image);
         end;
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
        (T, Test_Row_Counts'Access, "row counts equal the header");
      Register_Routine
        (T, Test_Bad_Row_Names_Line'Access, "bad row names its line");
      Register_Routine (T, Test_Parse'Access, "field parser");
      Register_Routine (T, Test_Exp'Access, "libm exp");
      Register_Routine (T, Test_Log'Access, "libm log");
   end Register_Tests;
end Fixture_Tests;
