with Ada.Command_Line;
with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Decomposition_Tests;
with Doc_Tests;
with Error_Tests;
with Second_Half_Tests;
with Uncertain_Tests;
with Fixture_Tests;
with Single_Diode_Tests;
with Disc_Tests;
with Whole_Task_Tests;

procedure Test_Runner is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Doc_Tests.Doc_Test_Case);
      Result.Add_Test (new Error_Tests.Error_Test_Case);
      Result.Add_Test (new Fixture_Tests.Fixture_Test_Case);
      Result.Add_Test (new Uncertain_Tests.Uncertain_Test_Case);
      Result.Add_Test (new Decomposition_Tests.Decomposition_Test_Case);
      Result.Add_Test (new Second_Half_Tests.Second_Half_Test_Case);
      Result.Add_Test (new Single_Diode_Tests.Single_Diode_Test_Case);
      Result.Add_Test (new Disc_Tests.Disc_Test_Case);
      Result.Add_Test (new Whole_Task_Tests.Day_Test_Case);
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
