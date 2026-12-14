with Ada.Characters.Latin_1;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Reader;
with Replay_Helper;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;

   Tab : constant Character := Ada.Characters.Latin_1.HT;
   LF  : constant Character := Ada.Characters.Latin_1.LF;

   --  The Go reader gives these row counts (go/solar_test.go, the table of
   --  fixture files).
   Go_Rows_F64 : constant := 2941;
   Go_Rows_F32 : constant := 1994;

   Header : constant String :=
     "function" & Tab & "variant" & Tab & "a1" & Tab & "error" & Tab & "o"
     & Tab & "scale" & Tab & "k" & Tab & "x";

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bad_Row_Names_Line
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);

   function Echo
     (Variant : String; Args : Replay_Helper.Arg_Vectors.Vector)
      return Replay_Helper.Outcome;

   function Echo
     (Variant : String; Args : Replay_Helper.Arg_Vectors.Vector)
      return Replay_Helper.Outcome
   is
      pragma Unreferenced (Variant);
   begin
      return (Kind => Replay_Helper.Value, Y => Args (0), others => <>);
   end Echo;

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Table := Read_File ("../tests/fixtures/values.tsv");
      B : constant Table := Read_File ("../tests/fixtures/values_f32.tsv");
   begin
      Assert (Natural (A.Rows.Length) = Go_Rows_F64, "values.tsv row count");
      Assert
        (Natural (B.Rows.Length) = Go_Rows_F32, "values_f32.tsv row count");
      Assert (Column (A, "function") = 0, "column function");
   end Test_Row_Counts;

   procedure Test_Bad_Row_Names_Line
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Text : constant String :=
        "# comment" & LF & "a" & Tab & "b" & LF & "1" & Tab & "2" & LF
        & "3" & LF;
      Seen : Boolean := False;
   begin
      begin
         declare
            Unused : constant Table := Parse ("bad.tsv", Text);
         begin
            null;
         end;
      exception
         when E : Fixture_Error =>
            Seen := True;
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "bad.tsv:4:")
               = 1,
               "the message does not name the line");
      end;
      Assert (Seen, "a short row must raise Fixture_Error");
   end Test_Bad_Row_Names_Line;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := Number ("nan");
   begin
      Assert (Nan /= Nan, "nan");
      Assert (Number ("inf") > Long_Float'Last, "inf");
      Assert (Number ("-inf") < -Long_Float'Last, "-inf");
      Assert (Number ("-4.446266547702364e-05") < 0.0, "exponent form");
      Assert (Number ("2451545.0") = 2451545.0, "plain form");
      Assert (Is_Absent ("-") and then Is_Absent (""), "absent fields");
   end Test_Numbers;

   procedure Test_Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Good : constant Table :=
        Parse
          ("good",
           Header & LF & "f" & Tab & "-" & Tab & "2.0" & Tab & "-" & Tab
           & "2.0" & Tab & "1.0" & Tab & "4" & Tab & "-" & LF);
      Off  : constant Table :=
        Parse
          ("off",
           Header & LF & "f" & Tab & "-" & Tab & "2.0" & Tab & "-" & Tab
           & "3.0" & Tab & "1.0" & Tab & "4" & Tab & "-" & LF);
      C    : constant Replay_Helper.Counts :=
        Replay_Helper.Replay (Good, "f", Echo'Access, Long_Float'Epsilon);
      Seen : Boolean := False;
   begin
      Assert (C.Rows = 1 and then C.Error_Rows = 0, "counts");
      begin
         C_Off :
         declare
            Ignored : constant Replay_Helper.Counts :=
              Replay_Helper.Replay (Off, "f", Echo'Access, Long_Float'Epsilon);
         begin
            null;
         end C_Off;
      exception
         when Replay_Helper.Failed_Rows =>
            Seen := True;
      end;
      Assert (Seen, "a wrong value must raise Failed_Rows");
   end Test_Replay_Rules;

   overriding
   function Name (T : Fixture_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader and replay helper");
   end Name;

   overriding
   procedure Register_Tests (T : in out Fixture_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "Row counts equal Go");
      Register_Routine
        (T, Test_Bad_Row_Names_Line'Access, "A bad row names its line");
      Register_Routine (T, Test_Numbers'Access, "Number fields");
      Register_Routine (T, Test_Replay_Rules'Access, "Replay rules");
   end Register_Tests;
end Fixture_Tests;
