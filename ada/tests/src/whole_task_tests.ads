with AUnit.Test_Cases;

package Whole_Task_Tests is
   type Day_Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Day_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Day_Test_Case);
end Whole_Task_Tests;
