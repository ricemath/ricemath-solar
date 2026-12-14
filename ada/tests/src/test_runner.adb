with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Solar;
with Ricemath_Solar.Float_Types;
with Ricemath_Solar.Long_Float_Types;

procedure Test_Runner is

   package Error_Tests is

      type Error_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

      overriding function Name (T : Error_Test_Case) return AUnit.Message_String;
      overriding procedure Register_Tests (T : in out Error_Test_Case);

   end Error_Tests;

   package body Error_Tests is

      use AUnit.Assertions;

      --  The Rust texts are in src/error.rs (impl fmt::Display for Error).

      procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_Invalid_Input_Text
        (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_No_Value_Text (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_Result_Both_Types
        (T : in out AUnit.Test_Cases.Test_Case'Class);

      function Cargo_Version return String;

      function Cargo_Version return String is
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               Key  : constant String := "version = """;
            begin
               if Line'Length > Key'Length
                 and then Line (Line'First .. Line'First + Key'Length - 1) = Key
               then
                  Ada.Text_IO.Close (File);
                  return Line (Line'First + Key'Length .. Line'Last - 1);
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         return "";
      end Cargo_Version;

      procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         Assert (Cargo_Version = Ricemath_Solar.Version,
                 "Version differs from Cargo.toml");
      end Test_Version;

      procedure Test_Invalid_Input_Text
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         E : constant Ricemath_Solar.Error :=
           Ricemath_Solar.Invalid ("solar_zenith", "must be finite");
      begin
         Assert (Ricemath_Solar.Display (E)
                 = "invalid input solar_zenith: must be finite",
                 "InvalidInput text differs");
      end Test_Invalid_Input_Text;

      procedure Test_No_Value_Text (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         E : constant Ricemath_Solar.Error :=
           Ricemath_Solar.No_Value_Error ("sun below the horizon");
      begin
         Assert (Ricemath_Solar.Display (E) = "no value: sun below the horizon",
                 "NoValue text differs");
         Assert (Ricemath_Solar.Display
                   (Ricemath_Solar.Error'(Kind => Ricemath_Solar.No_Error)) = "",
                 "No_Error text is not empty");
      end Test_No_Value_Text;

      procedure Test_Result_Both_Types
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         use Ricemath_Solar;
         F : constant Float_Types.Result :=
           (Ok => False, Failure => No_Value_Error ("a"));
         L : constant Long_Float_Types.Result :=
           (Ok => True, Value => 1.5);
      begin
         Assert (not F.Ok and then Display (F.Failure) = "no value: a",
                 "Float result error differs");
         Assert (L.Ok and then L.Value = 1.5, "Long_Float result differs");
      end Test_Result_Both_Types;

      overriding function Name (T : Error_Test_Case) return AUnit.Message_String
      is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Errors and constants");
      end Name;

      overriding procedure Register_Tests (T : in out Error_Test_Case) is
         use AUnit.Test_Cases.Registration;
      begin
         Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
         Register_Routine (T, Test_Invalid_Input_Text'Access,
                           "InvalidInput text equals the Rust text");
         Register_Routine (T, Test_No_Value_Text'Access,
                           "NoValue text equals the Rust text");
         Register_Routine (T, Test_Result_Both_Types'Access,
                           "Result for Float and Long_Float");
      end Register_Tests;

   end Error_Tests;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Error_Tests.Error_Test_Case);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
