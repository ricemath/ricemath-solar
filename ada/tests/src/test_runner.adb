with Ada.Command_Line;
with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with AUnit.Test_Cases;
with Cell_Temperature_Tests;
with Error_Tests;
with Fixture_Tests;

procedure Test_Runner is
   type Temperature_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Temperature_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Temperature_Case);
   overriding
   function Name (T : Temperature_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Cell temperature: fixtures and Rust properties");
   end Name;
   overriding
   procedure Register_Tests (T : in out Temperature_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Cell_Temperature_Tests'Access,
         "all seven models, both precisions");
   end Register_Tests;
   Temperature : aliased Temperature_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Error_Tests.Error_Test_Case);
      Result.Add_Test (new Fixture_Tests.Fixture_Test_Case);
      Result.Add_Test (Temperature'Unchecked_Access);
      return Result;
   end Suite;

   use type AUnit.Status;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
